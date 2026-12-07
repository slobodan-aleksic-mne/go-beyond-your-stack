//! The fallback: skills the description names, then skills its words point at
//! (`seed/project_keywords.json`), the one with the most words first.

use super::{ProjectSkill, SKILLS_MAX};
use crate::domain::SkillId;
use crate::domain::graph::GraphNode;
use crate::domain::stack_suggestion::SuggestionSource;
use crate::domain::words::{has_word, names};

/// The words that point at a skill.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectKeyword {
    /// The skill.
    pub skill_id: SkillId,
    /// Why a project with these words needs it.
    pub reason: String,
    /// The words, lowercase.
    pub words: Vec<String>,
}

/// Up to five of `candidates` that `description` names or points at; may be empty.
#[must_use]
pub fn keyword_skills(
    keywords: &[ProjectKeyword],
    description: &str,
    candidates: &[&GraphNode],
) -> Vec<ProjectSkill> {
    let text = description.to_lowercase();
    let named = (candidates.iter())
        .filter(|n| names(description, &n.name))
        .map(|n| (n, "Your description names it.".to_owned()));
    let mut pointed: Vec<(usize, &&GraphNode, String)> = Vec::new();
    for keyword in keywords {
        let words: Vec<&String> = (keyword.words.iter())
            .filter(|w| has_word(&text, w))
            .collect();
        let node = candidates.iter().find(|n| n.id == keyword.skill_id);
        if let (Some(word), Some(node)) = (words.first(), node) {
            let reason = format!("You mention “{word}”. {}", keyword.reason);
            pointed.push((words.len(), node, reason));
        }
    }
    // Most words first; the file's order breaks ties.
    pointed.sort_by_key(|(count, _, _)| std::cmp::Reverse(*count));
    let mut kept: Vec<ProjectSkill> = Vec::new();
    for (node, reason) in named.chain(pointed.into_iter().map(|(_, n, r)| (n, r))) {
        if kept.len() < SKILLS_MAX && !kept.iter().any(|k| k.skill_id == node.id) {
            kept.push(ProjectSkill::new(node, reason, SuggestionSource::Fallback));
        }
    }
    kept
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::graph::lookup::tests::graph;

    fn found(description: &str) -> Vec<(String, String)> {
        let (g, id) = graph();
        let keyword = |name: &str, words: &[&str]| ProjectKeyword {
            skill_id: id(name),
            reason: "Because.".into(),
            words: words.iter().map(|w| (*w).to_owned()).collect(),
        };
        let keywords = [
            keyword("CSS", &["page"]),
            keyword("SQL", &["shop", "orders"]),
            keyword("Cobol", &["bank"]),
            keyword("Git", &["page"]),
        ];
        (keyword_skills(&keywords, description, &g.sorted()).into_iter())
            .map(|s| (s.name, s.reason))
            .collect()
    }

    #[test]
    fn named_skills_come_first_then_the_most_words() {
        let skills = found("A SHOP page with orders, in git");
        assert_eq!(
            skills,
            [
                ("Git".into(), "Your description names it.".into()),
                ("SQL".into(), "You mention “shop”. Because.".into()),
                ("CSS".into(), "You mention “page”. Because.".into()),
            ]
        );
    }

    #[test]
    fn at_most_five_and_none_without_a_match() {
        assert_eq!(found("Git SQL CSS Express Angular Tailwind").len(), 5);
        assert_eq!(found("A bank, or a homepage"), []);
    }
}
