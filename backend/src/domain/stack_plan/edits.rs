//! The user's gap edits applied to a plan: removed skills leave it (and the prerequisites that
//! pointed at them), added ones join as the user's, placed by the skill graph: a language
//! starts fresh in Tier 1; anything else builds on its nearest graph parent in the plan
//! (PHP → Laravel), or is ready at once when the user has that parent; a skill with no parent
//! (or a custom one) goes after the plan's basics.

use std::collections::HashMap;

use super::added::{added_step, place};
use super::fit::{Have, for_user, with_profile};
use super::owned::{with_known, without_owned};
use super::{PlanSkill, StackPlan};
use crate::domain::SkillId;
use crate::domain::graph::SkillGraph;
use crate::domain::project_skill::ReviewStatus;
use crate::domain::user_custom_skill_draft::CustomDraft;

/// A skill the user added to the gap.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddedSkill {
    /// The skill.
    pub skill_id: SkillId,
    /// Its name.
    pub name: String,
    /// Added after the path was finished: it follows the capstone.
    pub after_capstone: bool,
    /// Why a project needs it, for an approved suggestion.
    pub reason: Option<String>,
    /// A custom skill's draft; its step is built from it.
    pub custom: Option<CustomDraft>,
}

/// One gap edit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GapEdit {
    /// Remove a skill (kept for history as `removed`).
    Remove(SkillId),
    /// Put a removed plan skill back in its place (before the path is built).
    Restore(SkillId),
    /// Add a skill as the user's (`approved`, source `user`).
    Add(Box<AddedSkill>),
    /// Reject a project's suggestion, or put it back up for review; it leaves the gap.
    Review(SkillId, ReviewStatus),
}

/// The gap edits of one goal, in the order they were made.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GapEdits {
    /// Plan skills the user removed.
    pub removed: Vec<SkillId>,
    /// Skills the user added.
    pub added: Vec<AddedSkill>,
}

impl GapEdits {
    /// The edits after `edit`, as the stored rows read back (one row per skill).
    pub fn apply(&mut self, edit: &GapEdit) {
        let skill = match edit {
            GapEdit::Remove(skill) | GapEdit::Restore(skill) | GapEdit::Review(skill, _) => *skill,
            GapEdit::Add(added) => added.skill_id,
        };
        self.removed.retain(|id| *id != skill);
        self.added.retain(|a| a.skill_id != skill);
        match edit {
            GapEdit::Remove(_) => self.removed.push(skill),
            GapEdit::Restore(_) | GapEdit::Review(..) => {}
            GapEdit::Add(added) => self.added.push((**added).clone()),
        }
    }
}

