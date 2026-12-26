//! Chaos testing, part 1: a seeded monkey hits every route with hostile input.
//!
//! It reads the route table from `src/api/rest/routes/`, so a new route is covered the day it is added. For
//! each request it picks a method that route accepts, fills the path parameters with a mix of plausible and
//! hostile values (random ids, `../`, NUL, very long strings, unicode), adds a junk query string, and sends a
//! generated JSON body (or no body, malformed JSON, or the wrong content type). Whatever it sends, the API must:
//!
//! - never panic (a panic would abort the request task);
//! - never answer 500 (a 5xx is allowed only as 502/503/504 for an upstream that is not configured);
//! - never put a stack trace, SQL or a file path into a response.
//!
//! It is seeded: a failure prints `PAS_CHAOS_SEED` and the request that broke, and the same seed repeats it.
//! `PAS_CHAOS_ITERATIONS` (default 2000) sets the length. Needs PostgreSQL
//! (`cargo test --test main chaos_api_test:: -- --ignored`). It writes whatever the API lets it write, so it makes
//! a database of its own on that server and drops it at the end; the user of `DATABASE_URL` must be allowed to.

use crate::common;

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use patient_administration_system::db::connect;
use patient_administration_system::db::sql::Conn;
use serde_json::{Value, json};
use tower::ServiceExt;

/// xorshift64*: small, seedable, and the same on every platform.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    fn pick<'a, T>(&mut self, xs: &'a [T]) -> &'a T {
        &xs[self.below(xs.len())]
    }
    fn chance(&mut self, percent: u64) -> bool {
        self.next() % 100 < percent
    }
}

struct Route {
    path: String,
    methods: Vec<&'static str>,
}

/// Every `.route("path", get(..).post(..))` in the table, with the methods it registers.
fn routes() -> Vec<Route> {
    // The route table is split by area: every file under `src/api/rest/routes/`.
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/api/rest/routes");
    let mut files: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "rs"))
        .collect();
    files.sort();
    assert!(
        files.len() >= 6,
        "expected the whole route table, found {files:?}"
    );
    let src: String = files
        .iter()
        .map(|p| std::fs::read_to_string(p).unwrap())
        .collect::<Vec<_>>()
        .join("\n");
    let src = src.as_str();
    let mut out = Vec::new();
    let mut rest = src;
    while let Some(i) = rest.find(".route(") {
        rest = &rest[i + 7..];
        let end = rest.find(".route(").unwrap_or(rest.len());
        let stmt = &rest[..end];
        // A route this cannot read would never be sent anything, so it is not passed over (ER-7).
        let unread = || -> ! {
            let shown: String = stmt.chars().take(120).collect();
            panic!(
                "chaos: a route in {} is not a path in quotes: .route({shown}",
                dir.display()
            )
        };
        let Some(path) = stmt.trim_start().strip_prefix('"') else {
            unread()
        };
        let Some((path, tail)) = path.split_once('"') else {
            unread()
        };
        if !path.starts_with('/') {
            unread()
        }
        let path = path.to_string();
        let mut methods = Vec::new();
        for (name, m) in [
            ("get(", "GET"),
            ("post(", "POST"),
            ("put(", "PUT"),
            ("delete(", "DELETE"),
            ("patch(", "PATCH"),
        ] {
            if tail.contains(name) {
                methods.push(m);
            }
        }
        if methods.is_empty() {
            methods.push("GET");
        }
        out.push(Route { path, methods });
    }
    out
}

fn junk_string(r: &mut Rng) -> String {
    let long = "A".repeat(2000 + r.below(5000));
    let uuid = format!(
        "{:08x}-{:04x}-4{:03x}-8{:03x}-{:012x}",
        r.next() as u32,
        r.next() as u16,
        r.next() as u16 & 0xfff,
        r.next() as u16 & 0xfff,
        r.next() & 0xffff_ffff_ffff
    );
    r.pick(&[
        uuid.clone(),
        uuid,
        "not-a-uuid".into(),
        "../../etc/passwd".into(),
        "%00".into(),
        "0".into(),
        "-1".into(),
        "9999999999999999999999".into(),
        "💥🔥ñ\u{202e}rtl".into(),
        "' OR '1'='1".into(),
        "\"; DROP TABLE appointments; --".into(),
        "<script>alert(1)</script>".into(),
        "{{7*7}}".into(),
        "${jndi:ldap://x}".into(),
        long,
        "null".into(),
        "true".into(),
        " ".into(),
    ])
    .clone()
}

