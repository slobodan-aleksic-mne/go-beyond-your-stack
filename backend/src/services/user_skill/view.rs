//! The Profile skills panel: rows grouped by category and sorted inside each group, each with
//! the warning its removal needs, and quick-add from the home stack's part of the graph.

use std::collections::HashSet;

use super::UserSkillService;
use crate::domain::graph::category::GROUPS;
use crate::domain::graph::quick_add::{QuickAddSkill, quick_adds};
use crate::domain::graph::{Category, SkillGraph};
use crate::domain::skill_use::{Usage, usage};
use crate::domain::user_skill::remove_warning;
use crate::domain::{SkillFilter, SkillId, SkillSort, UserId, UserSkill};
use crate::services::ServiceResult;

/// One skill on Profile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillRow {
    /// The skill with its level and years.
    pub skill: UserSkill,
    /// On the profile itself, not only learned on a path.
    pub on_profile: bool,
    /// A learning path taught it.
    pub learned: bool,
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
    /// The panel for `user`: the skills `filter` keeps, in `sort` order; 404 for an unknown
    /// user. A skill finished on a path is listed once it has a level.
    pub async fn list(
        &self,
        user: UserId,
        filter: SkillFilter,
        sort: SkillSort,
    ) -> ServiceResult<UserSkillView> {
        let profile = self.users.get(user).await?;
        let skills = self.user_skills.list(user).await?;
        let graph = SkillGraph::new(self.skills.graph(Some(user)).await?);
        let (roles, projects) = (
            self.roles.list(user).await?,
            self.projects.list(user).await?,
        );
        let this_year = self.clock.this_year();
        let held_ids: Vec<SkillId> = skills.iter().map(|s| s.skill_id).collect();
        let held: HashSet<SkillId> = held_ids.iter().copied().collect();
        let finished = self.learned.finished(user).await?;
        let taught = self.learned.get(user).await?.skills;
        let taught = taught.into_iter().filter(|s| !held.contains(&s.skill_id));
        let mut by_use: Vec<(UserSkill, Usage)> = skills
            .into_iter()
            .chain(taught)
            .map(|mut skill| {
                let mut found = usage(skill.skill_id, &roles, &projects, this_year);
                if finished.contains(&skill.skill_id) {
                    found.last_year = this_year;
                }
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
                on_profile: held.contains(&skill.skill_id),
                learned: finished.contains(&skill.skill_id),
                category: graph.category(skill.skill_id),
                remove_warning: remove_warning(&names),
                usage,
                skill,
            }
        });
        let kept = |row: &SkillRow| match filter {
            SkillFilter::All => true,
            SkillFilter::Experience => row.on_profile,
            SkillFilter::Path => row.learned,
        };
        let rows: Vec<SkillRow> = rows.filter(kept).collect();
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
        let quick_add = quick_adds(&graph, &home, &(&held | &finished));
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
