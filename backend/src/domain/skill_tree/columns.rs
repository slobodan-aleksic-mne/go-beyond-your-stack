//! The tree's left side as two columns: "Your language" (a language of the 16 `STACK_TIERS` rows)
//! and "Your frameworks & tools" (everything else the user has), each only when it has skills.

use std::collections::{HashMap, HashSet};

use super::links::Lineage;
use super::{SkillTree, TreeEdge, merged, needs};
use crate::domain::SkillId;

impl SkillTree {
    /// Splits column 0 ("Your stack") into language and frameworks & tools, hangs each left
    /// skill under its nearest shown ancestor, and leaves out empty columns.
    #[must_use]
    pub fn with_home_columns(
        mut self,
        lineage: &Lineage<'_>,
        languages: &HashSet<SkillId>,
    ) -> Self {
        let home: Vec<SkillId> = self
            .nodes
            .iter()
            .filter(|n| n.column == 0)
            .map(|n| n.id)
            .collect();
        let (langs, tools): (Vec<SkillId>, Vec<SkillId>) =
            home.iter().partition(|id| languages.contains(id));
        let ids: HashSet<SkillId> = home.iter().copied().collect();
        // A language linked straight to a step crosses the tools column: the tools start one row
        // lower so that line has its own lane.
        let crosses = self
            .edges
            .iter()
            .any(|e| langs.contains(&e.from) && !ids.contains(&e.to));
        let skip = usize::from(crosses && !tools.is_empty());
        let mut left = Vec::new();
        if !langs.is_empty() {
            left.push(("language".to_owned(), "Your language".to_owned()));
        }
        if !tools.is_empty() {
            left.push(("tools".to_owned(), "Your frameworks & tools".to_owned()));
        }
        let tool_column = usize::from(!langs.is_empty());
        let place: HashMap<SkillId, (usize, usize)> = langs
            .iter()
            .enumerate()
            .map(|(row, id)| (*id, (0, row)))
            .chain(
                tools
                    .iter()
                    .enumerate()
                    .map(|(row, id)| (*id, (tool_column, row + skip))),
            )
            .collect();
        let parent_edges: Vec<TreeEdge> = home
            .iter()
            .filter_map(|id| lineage.nearest_in(*id, &ids).map(|p| needs(p, *id)))
            .collect();
        let drawn = |e: &TreeEdge| {
            parent_edges
                .iter()
                .any(|p| p.from == e.from && p.to == e.to)
        };
        let rest: Vec<TreeEdge> = self.edges.iter().filter(|e| !drawn(e)).copied().collect();
        for node in &mut self.nodes {
            let id = node.id;
            (node.column, node.row) = place
                .get(&id)
                .copied()
                .unwrap_or((node.column + left.len() - 1, node.row));
            node.needs = merged(
                &node.needs,
                parent_edges.iter().filter(|e| e.to == id).map(|e| e.from),
            );
            node.unlocks = merged(
                &node.unlocks,
                parent_edges.iter().filter(|e| e.from == id).map(|e| e.to),
            );
        }
        self.edges = parent_edges.into_iter().chain(rest).collect();
        self.rows = self.rows.max(tools.len() + skip);
        left.extend(self.columns.drain(1..));
        self.columns = left;
        self.without_empty_columns()
    }
}
