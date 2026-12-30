//! `ETag` and `If-Match` on a care pathway, so that one person's save does not
//! silently replace another's.
//!
//! The tag is the row's `updated_at` in microseconds, which a database trigger
//! moves forward with every change to what a reader is served. It says nothing
//! about the content, so a masked reader learns nothing from it.
//!
//! `If-Match` is optional: a write without it is not checked.

use axum::http::{HeaderMap, HeaderValue, header};
use axum::response::Response;

use crate::time::Stamp;

/// The tag of a pathway last changed at `updated_at`, as sent in `ETag`.
#[must_use]
pub fn of(updated_at: Stamp) -> String {
    format!("W/\"{}\"", updated_at.timestamp_micros())
}

/// Put the tag of a pathway last changed at `updated_at` on `response`.
#[must_use]
pub fn on(mut response: Response, updated_at: Stamp) -> Response {
    // Digits and quotes are always a header value.
    if let Ok(value) = HeaderValue::from_str(&of(updated_at)) {
        response.headers_mut().insert(header::ETAG, value);
    }
    response
}

/// What a request's `If-Match` asks for, when it has one.
#[derive(Debug, Clone)]
pub struct IfMatch(String);

impl IfMatch {
    /// The `If-Match` of `headers`, or `None` without one. Repeated headers
    /// are one list. A value that is not text matches no pathway.
    #[must_use]
    pub fn from(headers: &HeaderMap) -> Option<Self> {
        let mut values = headers.get_all(header::IF_MATCH).iter().peekable();
        values.peek()?;
        let list: Vec<&str> = values.map(|v| v.to_str().unwrap_or_default()).collect();
        Some(Self(list.join(",")))
    }

    /// Whether the pathway last changed at `updated_at` is one of those asked
    /// for: `*`, or a tag naming it, weak (`W/"…"`) or not.
    #[must_use]
    pub fn matches(&self, updated_at: Stamp) -> bool {
        let current = format!("\"{}\"", updated_at.timestamp_micros());
        self.0
            .split(',')
            .map(str::trim)
            .any(|tag| tag == "*" || tag.strip_prefix("W/").unwrap_or(tag) == current)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asked(values: &[&str]) -> Option<IfMatch> {
        let mut headers = HeaderMap::new();
        for value in values {
            headers.append(header::IF_MATCH, value.parse().expect("a header value"));
        }
        IfMatch::from(&headers)
    }

    #[test]
    fn a_tag_names_one_instant() {
        let at = Stamp::now_micros();
        let tag = of(at);
        let strong = tag.trim_start_matches("W/").to_string();
        for header in [tag.as_str(), strong.as_str(), "*"] {
            assert!(asked(&[header]).is_some_and(|m| m.matches(at)), "{header}");
        }
        assert!(asked(&["\"1\"", &tag]).is_some_and(|m| m.matches(at)));
        assert!(asked(&[&format!("\"1\", {tag}")]).is_some_and(|m| m.matches(at)));
    }

    #[test]
    fn anything_else_matches_nothing() {
        let at = Stamp::now_micros();
        let bare = at.timestamp_micros().to_string();
        for header in ["", "W/\"1\"", bare.as_str(), "W/*", "\"\""] {
            assert!(asked(&[header]).is_some_and(|m| !m.matches(at)), "{header}");
        }
        assert!(asked(&[]).is_none());
    }
}