/// `base` as this user edited its gap, fitted to what they have. `tier` replaces a graph plan's
/// distance with the one from the user's home stack.
#[must_use]
pub fn edited(
    base: &StackPlan,
    have: &Have,
    edits: &GapEdits,
    graph: &SkillGraph,
    tier: Option<&str>,
) -> StackPlan {
    let mut plan = if base.from_graph {
        without_owned(base, have)
    } else {
        for_user(base, have)
    };
    if let (true, Some(tier)) = (base.from_graph, tier) {
        tier.clone_into(&mut plan.tier);
    }
    let removed: Vec<&str> = plan
        .skills
        .iter()
        .filter(|s| edits.removed.contains(&s.skill_id))
        .map(|s| s.id.as_str())
        .collect();
    let back = |s: &PlanSkill| edits.added.iter().any(|a| a.skill_id == s.skill_id);
    let kept: Vec<PlanSkill> = plan
        .skills
        .iter()
        .filter(|s| !removed.contains(&s.id.as_str()) && !back(s))
        .map(|s| PlanSkill {
            needs: s
                .needs
                .iter()
                .filter(|n| !removed.contains(&n.as_str()))
                .cloned()
                .collect(),
            ..s.clone()
        })
        .collect();
    let basics: Vec<String> = kept
        .iter()
        .filter(|s| s.tier == 1)
        .take(1)
        .map(|s| s.id.clone())
        .collect();
    // Never learn twice: an added skill the user has since got is no step.
    let to_learn: Vec<&AddedSkill> = edits
        .added
        .iter()
        .filter(|a| !have.contains(&a.skill_id))
        .collect();
    let mut in_plan: HashMap<SkillId, String> =
        kept.iter().map(|s| (s.skill_id, s.id.clone())).collect();
    for added in &to_learn {
        let id = base
            .skills
            .iter()
            .find(|s| s.skill_id == added.skill_id)
            .map_or_else(|| added.skill_id.0.to_string(), |s| s.id.clone());
        in_plan.insert(added.skill_id, id);
    }
    let placed = to_learn.iter().map(|added| {
        let (tier, needs) = place(graph, added, &in_plan, have, &basics);
        PlanSkill {
            tier,
            needs,
            added: true,
            after_capstone: added.after_capstone,
            ..added_step(base, graph, added)
        }
    });
    plan.skills = kept.into_iter().chain(placed).collect();
    if base.from_graph {
        plan
    } else {
        with_known(&with_profile(&plan, have), have)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::graph::lookup::tests::graph;
    use crate::domain::stack_plan::tests::{plan, skill};
    use crate::domain::stack_plan::{PlanExtra, Resource};

    /// Plan step `id` that is graph skill `name`.
    fn at(graph_id: SkillId, id: &str, tier: u8, needs: &[&str]) -> PlanSkill {
        PlanSkill {
            skill_id: graph_id,
            tier,
            ..skill(id, needs)
        }
    }

    /// The user added `name` (looked up in the test graph).
    fn added(id: SkillId, name: &str) -> AddedSkill {
        AddedSkill {
            skill_id: id,
            name: name.into(),
            after_capstone: false,
            reason: None,
            custom: None,
        }
    }

    /// js (Tier 1) → node → pg.
    fn base(id: &impl Fn(&str) -> SkillId) -> StackPlan {
        plan(vec![
            at(id("JavaScript"), "js", 1, &[]),
            at(id("Node.js"), "node", 2, &["js"]),
            at(id("PostgreSQL"), "pg", 2, &["node"]),
        ])
    }

    /// The placed skill named `name`.
    fn find<'a>(plan: &'a StackPlan, name: &str) -> &'a PlanSkill {
        plan.skills.iter().find(|s| s.name == name).unwrap()
    }

    #[test]
    fn a_restore_drops_the_row_an_add_or_remove_made() {
        let (_, id) = graph();
        let mut edits = GapEdits::default();
        edits.apply(&GapEdit::Remove(id("Node.js")));
        edits.apply(&GapEdit::Add(Box::new(added(id("Terraform"), "Terraform"))));
        assert_eq!(edits.removed, [id("Node.js")]);
        edits.apply(&GapEdit::Restore(id("Node.js")));
        edits.apply(&GapEdit::Review(id("Terraform"), ReviewStatus::Rejected));
        assert_eq!(edits, GapEdits::default());
    }

    #[test]
    fn removed_skills_leave_with_the_needs_that_pointed_at_them() {
        let (g, id) = graph();
        let edits = GapEdits {
            removed: vec![id("Node.js")],
            added: Vec::new(),
        };
        let plan = edited(&base(&id), &Have::new(), &edits, &g, None);
        let ids: Vec<_> = plan.skills.iter().map(|s| s.id.as_str()).collect();
        assert_eq!(ids, ["js", "pg"]);
        assert_eq!(plan.skills[1].needs, [] as [std::string::String; 0]);
    }

    #[test]
    fn added_skills_are_placed_by_the_graph() {
        let (g, id) = graph();
        let names = [
            "Terraform",
            "TypeScript",
            "Express",
            "Angular",
            "Git",
            "My tool",
            "Tailwind",
        ];
        let edits = GapEdits {
            removed: Vec::new(),
            added: names.iter().map(|n| added(id(n), n)).collect(),
        };
        let have = Have::from([id("CSS")]);
        let plan = edited(&base(&id), &have, &edits, &g, None);
        let place = |name| {
            let s = find(&plan, name);
            (s.tier, s.needs.clone(), s.added)
        };
        assert_eq!(
            place("TypeScript"),
            (1, vec![], true),
            "a language starts fresh"
        );
        assert_eq!(
            place("Express"),
            (2, vec!["node".to_owned()], true),
            "on its parent in the plan"
        );
        let ts = id("TypeScript").0.to_string();
        assert_eq!(
            place("Angular"),
            (2, vec![ts], true),
            "on another added skill"
        );
        assert_eq!(
            place("Tailwind").1,
            Vec::<String>::new(),
            "the user has CSS: ready at once"
        );
        assert_eq!(place("Git").1, ["js"], "no parent: after the basics");
        assert_eq!(
            place("Terraform").1,
            ["js"],
            "no parent in the plan or held"
        );
        let custom = find(&plan, "My tool");
        assert_eq!(custom.needs, ["js"]);
        assert!(
            custom
                .new_concept
                .as_deref()
                .unwrap()
                .starts_with("A custom skill")
        );
        assert_eq!(
            (custom.hours, custom.why.as_str()),
            (4, "You added it to this goal.")
        );
    }

    /// A custom skill `name` added with a draft that builds on `on`.
    fn drafted(id: &impl Fn(&str) -> SkillId, name: &str, on: &[&str]) -> AddedSkill {
        use crate::domain::UserCustomSkillDraftId;
        use crate::domain::user_custom_skill_draft::*;
        let prerequisites = (on.iter())
            .map(|n| DraftPrerequisite {
                skill_id: id(n),
                name: (*n).into(),
                reason: "first".into(),
            })
            .collect();
        AddedSkill {
            custom: Some(CustomDraft {
                id: UserCustomSkillDraftId::new(),
                name: name.into(),
                source: DraftSource::Ai,
                details: CustomDetails {
                    description: format!("{name} for jobs."),
                    prerequisites,
                    hours: 6,
                    transfer_note: "Like Celery.".into(),
                    checklist: vec!["Set up".into(), "One job runs".into()],
                },
            }),
            ..added(id(name), name)
        }
    }

    #[test]
    fn a_custom_skill_builds_on_its_drafts_prerequisites() {
        let (g, id) = graph();
        let edits = GapEdits {
            removed: Vec::new(),
            added: vec![
                drafted(&id, "Queue", &["Node.js", "Git"]),
                drafted(&id, "Styles", &["CSS"]),
                drafted(&id, "Hooks", &["Git"]),
                drafted(&id, "Notes", &[]),
            ],
        };
        let have = Have::from([id("CSS")]);
        let plan = edited(&base(&id), &have, &edits, &g, None);
        let queue = find(&plan, "Queue");
        assert_eq!(
            (queue.tier, queue.needs.clone()),
            (2, vec!["node".to_owned()])
        );
        assert_eq!((queue.hours, queue.why.as_str()), (6, "Queue for jobs."));
        assert_eq!(queue.exercise.items, ["Set up", "One job runs"]);
        assert_eq!(
            (queue.transfer.as_str(), queue.template.as_str()),
            ("Like Celery.", "Like Celery.")
        );
        assert!(
            queue
                .new_concept
                .as_deref()
                .unwrap()
                .contains("what its draft builds on")
        );
        assert_eq!(
            find(&plan, "Styles").needs,
            Vec::<String>::new(),
            "the user has CSS"
        );
        assert_eq!(
            find(&plan, "Hooks").needs,
            ["js"],
            "nothing of it in the plan or held"
        );
        assert_eq!(
            find(&plan, "Notes").needs,
            ["js"],
            "no prerequisites: after the basics"
        );
    }

    #[test]
    fn a_removed_plan_skill_added_back_keeps_its_notes_and_extras_bring_their_link() {
        let (g, id) = graph();
        let mut base = base(&id);
        let link = Resource {
            kind: "docs".into(),
            title: "Git book".into(),
            url: "https://git-scm.com/book".into(),
        };
        base.extras.push(PlanExtra {
            id: "git".into(),
            name: "Git".into(),
            hours: 6,
            resource: Some(link.clone()),
            skill: None,
            skill_id: id("Git"),
        });
        let edits = GapEdits {
            removed: vec![id("Node.js")],
            added: vec![
                added(id("Node.js"), "Node.js"),
                AddedSkill {
                    after_capstone: true,
                    ..added(id("Git"), "Git")
                },
            ],
        };
        let plan = edited(&base, &Have::new(), &edits, &g, None);
        let node = find(&plan, "node");
        assert_eq!(
            (node.id.as_str(), node.needs.clone(), node.added),
            ("node", vec!["js".to_owned()], true)
        );
        let git = find(&plan, "Git");
        assert_eq!(
            (git.hours, git.resources.clone(), git.after_capstone),
            (6, vec![link], true)
        );
    }

    #[test]
    fn graph_plans_take_the_home_distance_and_skills_held_are_never_steps() {
        let (g, id) = graph();
        let graph_plan = StackPlan {
            from_graph: true,
            ..base(&id)
        };
        let edits = GapEdits {
            removed: Vec::new(),
            added: vec![added(id("Git"), "Git")],
        };
        let have = Have::from([id("JavaScript"), id("Git")]);
        let plan = edited(&graph_plan, &have, &edits, &g, Some("close"));
        assert_eq!(plan.tier, "close");
        let ids: Vec<_> = plan.skills.iter().map(|s| s.id.as_str()).collect();
        assert_eq!(ids, ["node", "pg"]);
        assert_eq!(
            edited(&graph_plan, &have, &GapEdits::default(), &g, None).tier,
            "far"
        );
    }
}
