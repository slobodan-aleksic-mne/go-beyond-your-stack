//! The Profile skills panel: rows grouped by category and sorted inside each group, each with
//! the warning its removal needs, and quick-add from the home stack's part of the graph.

use std::collections::HashSet;

use super::UserSkillService;
use crate::domain::graph::category::GROUPS;
use crate::domain::graph::quick_add::{home_chain, quick_add};
use crate::domain::graph::{Category, SkillGraph, SkillRef};
use crate::domain::skill_use::{Usage, usage};
use crate::domain::user_skill::remove_warning;
use crate::domain::{SkillId, SkillSort, UserId, UserSkill};
use crate::services::ServiceResult;

/// One skill on Profile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillRow {
    /// The skill with its level and years.
    pub skill: UserSkill,
    /// Its category.
    pub category: Category,
    /// Set when held skills build on it: removing it removes them too.
    pub remove_warning: Option<String>,
    /// The roles and projects that used it; their years replace the typed ones in `skill`.
    pub usage: Usage,
}

/// One Profile group ("Languages") with its rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillGroup {
    /// "languages".
    pub id: &'static str,
    /// "Languages".
    pub title: &'static str,
    /// Its skills in the chosen order.
    pub rows: Vec<SkillRow>,
}

/// A quick-add suggestion with the parents the user lacks for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuickAddSkill {
    /// The skill.
    pub skill: SkillRef,
    /// Its missing ancestors, outermost first.
    pub parents: Vec<SkillRef>,
}

/// The whole panel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserSkillView {
    /// Non-empty groups in display order.
    pub groups: Vec<SkillGroup>,
    /// "Common for Django developers".
    pub quick_add_label: String,
    /// Up to four suggestions.
    pub quick_add: Vec<QuickAddSkill>,
}

impl UserSkillService {
    /// The panel for `user` with rows in `sort` order; 404 for an unknown user.
    pub async fn list(&self, user: UserId, sort: SkillSort) -> ServiceResult<UserSkillView> {
        let profile = self.users.get(user).await?;
        let skills = self.user_skills.list(user).await?;
        let graph = SkillGraph::new(self.skills.graph().await?);
        let (roles, projects) = (
            self.roles.list(user).await?,
            self.projects.list(user).await?,
        );
        let this_year = self.clock.this_year();
        let held_ids: Vec<SkillId> = skills.iter().map(|s| s.skill_id).collect();
        let held: HashSet<SkillId> = held_ids.iter().copied().collect();
        let mut by_use: Vec<(UserSkill, Usage)> = skills
            .into_iter()
            .map(|mut skill| {
                let found = usage(skill.skill_id, &roles, &projects, this_year);
                // Years a role or project gives replace the typed ones.
                skill.years = found.years.unwrap_or(skill.years);
                (skill, found)
            })
            .collect();
        sort.sort(&mut by_use, |(skill, _)| skill, |(_, u)| u.last_year);
        let rows = by_use.into_iter().map(|(skill, usage)| {
            let below = graph.descendants_in(skill.skill_id, &held_ids);
            let names: Vec<&str> = below
                .iter()
                .filter_map(|id| graph.get(*id))
                .map(|n| n.name.as_str())
                .collect();
            SkillRow {
                category: graph.category(skill.skill_id),
                remove_warning: remove_warning(&names),
                usage,
                skill,
            }
        });
        let rows: Vec<SkillRow> = rows.collect();
        let groups = GROUPS
            .iter()
            .map(|&(id, title, _)| SkillGroup {
                id,
                title,
                rows: rows
                    .iter()
                    .filter(|r| r.category.group() == id)
                    .cloned()
                    .collect(),
            })
            .filter(|group| !group.rows.is_empty())
            .collect();
        let home = profile.home_stack.unwrap_or_default();
        let chain = home_chain(&graph, &home);
        let quick_add = quick_add(&graph, &chain, &held)
            .into_iter()
            .filter_map(|id| {
                let skill = graph.reference(id)?;
                let parents = graph.missing_refs(id, &held);
                Some(QuickAddSkill { skill, parents })
            })
            .collect();
        let quick_add_label = match home.rsplit(" / ").next().filter(|h| !h.is_empty()) {
            Some(framework) => format!("Common for {framework} developers"),
            None => "Common for developers".to_owned(),
        };
        Ok(UserSkillView {
            groups,
            quick_add_label,
            quick_add,
        })
    }
}