fn junk_value(r: &mut Rng, depth: u32) -> Value {
    match r.below(if depth > 2 { 7 } else { 10 }) {
        0 => Value::Null,
        1 => json!(r.chance(50)),
        2 => json!(r.next() as i64),
        3 => json!(-(r.next() as i64 % 1000)),
        4 => {
            let x = f64::from_bits(r.next());
            let bounded = if !x.is_finite() || x.abs() > 1e300 {
                0.0
            } else {
                x
            };
            json!(bounded)
        }
        5 | 6 => Value::String(junk_string(r)),
        7 => Value::Array((0..r.below(4)).map(|_| junk_value(r, depth + 1)).collect()),
        _ => junk_object(r, depth + 1),
    }
}

/// Field names the real handlers use, so the monkey gets past the first validation line and into the logic.
const KEYS: &[&str] = &[
    "person_id",
    "appointment_id",
    "slot_id",
    "schedule_id",
    "id",
    "name",
    "status",
    "action",
    "message_id",
    "channel",
    "from",
    "body",
    "token",
    "digit",
    "state",
    "reason",
    "reason_code",
    "reviewer",
    "outcome",
    "notes",
    "kind",
    "stage",
    "changed_by",
    "note",
    "asked_by",
    "recorded_by",
    "approved_by",
    "source",
    "age_band",
    "deprivation_quintile",
    "mobile",
    "email",
    "preferred_language",
    "start_datetime",
    "end_datetime",
    "service",
    "service_type",
    "priority",
    "limit",
    "k",
    "weeks",
    "template_id",
    "subject",
    "body_tera",
    "channels",
    "active",
];

fn junk_object(r: &mut Rng, depth: u32) -> Value {
    let mut m = serde_json::Map::new();
    for _ in 0..r.below(8) {
        let key = if r.chance(80) {
            (*r.pick(KEYS)).to_string()
        } else {
            junk_string(r)
        };
        m.insert(key, junk_value(r, depth));
    }
    Value::Object(m)
}

struct Req {
    method: &'static str,
    uri: String,
    content_type: Option<&'static str>,
    body: Vec<u8>,
}

fn build(r: &mut Rng, routes: &[Route]) -> Req {
    let route = r.pick(routes);
    let method = *r.pick(&route.methods);
    // Fill each `{param}` with something; a handful of values contain `/` or `?`, which must not escape the route.
    let mut uri = String::new();
    let mut chars = route.path.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '{' {
            for d in chars.by_ref() {
                if d == '}' {
                    break;
                }
            }
            let v = junk_string(r);
            uri.push_str(&urlencode(&v));
        } else {
            uri.push(c);
        }
    }
    if r.chance(60) {
        uri.push('?');
        for i in 0..r.below(4) {
            if i > 0 {
                uri.push('&');
            }
            let key = if r.chance(70) {
                (*r.pick(KEYS)).to_string()
            } else {
                urlencode(&junk_string(r))
            };
            uri.push_str(&format!("{key}={}", urlencode(&junk_string(r))));
        }
    }
    let (content_type, body) = match r.below(10) {
        0 => (None, Vec::new()),
        1 => (
            Some("application/json"),
            b"{\"unterminated\": [1, 2".to_vec(),
        ),
        2 => (Some("text/plain"), junk_string(r).into_bytes()),
        3 => (Some("application/json"), b"\xff\xfe\x00garbage".to_vec()),
        4 => (
            Some("application/json"),
            serde_json::to_vec(&junk_value(r, 0)).unwrap(),
        ),
        _ => (
            Some("application/json"),
            serde_json::to_vec(&junk_object(r, 0)).unwrap(),
        ),
    };
    Req {
        method,
        uri,
        content_type,
        body,
    }
}

fn urlencode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// What a response must never contain, whatever went wrong inside.
const LEAKS: &[&str] = &[
    "panicked at",
    "stack backtrace",
    "RUST_BACKTRACE",
    "/Users/",
    "/home/",
    "src/",
    ".rs:",
    "syntax error at or near",
    "relation \"",
    "duplicate key value",
    "violates",
    "SqlxError",
    "PgDatabaseError",
    "DbErr",
];

async fn send(app: &Router, req: &Req) -> Result<(StatusCode, String), String> {
    let mut b = Request::builder().method(req.method).uri(&req.uri);
    if let Some(ct) = req.content_type {
        b = b.header("content-type", ct);
    }
    let request = match b.body(Body::from(req.body.clone())) {
        Ok(r) => r,
        // Everything hostile is escaped, so this is a fault of the monkey: counted as sent, it would hide that it was not.
        Err(e) => return Err(format!("not sent, it is no HTTP request: {e}")),
    };
    let app = app.clone();
    let handle = tokio::spawn(async move {
        let resp = app.oneshot(request).await.unwrap();
        let st = resp.status();
        let bytes = to_bytes(resp.into_body(), 16 << 20)
            .await
            .expect("a whole answer under 16 MB");
        (st, String::from_utf8_lossy(&bytes).to_string())
    });
    handle
        .await
        .map_err(|e| format!("the request task panicked: {e}"))
}

