//! `ETag` and `If-Match` on the REST API (PR-6, OQ-PR1 decided 2026-12-09).
//!
//! The JSON body's `expected_version` stays the way to say which version a change was made from. Beside it:
//!
//! - **`If-Match`** on a route whose request body takes `expected_version` (read from the OpenAPI document, so the two
//!   cannot drift) is put into the body as `expected_version`. A stale one is then the route's own 409. A body that
//!   already says a different `expected_version`, or one that is not a whole number, is 422, and `If-Match` on a route
//!   that takes no version is 422: a precondition is never ignored.
//! - **`ETag`** on a successful answer that is one versioned record (`id` and `version` at the top). The answer to a
//!   versioned change carries `W/"<version>"`. `GET /api/patients/{id}` carries `W/"<version>-<digest>"`, the digest
//!   of the whole answer: the read says more than the record's version (merge status, the photo), and axa answers
//!   `304` to any `If-None-Match` that holds the answer's tag, so a tag of the version alone would let a merge go unseen
//!   (H-105).
//!
//! `If-Match` takes `W/"3"` or `"3"` (FHIR's form), or a read's `W/"3-<digest>"`, whose version alone counts: a
//! change is made from the record's version, whatever else the read said. `*` and lists of tags are refused.

use crate::api_error::ApiError;
use axum::{
    body::{Body, to_bytes},
    extract::Request,
    http::{HeaderValue, Method, StatusCode, header},
    middleware::Next,
    response::Response,
};
use serde_json::Value;
use std::sync::LazyLock;

/// `(method, path template)` pairs.
type Routes = Vec<(Method, String)>;

/// The routes whose request body takes `expected_version`, and the reads that answer one versioned record.
static ROUTES: LazyLock<(Routes, Routes)> =
    LazyLock::new(|| from_document(&crate::openapi::document()));

/// The value at a path of keys, if every key is there.
fn at<'a>(v: &'a Value, path: &[&str]) -> Option<&'a Value> {
    path.iter().try_fold(v, |v, k| v.get(k))
}

/// A schema, through its `$ref` when it has one.
fn schema<'a>(doc: &'a Value, s: Option<&'a Value>) -> Option<&'a Value> {
    let s = s?;
    match s
        .get("$ref")
        .and_then(Value::as_str)
        .and_then(|r| r.rsplit('/').next())
    {
        Some(name) => at(doc, &["components", "schemas", name]),
        None => Some(s),
    }
}

/// Whether a schema has a property of this name.
fn has(s: Option<&Value>, name: &str) -> bool {
    s.and_then(|s| at(s, &["properties", name])).is_some()
}

/// What the document says: the routes whose request body takes `expected_version`, and the reads that answer one
/// versioned record.
#[must_use]
pub fn from_document(doc: &Value) -> (Routes, Routes) {
    let mut writes = Vec::new();
    let mut reads = Vec::new();
    for (path, ops) in doc
        .get("paths")
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
    {
        for (method, op) in ops.as_object().into_iter().flatten() {
            let Ok(m) = method.to_ascii_uppercase().parse::<Method>() else {
                continue;
            };
            let body = schema(
                doc,
                at(
                    op,
                    &["requestBody", "content", "application/json", "schema"],
                ),
            );
            if has(body, "expected_version") {
                writes.push((m.clone(), path.clone()));
            }
            let answer = schema(
                doc,
                at(
                    op,
                    &["responses", "200", "content", "application/json", "schema"],
                ),
            );
            if m == Method::GET && has(answer, "id") && has(answer, "version") {
                reads.push((m, path.clone()));
            }
        }
    }
    (writes, reads)
}

fn matches(routes: &Routes, method: &Method, path: &str) -> bool {
    routes
        .iter()
        .any(|(m, t)| m == method && crate::routes::template_matches(t, path))
}

/// The version an `If-Match` names: `W/"3"` or `"3"`, a whole number from 1, or a read's `W/"3-<digest>"`.
fn version_of(raw: &HeaderValue) -> Option<i64> {
    let s = raw.to_str().ok()?.trim();
    let s = s.strip_prefix("W/").unwrap_or(s);
    let inner = s.strip_prefix('"')?.strip_suffix('"')?;
    let number = match inner.split_once('-') {
        Some((n, digest))
            if digest.len() == DIGEST_CHARS && digest.bytes().all(|b| b.is_ascii_hexdigit()) =>
        {
            n
        }
        Some(_) => return None,
        None => inner,
    };
    if !number.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let n: i64 = number.parse().ok()?;
    (n >= 1).then_some(n)
}

