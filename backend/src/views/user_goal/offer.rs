//! The offer, on a finished path, to make its stack the home stack of a user who has none.

/// "Make Rust / Axum my home stack?".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HomeStackOffer {
    /// The home stack it would set ("Rust / Axum").
    pub stack: String,
    /// The card's heading.
    pub title: String,
    /// Why.
    pub text: String,
    /// The button.
    pub action: String,
}

impl HomeStackOffer {
    /// The offer for `stack`, a home stack choice.
    #[must_use]
    pub fn new(stack: &str) -> Self {
        Self {
            stack: stack.to_owned(),
            title: "Make it your home stack?".to_owned(),
            text: format!(
                "You have no home stack yet. Your home stack is the language (and framework) you \
                 know best: it sets the distance and head start of every goal. You just finished \
                 a path in {stack}."
            ),
            action: format!("Make {stack} my home stack"),
        }
    }
}

/// Ideas the project field offers.
pub const PROJECT_EXAMPLES: [&str; 3] = [
    "A realtime order dashboard in Phoenix LiveView",
    "A live collaboration board with presence",
    "A tested JSON API in Phoenix with a relational data model",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_offer_names_the_finished_stack() {
        let offer = HomeStackOffer::new("Rust / Axum");
        assert_eq!(offer.action, "Make Rust / Axum my home stack");
        assert!(offer.text.ends_with("a path in Rust / Axum."));
    }
}