/// A setting of the monkey, or none when it is not set. One that is not a number from 1 up is refused by name: a mistyped seed
/// would repeat another run, and a length of 0 would pass with nothing sent (ER-7).
pub fn whole_number(name: &str, value: Option<&str>) -> Option<u64> {
    let value = value?;
    match value.parse() {
        Ok(n) if n > 0 => Some(n),
        _ => panic!("{name}={value:?} is not a whole number from 1 up"),
    }
}

#[test]
fn test_a_mistyped_seed_or_length_is_refused() {
    assert_eq!(whole_number("X", None), None);
    assert_eq!(whole_number("X", Some("7")), Some(7));
    for bad in ["", "0", "-1", "42x", "2e3"] {
        assert!(
            std::panic::catch_unwind(|| whole_number("X", Some(bad))).is_err(),
            "{bad:?}"
        );
    }
}

fn seed() -> u64 {
    whole_number(
        "PAS_CHAOS_SEED",
        std::env::var("PAS_CHAOS_SEED").ok().as_deref(),
    )
    .unwrap_or_else(|| {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(1)
            | 1
    })
}

#[tokio::test]
#[ignore = "requires PostgreSQL (DATABASE_URL); run with `cargo test -- --ignored`"]
async fn no_route_panics_answers_500_or_leaks_internals_whatever_it_is_sent() {
    let url = common::database_url().unwrap();
    let admin = connect(&url).await.unwrap();
    let name = format!("pas_chaos_{}", uuid::Uuid::new_v4().simple());
    admin
        .batch(&format!("CREATE DATABASE {name}"))
        .await
        .unwrap();
    let own = common::with_database(&url, &name);
    let outcome = tokio::spawn(async move { monkey(&own).await }).await;
    admin
        .batch(&format!("DROP DATABASE IF EXISTS {name} WITH (FORCE)"))
        .await
        .unwrap();
    let (seed, failures) = outcome.unwrap();
    assert!(
        failures.is_empty(),
        "PAS_CHAOS_SEED={seed}\n{}",
        failures.join("\n")
    );
}

/// Send the hostile requests to an API on this empty database. The seed, and what broke.
async fn monkey(url: &str) -> (u64, Vec<String>) {
    migration::up(&connect(url).await.unwrap()).await.unwrap();
    let seed = seed();
    let iterations = whole_number(
        "PAS_CHAOS_ITERATIONS",
        std::env::var("PAS_CHAOS_ITERATIONS").ok().as_deref(),
    )
    .unwrap_or(2000) as usize;
    let routes = routes();
    assert!(
        routes.len() > 150,
        "the route table was not read: {} routes",
        routes.len()
    );
    let s = common::build_state(url).await;
    let app = patient_administration_system::api::rest::router(s);
    let mut r = Rng(seed);
    let mut by_status = std::collections::BTreeMap::<u16, usize>::new();
    let mut failures = Vec::new();
    for i in 0..iterations {
        let req = build(&mut r, &routes);
        let shown = format!(
            "#{i} {} {} [{}] {}",
            req.method,
            req.uri.chars().take(200).collect::<String>(),
            req.content_type.unwrap_or("-"),
            String::from_utf8_lossy(&req.body)
                .chars()
                .take(300)
                .collect::<String>()
        );
        match send(&app, &req).await {
            Err(e) => failures.push(format!("{shown}\n   -> {e}")),
            Ok((st, body)) => {
                *by_status.entry(st.as_u16()).or_default() += 1;
                if st.is_server_error() && ![502, 503, 504].contains(&st.as_u16()) {
                    failures.push(format!(
                        "{shown}\n   -> {st}: {}",
                        body.chars().take(300).collect::<String>()
                    ));
                }
                if let Some(leak) = LEAKS.iter().find(|l| body.contains(*l)) {
                    failures.push(format!(
                        "{shown}\n   -> {st} leaks `{leak}`: {}",
                        body.chars().take(300).collect::<String>()
                    ));
                }
            }
        }
        if failures.len() >= 15 {
            break;
        }
    }
    eprintln!("chaos seed {seed}, {iterations} requests, statuses {by_status:?}");
    (seed, failures)
}

#[test]
fn test_the_monkey_reads_the_whole_route_table_and_is_repeatable() {
    let routes = routes();
    assert!(routes.len() > 150, "{} routes", routes.len());
    assert!(
        routes
            .iter()
            .any(|r| r.path == "/api/noshow/rollout/{service_type}" && r.methods.contains(&"PUT"))
    );
    assert!(routes.iter().all(|r| !r.methods.is_empty()));
    let (mut a, mut b) = (Rng(42), Rng(42));
    let first: Vec<String> = (0..50).map(|_| build(&mut a, &routes).uri).collect();
    let second: Vec<String> = (0..50).map(|_| build(&mut b, &routes).uri).collect();
    assert_eq!(first, second, "the same seed sends the same requests");
}