/// Bytes of the answer's digest in a read's tag, and the hex characters they make.
const DIGEST_BYTES: usize = 8;
const DIGEST_CHARS: usize = 16;

/// `W/"<version>"`, or for a read `W/"<version>-<digest of the answer>"`.
fn tag(version: i64, answer: Option<&[u8]>) -> Option<HeaderValue> {
    use sha2::{Digest, Sha256};
    let text = match answer {
        None => format!("W/\"{version}\""),
        Some(bytes) => {
            let digest = Sha256::digest(bytes);
            let hex: String = digest
                .iter()
                .take(DIGEST_BYTES)
                .map(|b| format!("{b:02x}"))
                .collect();
            format!("W/\"{version}-{hex}\"")
        }
    };
    HeaderValue::from_str(&text).ok()
}

/// FHIR reads are never answered 304: drops `If-None-Match` on `/fhir/` before axa's `not_modified` sees it. A FHIR
/// Patient's tag must be its bare version (`meta.versionId`), and its answer says more than that version (`link` and
/// `active` after a merge), so a held tag could hide a merge (H-105). FHIR lets a server ignore the header, and the
/// CapabilityStatement says `conditionalRead: not-supported`. Layered outside axa's stack (`App::router`).
pub async fn fhir_never_not_modified(mut request: Request, next: Next) -> Response {
    if request.uri().path().starts_with("/fhir/") {
        request.headers_mut().remove(header::IF_NONE_MATCH);
    }
    next.run(request).await
}

