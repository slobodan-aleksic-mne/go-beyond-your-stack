//! The secret key a browser holds. A profile belongs to the browsers that signed in as it, so
//! knowing a user's id gives no access.

use std::fmt;

use uuid::Uuid;

/// A key's length in hexadecimal digits.
const LENGTH: usize = 64;

/// A browser's secret key: 64 hexadecimal digits, 244 of their bits random. `Debug` hides it.
#[derive(Clone, PartialEq, Eq)]
pub struct SessionToken(String);

impl SessionToken {
    /// A new key nobody can guess.
    #[must_use]
    pub fn random() -> Self {
        let half = || Uuid::new_v4().simple();
        Self(format!("{}{}", half(), half()))
    }

    /// The key in `text`; `None` when it does not look like one.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let is_hex = |b: u8| b.is_ascii_digit() || (b'a'..=b'f').contains(&b);
        (text.len() == LENGTH && text.bytes().all(is_hex)).then(|| Self(text.to_owned()))
    }

    /// The key itself, for the cookie and for the query that hashes it.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for SessionToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SessionToken(***)")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_are_unique_hidden_and_read_back() {
        let (a, b) = (SessionToken::random(), SessionToken::random());
        assert_ne!(a, b);
        assert_eq!(SessionToken::parse(a.expose()), Some(a.clone()));
        assert_eq!(format!("{a:?}"), "SessionToken(***)");
    }

    #[test]
    fn anything_else_is_no_key() {
        let key = SessionToken::random().expose().to_owned();
        for text in [
            "",
            &key[1..],
            &format!("{key}0"),
            &"A".repeat(64),
            &"g".repeat(64),
        ] {
            assert_eq!(SessionToken::parse(text), None, "{text}");
        }
    }
}
