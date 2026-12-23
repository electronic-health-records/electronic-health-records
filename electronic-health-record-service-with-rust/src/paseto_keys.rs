//! The PASETO key set, kept fresh while the service runs (AD-16).
//!
//! `auth::init` fetches it once before serving. If that fails the service still starts, so [`keep_fresh`] asks again: soon
//! at first, then less often, until it answers, and every [`Pace::refresh`] after that. A key that the authentication
//! service has withdrawn is therefore refused within that time, with no restart.
//!
//! The last good set stays when a fetch fails or brings no usable key, so a fault in the authentication service does not
//! lock everybody out. The price is that a withdrawn key is accepted for as long as the fetches fail:
//! `ehr_paseto_key_fetch_failing` and `/_dependencies` say so.

use authentication_verifier::{ReloadableVerifier, Verifier};
use std::sync::{Arc, Mutex, PoisonError, Weak};
use std::time::Duration;

/// Where the key set is published, and what its tokens must say.
#[derive(Debug, Clone)]
pub struct Source {
    /// `EHR_PASETO_KEYS_URL`.
    pub url: String,
    /// The issuer a token must name.
    pub issuer: String,
    /// The audience a token must name.
    pub audience: String,
}

/// How often the key set is asked for.
#[derive(Debug, Clone, Copy)]
pub struct Pace {
    /// The wait after a first failure; it doubles with each further one, up to `refresh`.
    pub first_retry: Duration,
    /// The wait after a success, and the longest after a failure.
    pub refresh: Duration,
}

impl Pace {
    /// What the service uses.
    pub const DEFAULT: Self = Self {
        first_retry: Duration::from_secs(2),
        refresh: Duration::from_secs(300),
    };

    /// The wait after a fetch: `failed_wait` is the wait before it, when the one before that failed too.
    fn next(self, fetched: bool, failed_wait: Option<Duration>) -> Duration {
        if fetched {
            return self.refresh;
        }
        failed_wait
            .map_or(Some(self.first_retry), |w| w.checked_mul(2))
            .map_or(self.refresh, |w| w.min(self.refresh))
    }
}

/// The key set in use, and whether the last fetch of it failed.
pub struct Keys {
    verifier: ReloadableVerifier,
    failure: Mutex<Option<String>>,
}

impl Keys {
    /// Hold `verifier` until something better is fetched.
    #[must_use]
    pub fn new(verifier: Verifier) -> Self {
        Self {
            verifier: ReloadableVerifier::new(verifier),
            failure: Mutex::new(None),
        }
    }

    /// The verifier in use now. A request keeps the one it got.
    #[must_use]
    pub fn current(&self) -> Arc<Verifier> {
        self.verifier.current()
    }

    /// Why the last fetch failed, if it did. For the log, never for a caller.
    ///
    /// # Errors
    ///
    /// The failure's text.
    pub fn state(&self) -> Result<(), String> {
        self.failure
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
            .map_or(Ok(()), Err)
    }

    /// Fetch the set and use it. When that fails, or it holds no usable key, the one in use stays. Whether it was fetched.
    pub async fn refresh(&self, source: &Source) -> bool {
        let fetched = Verifier::from_paseto_keys_url(&source.url, &source.issuer, &source.audience)
            .await
            .map_err(|e| e.to_string())
            .and_then(|v| match v.key_count() {
                0 => Err("the key set holds no usable key".to_string()),
                _ => Ok(v),
            });
        let failure = match fetched {
            Ok(verifier) => {
                self.verifier.store(verifier);
                None
            }
            Err(error) => Some(error),
        };
        let held = self.current().key_count();
        match &failure {
            None => tracing::debug!(held, "PASETO key set fetched"),
            Some(error) if held == 0 => {
                tracing::error!(%error, "PASETO key set fetch failed and no key is held: every PASETO is refused; it will be tried again");
            }
            Some(error) => {
                tracing::error!(%error, held, "PASETO key set fetch failed: the keys held stay in use, a withdrawn one too; it will be tried again");
            }
        }
        crate::metrics::PASETO_KEY_FETCH_FAILING.set(u64::from(failure.is_some()));
        self.show_count();
        let fetched = failure.is_none();
        *self.failure.lock().unwrap_or_else(PoisonError::into_inner) = failure;
        fetched
    }