/// See the module.
pub async fn mw(request: Request, next: Next) -> Response {
    let path = request.uri().path().to_string();
    if !path.starts_with("/api/") {
        return next.run(request).await;
    }
    let method = request.method().clone();
    let (writes, reads) = &*ROUTES;
    let versioned_write = matches(writes, &method, &path);
    let request = match request.headers().get(header::IF_MATCH).cloned() {
        None => request,
        Some(raw) => {
            let Some(version) = version_of(&raw) else {
                return ApiError::invalid(vec!["If-Match must be W/\"<version>\"".into()])
                    .for_path(&path);
            };
            if !versioned_write {
                return ApiError::invalid(vec![
                    "If-Match is not taken on this route: it changes no version".into(),
                ])
                .for_path(&path);
            }
            let (parts, body) = request.into_parts();
            let Ok(bytes) = to_bytes(body, usize::MAX).await else {
                return ApiError::new(StatusCode::PAYLOAD_TOO_LARGE, "request body is too large")
                    .for_path(&path);
            };
            let mut value: Value = match serde_json::from_slice(&bytes) {
                Ok(v @ Value::Object(_)) => v,
                // Not an object: the route's own extractor says what is wrong.
                _ => {
                    return next
                        .run(Request::from_parts(parts, Body::from(bytes)))
                        .await;
                }
            };
            // Only an absent field is filled in. One that is there and is not a whole number is a mistake to say, not
            // an omission: replacing it would accept a change its sender did not describe (AC-8).
            match value.get("expected_version").map(Value::as_i64) {
                None => crate::json::set(&mut value, "expected_version", version.into()),
                Some(Some(given)) if given == version => {}
                Some(Some(_)) => {
                    return ApiError::invalid(vec![
                        "If-Match and expected_version name different versions".into(),
                    ])
                    .for_path(&path);
                }
                Some(None) => {
                    return ApiError::invalid(vec![
                        "expected_version must be a whole number".into(),
                    ])
                    .for_path(&path);
                }
            }
            let Ok(bytes) = serde_json::to_vec(&value) else {
                return ApiError::new(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the request could not be read",
                )
                .for_path(&path);
            };
            let mut parts = parts;
            parts.headers.remove(header::CONTENT_LENGTH);
            Request::from_parts(parts, Body::from(bytes))
        }
    };
    let response = next.run(request).await;
    let read = !versioned_write && matches(reads, &method, &path);
    let tags = response.status().is_success() && (versioned_write || read);
    if !tags || response.headers().contains_key(header::ETAG) {
        return response;
    }
    let (mut parts, body) = response.into_parts();
    let Ok(bytes) = to_bytes(body, usize::MAX).await else {
        return Response::from_parts(parts, Body::empty());
    };
    if let Ok(value) = serde_json::from_slice::<Value>(&bytes)
        && value.get("id").is_some()
        && let Some(etag) = value
            .get("version")
            .and_then(Value::as_i64)
            .and_then(|v| tag(v, read.then_some(&bytes[..])))
    {
        parts.headers.insert(header::ETAG, etag);
    }
    Response::from_parts(parts, Body::from(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn if_match_is_a_weak_or_strong_whole_version_and_nothing_else() {
        for (raw, want) in [
            ("W/\"3\"", Some(3)),
            ("\"3\"", Some(3)),
            (" W/\"12\" ", Some(12)),
            ("3", None),
            ("*", None),
            ("W/\"0\"", None),
            ("W/\"-1\"", None),
            ("W/\"3\", W/\"4\"", None),
            ("W/\"x\"", None),
            ("W/\"3-0123456789abcdef\"", Some(3)),
            ("W/\"3-0123\"", None),
            ("W/\"3-0123456789abcdeg\"", None),
            ("W/\"+3\"", None),
        ] {
            assert_eq!(version_of(&HeaderValue::from_static(raw)), want, "{raw}");
        }
    }

    #[test]
    fn a_read_tag_moves_with_any_byte_of_the_answer_and_still_names_its_version() {
        let a = tag(3, Some(br#"{"id":"p","version":3,"replaces":[]}"#)).unwrap();
        let b = tag(3, Some(br#"{"id":"p","version":3,"replaces":["q"]}"#)).unwrap();
        assert_ne!(a, b);
        assert_eq!(version_of(&a), Some(3));
        assert_eq!(tag(3, None).unwrap(), "W/\"3\"");
    }

    #[test]
    fn the_document_names_every_versioned_change_and_the_one_versioned_read() {
        let (writes, reads) = from_document(&crate::openapi::document());
        assert!(matches(
            &writes,
            &Method::PUT,
            "/api/patients/p1/allergies/a1"
        ));
        assert!(matches(&writes, &Method::PUT, "/api/patients/p1"));
        assert!(matches(&writes, &Method::POST, "/api/tasks/t1/close"));
        assert!(!matches(
            &writes,
            &Method::POST,
            "/api/patients/p1/allergies"
        ));
        assert!(!matches(&writes, &Method::GET, "/api/patients/p1"));
        assert!(matches(&reads, &Method::GET, "/api/patients/p1"));
        assert!(!matches(&reads, &Method::GET, "/api/patients/p1/allergies"));
        assert!(writes.len() >= 29, "{}", writes.len());
        // Every versioned change answers 200 with the record, and so its ETag, but one: ending a suspicion answers
        // 201 with the suspicion's whole history (`current.version` is the new version), so it carries no ETag.
        let doc = crate::openapi::document();
        let without_200: Vec<String> = writes
            .iter()
            .filter(|(m, p)| {
                at(
                    &doc,
                    &[
                        "paths",
                        p,
                        &m.as_str().to_ascii_lowercase(),
                        "responses",
                        "200",
                    ],
                )
                .is_none()
            })
            .map(|(m, p)| format!("{m} {p}"))
            .collect();
        assert_eq!(
            without_200,
            ["POST /api/patients/{id}/referrals/{referral_id}/suspicion/outcome"]
        );
        // And the document says so on each of them (`openapi::state_versions`).
        let doc = crate::openapi::document();
        for (m, p) in &writes {
            let op = at(&doc, &["paths", p, &m.as_str().to_ascii_lowercase()]).unwrap();
            let named = op
                .get("parameters")
                .and_then(Value::as_array)
                .is_some_and(|ps| {
                    ps.iter()
                        .any(|x| x.get("name") == Some(&Value::from("If-Match")))
                });
            assert!(named, "{m} {p} does not describe If-Match");
        }
        let read = at(
            &doc,
            &[
                "paths",
                "/api/patients/{id}",
                "get",
                "responses",
                "200",
                "headers",
                "ETag",
            ],
        );
        assert!(read.is_some());
    }
}
