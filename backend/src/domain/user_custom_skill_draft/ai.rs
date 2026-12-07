//! The AI's draft as the model returns it, checked: lengths, hours, 3–5 checks, and only
//! prerequisites from the plan or the user's skills, found in the skill graph by name (any
//! other is dropped, never invented).

use serde::Deserialize;

use super::{CustomDetails, DraftPrerequisite};
use crate::domain::SkillId;
use crate::domain::graph::SkillGraph;

/// The longest description or transfer note.
const TEXT_MAX: usize = 600;
/// The most prerequisites kept.
const PREREQUISITES_MAX: usize = 3;

/// A prerequisite as the model names it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct AiPrerequisite {
    /// A graph skill's name.
    pub name: String,
    /// Why it comes first.
    pub reason: String,
}

/// The model's reply.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiDraft {
    /// What the skill is.
    pub description: String,
    /// What to learn first.
    #[serde(default)]
    pub prerequisites: Vec<AiPrerequisite>,
    /// Study hours (any number: rounded to the nearest whole hour).
    pub hours: f64,
    /// How it relates to the home stack.
    pub transfer_note: String,
    /// 3–5 checks.
    pub checklist: Vec<String>,
}

/// `text` trimmed, when it has 1 to `max` characters.
fn fits(text: &str, max: usize) -> Option<String> {
    let text = text.trim();
    (!text.is_empty() && text.chars().count() <= max).then(|| text.to_owned())
}

impl AiDraft {
    /// The draft's details, or `None` when it breaks a rule. A prerequisite must be `allowed`
    /// (in the plan or the user's); `skill` (the new skill, when the graph has it) is never its
    /// own prerequisite.
    #[must_use]
    pub fn checked(
        self,
        graph: &SkillGraph,
        skill: Option<SkillId>,
        allowed: impl Fn(SkillId) -> bool,
    ) -> Option<CustomDetails> {
        let checklist: Option<Vec<String>> = (self.checklist.iter())
            .map(|item| fits(item, super::ITEM_MAX))
            .collect();
        let checklist = checklist.filter(|c| (3..=5).contains(&c.len()))?;
        let mut prerequisites: Vec<DraftPrerequisite> = Vec::new();
        for p in self.prerequisites {
            let Some(node) = graph.named(&p.name).filter(|n| allowed(n.id)) else {
                continue;
            };
            let known = prerequisites.iter().any(|q| q.skill_id == node.id);
            if known || Some(node.id) == skill || prerequisites.len() == PREREQUISITES_MAX {
                continue;
            }
            prerequisites.push(DraftPrerequisite {
                skill_id: node.id,
                name: node.name.clone(),
                reason: fits(&p.reason, 200)?,
            });
        }
        Some(CustomDetails {
            description: fits(&self.description, TEXT_MAX)?,
            prerequisites,
            hours: (1..=40u8).find(|h| (f64::from(*h) - self.hours).abs() <= 0.5)?,
            transfer_note: fits(&self.transfer_note, TEXT_MAX)?,
            checklist,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::graph::lookup::tests::graph;

    fn reply(prerequisites: &[&str]) -> AiDraft {
        AiDraft {
            description: " A job queue. ".into(),
            prerequisites: (prerequisites.iter())
                .map(|n| AiPrerequisite {
                    name: (*n).into(),
                    reason: "first".into(),
                })
                .collect(),
            hours: 5.0,
            transfer_note: "Like Celery.".into(),
            checklist: vec!["a".into(), "b".into(), " c ".into()],
        }
    }

    #[test]
    fn only_graph_skills_are_prerequisites_at_most_three_never_itself() {
        let (g, id) = graph();
        let names = [
            "node.js", "Atlantis", "Node.js", "Git", "Express", "SQL", "CSS",
        ];
        let d = reply(&names)
            .checked(&g, Some(id("Express")), |_| true)
            .unwrap();
        let kept: Vec<&str> = d.prerequisites.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(kept, ["Node.js", "Git", "SQL"]);
        assert_eq!(
            (d.description.as_str(), d.checklist[2].as_str()),
            ("A job queue.", "c")
        );
    }

    #[test]
    fn a_skill_outside_the_plan_and_profile_is_dropped_and_hours_are_rounded() {
        let (g, id) = graph();
        let mut d = reply(&["Git", "SQL"]);
        d.hours = 4.6;
        let d = d.checked(&g, None, |s| s == id("SQL")).unwrap();
        let kept: Vec<&str> = d.prerequisites.iter().map(|p| p.name.as_str()).collect();
        assert_eq!((kept, d.hours), (vec!["SQL"], 5));
    }

    #[test]
    fn a_draft_that_breaks_a_rule_is_refused() {
        let (g, _) = graph();
        let ok = |d: AiDraft| d.checked(&g, None, |_| true).is_some();
        assert!(ok(reply(&[])));
        let mut d = reply(&[]);
        d.checklist.truncate(2);
        assert!(!ok(d), "fewer than three checks");
        let mut d = reply(&[]);
        d.checklist[0] = "x".repeat(121);
        assert!(!ok(d), "a check too long");
        let mut d = reply(&[]);
        d.hours = 40.6;
        assert!(!ok(d));
        let mut d = reply(&[]);
        d.hours = 0.4;
        assert!(!ok(d));
        let mut d = reply(&[]);
        d.description = " ".into();
        assert!(!ok(d));
        let mut d = reply(&["Git"]);
        d.prerequisites[0].reason = String::new();
        assert!(!ok(d), "a prerequisite needs its reason");
        let mut d = reply(&[]);
        d.transfer_note = "x".repeat(601);
        assert!(!ok(d));
    }
}
