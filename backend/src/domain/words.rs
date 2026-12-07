//! Finding words in a text the user typed, for the keyword fallbacks.

/// Skill and stack names that are also everyday English words (lowercase).
const EVERYDAY: [&str; 16] = [
    "react", "node", "next", "nest", "go", "rust", "swift", "dart", "spring", "express", "rails",
    "flask", "flutter", "jest", "oracle", "design",
];

/// Whether `word` appears in `text` as a whole word (an empty word never does).
#[must_use]
pub fn has_word(text: &str, word: &str) -> bool {
    let edge = |c: Option<char>| !c.is_some_and(char::is_alphanumeric);
    !word.is_empty()
        && text.match_indices(word).any(|(at, _)| {
            edge(text[..at].chars().next_back()) && edge(text[at + word.len()..].chars().next())
        })
}

/// Whether `text` names `name`, ignoring case and with or without ".js"; an everyday word ("go",
/// "express") only counts written as the name ("Go").
#[must_use]
pub fn names(text: &str, name: &str) -> bool {
    has_name(text, name) || name.strip_suffix(".js").is_some_and(|n| has_name(text, n))
}

/// Whether `text` holds `name` as it is written here.
fn has_name(text: &str, name: &str) -> bool {
    let lower = name.to_lowercase();
    has_word(&text.to_lowercase(), &lower)
        && (!EVERYDAY.contains(&lower.as_str()) || has_word(text, name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_whole_words_match() {
        assert!(has_word("a phoenix app", "phoenix"));
        assert!(has_word("built with c#, fast", "c#"));
        assert!(!has_word("a good idea", "go"));
        assert!(has_word("go", "go"));
        assert!(!has_word("cargo", "go"));
    }

    #[test]
    fn non_ascii_text_and_empty_words_are_safe() {
        assert!(has_word("café phoenix", "phoenix"));
        assert!(!has_word("straßego", "go"));
        assert!(has_word("i̇stanbul go", "go"));
        assert!(!has_word("anything", ""));
    }

    #[test]
    fn an_everyday_word_counts_only_as_a_name() {
        assert!(!names("ready to go live", "Go") && names("an API in Go", "Go"));
        assert!(names("a React app", "React.js") && names("uses vue", "Vue.js"));
        assert!(!names("pages that react", "React.js"));
        assert!(names("a POSTGRESQL database", "PostgreSQL"));
    }
}
