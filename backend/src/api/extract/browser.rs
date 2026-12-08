//! `Browser`: the cookie that holds a browser's secret key, read and set. Scripts cannot read it (`HttpOnly`) and other
//! sites cannot make the browser send it (`SameSite=Strict`).

use std::convert::Infallible;
use std::future::{Future, ready};

use axum::{
    extract::FromRequestParts,
    http::{HeaderMap, header, request::Parts},
    response::{AppendHeaders, IntoResponse, Response},
};

use crate::domain::SessionToken;

/// The cookie's name.
const NAME: &str = "session";
/// A year, in seconds: a profile has no password to come back with.
const MAX_AGE: u32 = 31_536_000;

/// The key the browser sent, if any, and whether it came over HTTPS.
#[derive(Debug, Clone)]
pub struct Browser {
    /// The key; `None` without the cookie or when it does not look like a key.
    pub token: Option<SessionToken>,
    /// The proxy in front says the browser uses HTTPS.
    https: bool,
}

/// The key in the `Cookie` headers.
fn token(headers: &HeaderMap) -> Option<SessionToken> {
    (headers.get_all(header::COOKIE).iter())
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find_map(|(name, value)| (name == NAME).then(|| SessionToken::parse(value))?)
}

impl<S: Send + Sync> FromRequestParts<S> for Browser {
    type Rejection = Infallible;

    fn from_request_parts(
        parts: &mut Parts,
        _: &S,
    ) -> impl Future<Output = Result<Self, Infallible>> {
        ready(Ok(Self::of(&parts.headers)))
    }
}

/// `reply` with the cookie that lets this browser keep `token`.
#[derive(Debug, Clone)]
pub struct WithCookie<T> {
    /// The key to keep.
    pub token: SessionToken,
    /// Only over HTTPS from now on.
    https: bool,
    /// The answer itself.
    reply: T,
}

impl Browser {
    /// The browser that sent `headers`.
    #[must_use]
    pub fn of(headers: &HeaderMap) -> Self {
        let proto = headers.get("x-forwarded-proto");
        Self {
            token: token(headers),
            https: proto.is_some_and(|p| p == "https"),
        }
    }

    /// `reply`, telling this browser to keep `token`.
    pub fn keep<T>(&self, token: SessionToken, reply: T) -> WithCookie<T> {
        WithCookie {
            token,
            https: self.https,
            reply,
        }
    }
}

impl<T: IntoResponse> IntoResponse for WithCookie<T> {
    fn into_response(self) -> Response {
        let secure = if self.https { "; Secure" } else { "" };
        let key = self.token.expose();
        let cookie = format!(
            "{NAME}={key}; Path=/api; Max-Age={MAX_AGE}; HttpOnly; SameSite=Strict{secure}"
        );
        (AppendHeaders([(header::SET_COOKIE, cookie)]), self.reply).into_response()
    }
}

#[cfg(test)]
mod tests {
    use axum::http::HeaderValue;

    use super::*;

    #[test]
    fn the_key_is_found_among_other_cookies() {
        let key = SessionToken::random();
        let mut headers = HeaderMap::new();
        assert_eq!(token(&headers), None);
        headers.append(
            header::COOKIE,
            HeaderValue::from_static("theme=dark; session=x"),
        );
        assert_eq!(token(&headers), None, "no key");
        let both = format!("broken; mysession=1; session={}", key.expose());
        headers.append(header::COOKIE, HeaderValue::from_str(&both).unwrap());
        assert_eq!(token(&headers), Some(key));
    }

    #[test]
    fn the_cookie_is_closed_to_scripts_and_other_sites() {
        for (proto, end) in [
            ("http", "SameSite=Strict"),
            ("https", "SameSite=Strict; Secure"),
        ] {
            let mut headers = HeaderMap::new();
            headers.insert("x-forwarded-proto", HeaderValue::from_static(proto));
            let browser = Browser::of(&headers);
            let reply = browser.keep(SessionToken::random(), "ok").into_response();
            let cookie = reply.headers()[header::SET_COOKIE].to_str().unwrap();
            assert!(cookie.contains("; Path=/api; "), "{cookie}");
            assert!(cookie.contains("; HttpOnly; "), "{cookie}");
            assert!(cookie.ends_with(end), "{cookie}");
        }
    }
}