    /// Show how many keys are held in `/metrics`.
    pub fn show_count(&self) {
        match u64::try_from(self.current().key_count()) {
            Ok(n) => crate::metrics::PASETO_KEYS.set(n),
            Err(_) => crate::metrics::PASETO_KEYS.set_unknown(),
        }
    }
}

/// Fetch the set again and again, for as long as `keys` is held elsewhere. `fetched` is how the fetch at start went.
pub async fn keep_fresh(keys: Weak<Keys>, source: Source, pace: Pace, mut fetched: bool) {
    let mut failed_wait = None;
    loop {
        let wait = pace.next(fetched, failed_wait);
        failed_wait = (!fetched).then_some(wait);
        tokio::time::sleep(wait).await;
        let Some(keys) = keys.upgrade() else { return };
        fetched = keys.refresh(&source).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::{Runtime, Settings};
    use aws_lc_rs::signature::{Ed25519KeyPair, KeyPair};
    use axum::http::{HeaderMap, HeaderValue, StatusCode, header::AUTHORIZATION};
    use serde_json::{Value, json};

    fn base64url(bytes: &[u8]) -> String {
        const LETTERS: &[u8; 64] =
            b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
        let mut out = String::new();
        for chunk in bytes.chunks(3) {
            let n = chunk
                .iter()
                .chain(std::iter::repeat(&0))
                .take(3)
                .fold(0_u32, |n, b| (n << 8) | u32::from(*b));
            for shift in [18, 12, 6, 0].iter().take(chunk.len() + 1) {
                out.push(char::from(LETTERS[((n >> shift) & 63) as usize]));
            }
        }
        out
    }

    /// A made-up signer: its published key, and a token it signed.
    struct Signer(&'static str, Ed25519KeyPair);

    impl Signer {
        fn new(kid: &'static str, seed: u8) -> Self {
            Self(
                kid,
                Ed25519KeyPair::from_seed_unchecked(&[seed; 32]).unwrap(),
            )
        }

        fn key(&self) -> Value {
            json!({ "kty": "OKP", "crv": "Ed25519", "kid": self.0, "x": base64url(self.1.public_key().as_ref()) })
        }

        fn token(&self) -> String {
            let message = json!({
                "sub": "someone", "email": "someone@example.org", "name": "Someone", "sid": "s",
                "iss": "authentication-service", "aud": "electronic-health-record", "iat": 1, "exp": 9_999_999_999_i64,
            })
            .to_string();
            let footer = json!({ "kid": self.0 }).to_string();
            // PASETO's pre-authentication encoding: the count of the parts, then each part after its length.
            let parts: [&[u8]; 4] = [b"v4.public.", message.as_bytes(), footer.as_bytes(), b""];
            let mut signed = 4_u64.to_le_bytes().to_vec();
            for part in parts {
                signed.extend(u64::try_from(part.len()).unwrap().to_le_bytes());
                signed.extend(part);
            }
            let mut body = message.into_bytes();
            body.extend(self.1.sign(&signed).as_ref());
            format!(
                "v4.public.{}.{}",
                base64url(&body),
                base64url(footer.as_bytes())
            )
        }
    }

    type Answer = Arc<Mutex<(StatusCode, Value)>>;

    /// A key server on loopback whose answer the test changes.
    async fn key_server(first: (StatusCode, Value)) -> (String, Answer) {
        let answer: Answer = Arc::new(Mutex::new(first));
        let given = answer.clone();
        let app = axum::Router::new().route(
            "/keys",
            axum::routing::get(move || {
                let (status, body) = given.lock().unwrap().clone();
                async move { (status, axum::Json(body)) }
            }),
        );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}/keys", listener.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(listener, app).await });
        (url, answer)
    }

    fn set(signers: &[&Signer]) -> (StatusCode, Value) {
        let keys: Vec<Value> = signers.iter().map(|s| s.key()).collect();
        (StatusCode::OK, json!({ "keys": keys }))
    }

    #[test]
    fn the_wait_doubles_after_each_failure_up_to_the_refresh_and_starts_again_after_a_success() {
        let pace = Pace {
            first_retry: Duration::from_secs(2),
            refresh: Duration::from_secs(10),
        };
        let secs = Duration::from_secs;
        assert_eq!(pace.next(false, None), secs(2));
        assert_eq!(pace.next(false, Some(secs(2))), secs(4));
        assert_eq!(pace.next(false, Some(secs(4))), secs(8));
        assert_eq!(pace.next(false, Some(secs(8))), secs(10));
        assert_eq!(pace.next(false, Some(Duration::MAX)), secs(10));
        assert_eq!(pace.next(true, Some(secs(8))), secs(10));
    }

    #[tokio::test]
    async fn a_key_server_that_was_down_at_start_does_not_lock_people_out_until_a_restart() {
        let signer = Signer::new("a", 1);
        let (url, answer) = key_server((StatusCode::SERVICE_UNAVAILABLE, json!({}))).await;
        let runtime = Arc::new(Runtime::with_settings(Settings::from_pairs(&[
            ("EHR_REQUIRE_AUTH", "true"),
            ("EHR_PASETO_KEYS_URL", &url),
        ])));
        Runtime::scope(runtime.clone(), crate::auth::init(true, None))
            .await
            .unwrap();
        let mut headers = HeaderMap::new();
        let value = HeaderValue::from_str(&format!("Bearer {}", signer.token())).unwrap();
        headers.insert(AUTHORIZATION, value);
        let ask = async || {
            let keys = runtime.auth_keys.get().unwrap().current();
            crate::auth::enforce(true, "/api/patients", &headers, &keys, None).await
        };
        assert_eq!(ask().await.unwrap_err().0, StatusCode::UNAUTHORIZED);
        assert!(runtime.auth_keys.get().unwrap().state().is_err());

        *answer.lock().unwrap() = set(&[&signer]);
        let mut signed_in = false;
        for _ in 0..200 {
            signed_in = ask().await.is_ok();
            if signed_in {
                break;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        assert!(signed_in, "the keys were never asked for again");
        assert_eq!(runtime.auth_keys.get().unwrap().state(), Ok(()));
    }

    #[tokio::test]
    async fn a_withdrawn_key_is_refused_after_a_refresh_and_a_failed_fetch_keeps_the_last_good_set()
    {
        let (old, new) = (Signer::new("old", 2), Signer::new("new", 3));
        let (url, answer) = key_server(set(&[&old])).await;
        let source = Source {
            url,
            issuer: "authentication-service".into(),
            audience: "electronic-health-record".into(),
        };
        let none = Verifier::from_paseto_keys_value(&json!({ "keys": [] }), "i", "a").unwrap();
        let keys = Keys::new(none);
        assert!(keys.refresh(&source).await);
        assert!(keys.current().verify(&old.token()).is_ok());

        *answer.lock().unwrap() = set(&[&new]);
        assert!(keys.refresh(&source).await);
        assert!(keys.current().verify(&old.token()).is_err(), "withdrawn");
        assert!(keys.current().verify(&new.token()).is_ok());

        for bad in [
            (StatusCode::INTERNAL_SERVER_ERROR, json!({})),
            (StatusCode::OK, json!({ "keys": [] })),
            (StatusCode::OK, json!("not a key set")),
        ] {
            *answer.lock().unwrap() = bad.clone();
            assert!(!keys.refresh(&source).await, "{bad:?}");
            assert!(keys.state().is_err());
            assert!(keys.current().verify(&new.token()).is_ok(), "{bad:?}");
        }
        *answer.lock().unwrap() = set(&[&new]);
        assert!(keys.refresh(&source).await);
        assert_eq!(keys.state(), Ok(()));
    }

    #[tokio::test]
    async fn the_loop_ends_when_nothing_holds_the_keys() {
        let none = Verifier::from_paseto_keys_value(&json!({ "keys": [] }), "i", "a").unwrap();
        let keys = Arc::new(Keys::new(none));
        let source = Source {
            url: "http://127.0.0.1:1/keys".into(),
            issuer: "i".into(),
            audience: "a".into(),
        };
        let pace = Pace {
            first_retry: Duration::from_millis(1),
            refresh: Duration::from_millis(5),
        };
        let turning = tokio::spawn(keep_fresh(Arc::downgrade(&keys), source, pace, false));
        drop(keys);
        tokio::time::timeout(Duration::from_secs(5), turning)
            .await
            .expect("it ends")
            .unwrap();
    }
}
