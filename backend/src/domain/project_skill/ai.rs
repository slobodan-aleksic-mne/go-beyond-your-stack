//! The AI's skills as the model returns them, checked: only candidates, each once, at most five,
//! each with a short reason.

use serde::Deserialize;

use super::{ProjectSkill, SKILLS_MAX};
use crate::domain::graph::GraphNode;
use crate::domain::stack_suggestion::SuggestionSource;

/// The longest reason.
const REASON_MAX: usize = 200;

/// One skill as the model names it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct AiProjectSkill {
    /// A candidate's name.
    pub name: String,
    /// Why the project needs it.
    pub reason: String,
}

/// The model's reply.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct AiProjectSkills {
    /// Its skills, most important first.
    pub skills: Vec<AiProjectSkill>,
}

impl AiProjectSkills {
    /// The skills among `candidates`, or `None` when none is or a kept one has no usable
    /// reason. Unknown skills are dropped, never invented.
    #[must_use]
    pub fn checked(self, candidates: &[&GraphNode]) -> Option<Vec<ProjectSkill>> {
        let mut kept: Vec<ProjectSkill> = Vec::new();
        for skill in self.skills {
            let name = skill.name.trim();
            let found = (candidates.iter()).find(|n| n.name.eq_ignore_ascii_case(name));
            let Some(node) = found else { continue };
            if kept.len() == SKILLS_MAX || kept.iter().any(|k| k.skill_id == node.id) {
                continue;
            }
            let reason = skill.reason.trim();
            if reason.is_empty() || reason.chars().count() > REASON_MAX {
                return None;
            }
            let reason = reason.to_owned();
            kept.push(ProjectSkill::new(node, reason, SuggestionSource::Ai));
        }
        (!kept.is_empty()).then_some(kept)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::graph::lookup::tests::graph;

    fn checked(skills: &[(&str, &str)]) -> Option<Vec<String>> {
        let (g, _) = graph();
        let skills = (skills.iter())
            .map(|(name, reason)| AiProjectSkill {
                name: (*name).into(),
                reason: (*reason).into(),
            })
            .collect();
        let kept = AiProjectSkills { skills }.checked(&g.sorted())?;
        Some(kept.into_iter().map(|k| k.name).collect())
    }

    #[test]
    fn known_skills_are_kept_once_and_at_most_five() {
        let many = [
            ("cobol", "x"),
            (" git ", "x"),
            ("Git", "again"),
            ("SQL", "x"),
            ("CSS", "x"),
            ("Express", "x"),
            ("Angular", "x"),
            ("Tailwind", ""),
        ];
        let kept = checked(&many).unwrap();
        assert_eq!(kept, ["Git", "SQL", "CSS", "Express", "Angular"]);
    }

    #[test]
    fn nothing_known_or_a_bad_reason_is_refused() {
        assert_eq!(checked(&[]), None);
        assert_eq!(checked(&[("cobol", "x")]), None);
        assert_eq!(checked(&[("Git", " ")]), None);
        assert_eq!(checked(&[("Git", &"é".repeat(201))]), None);
        assert!(checked(&[("Git", &"é".repeat(200))]).is_some());
    }
}
