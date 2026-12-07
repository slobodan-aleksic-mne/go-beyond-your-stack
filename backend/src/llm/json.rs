//! JSON out of a model's reply: a bare object, one in a code fence, or one inside prose.

use serde_json::Value;

/// The JSON object or array in `text`; `None` when there is none that parses.
#[must_use]
pub fn extract_json(text: &str) -> Option<Value> {
    let trimmed = text.trim();
    if let Some(value) = container(trimmed) {
        return Some(value);
    }
    // A fenced block (```json … ```), else the widest {…} or […] span in the prose.
    let fenced = trimmed.split("```").nth(1).map(|block| {
        let body = block.trim_start_matches(|c: char| c.is_ascii_alphabetic());
        body.trim()
    });
    if let Some(value) = fenced.and_then(container) {
        return Some(value);
    }
    [('{', '}'), ('[', ']')]
        .into_iter()
        .find_map(|(open, close)| {
            let start = trimmed.find(open)?;
            let end = trimmed.rfind(close)?;
            container(trimmed.get(start..=end)?)
        })
}

/// `text` parsed, when it is a JSON object or array (a bare number or string is no reply).
fn container(text: &str) -> Option<Value> {
    serde_json::from_str::<Value>(text)
        .ok()
        .filter(|v| v.is_object() || v.is_array())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn json_is_found_bare_fenced_or_in_prose() {
        assert_eq!(extract_json(r#" {"a": 1} "#), Some(json!({"a": 1})));
        let fenced = "Here you go:\n```json\n{\"a\": [1, 2]}\n```\nEnjoy.";
        assert_eq!(extract_json(fenced), Some(json!({"a": [1, 2]})));
        assert_eq!(extract_json("```\n[1]\n```"), Some(json!([1])));
        let prose = "Sure! The answer is {\"b\": true} as asked.";
        assert_eq!(extract_json(prose), Some(json!({"b": true})));
        assert_eq!(extract_json("A list: [3, 4]."), Some(json!([3, 4])));
    }

    #[test]
    fn no_json_is_none() {
        assert_eq!(extract_json("I cannot help with that."), None);
        assert_eq!(extract_json("{ broken"), None);
        assert_eq!(extract_json("} backwards {"), None);
        assert_eq!(extract_json("42"), None);
        assert_eq!(extract_json("```\n\"text\"\n```"), None);
    }
}
