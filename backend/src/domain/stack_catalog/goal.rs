//! The goal stacks (route 5): the same chains as the home stacks minus the user's own row,
//! nearest language first, each language followed by its frameworks. A chain with a
//! hand-written plan uses it; any other has a plan built from the graph.

use std::collections::{BTreeMap, HashSet};

use super::choice::StackChoice;
use super::{StackCatalog, goal_label, graph_key};
use crate::domain::stack_plan::StackPlan;
use crate::domain::stack_plan::fit::head_start;
use crate::domain::{SkillId, StackDistance};

impl StackCatalog {
    /// The goal stacks for home stack `home` (none: every row, no distance), with the head start
    /// its skills give. Hand-written goals no chain names ("TypeScript / Express") are left out.
    #[must_use]
    pub fn goal_choices(&self, home: &str) -> Vec<StackChoice> {
        let chain = self.home_chain(home);
        let row = chain.map_or("", |c| c.row.as_str());
        let have: Option<HashSet<SkillId>> = chain.map(|c| c.ids.iter().copied().collect());
        let by_label: BTreeMap<String, &String> = self
            .plans
            .iter()
            .filter(|(_, p)| !p.from_graph)
            .map(|(k, _)| (goal_label(&self.plans, k), k))
            .collect();
        // A chain ending in a row's language is a language, also under another one
        // ("JavaScript / TypeScript").
        let is_language = |ids: &[SkillId]| {
            ids.last()
                .is_some_and(|l| self.rows.iter().any(|r| r.language == *l))
        };
        let mut out: Vec<_> = self
            .chains
            .iter()
            .filter(|c| c.row != row)
            .filter_map(|c| {
                let key = by_label
                    .get(&c.label)
                    .map_or_else(|| graph_key(&c.label), |k| (*k).clone());
                let plan = self.plans.get(&key)?;
                let distance = self.distance(row, &key);
                let mut choice = goal_choice(plan, &key, &c.label, have.as_ref());
                choice.depth = c.ids.len() - 1;
                let kind = if is_language(&c.ids) {
                    "Language"
                } else {
                    "Framework"
                };
                let parts = [
                    Some(kind),
                    distance.map(StackDistance::label),
                    choice.hint.as_deref(),
                ];
                choice.hint = Some(parts.into_iter().flatten().collect::<Vec<_>>().join(" · "));
                choice.description = self
                    .descriptions
                    .get(&key)
                    .cloned()
                    .unwrap_or(choice.description);
                Some((distance, choice))
            })
            .collect();
        // Nearest language first; a stable sort keeps each language's frameworks under it.
        out.sort_by_key(|(distance, _)| distance.map_or(0, |d| d as u8));
        out.into_iter().map(|(_, choice)| choice).collect()
    }
}

/// One goal row; its hint holds only the head start until the list adds kind and distance.
fn goal_choice(
    plan: &StackPlan,
    key: &str,
    label: &str,
    have: Option<&HashSet<SkillId>>,
) -> StackChoice {
    let names: Vec<&str> = label.split(" / ").collect();
    let skills: Vec<&str> = plan.skills.iter().map(|s| s.short.as_str()).collect();
    let head = have.map_or(plan.head_start, |have| head_start(plan, have));
    let count = skills.len();
    let noun = if count == 1 { "skill" } else { "skills" };
    let summary = format!("{head}% head start · {count} core {noun}");
    let description = match names.as_slice() {
        [.., parent, last] if !plan.from_graph => {
            format!("{last} on {parent}, with carry-over notes from your stack.")
        }
        [.., parent, last] => format!("{last} on {parent}, from the skill graph."),
        _ => format!("{label} on its own: the language, its tests and a small tool."),
    };
    StackChoice {
        value: key.to_owned(),
        label: label.to_owned(),
        description,
        detail: format!("{summary} · {}", skills.join(", ")),
        hint: Some(format!("{head}% head start")),
        depth: 0,
    }
}
