//! What the role and project use cases share: the input for one skill link, and turning the
//! sent links into stored ones (custom names created, unknown ids refused, parents added).

use crate::domain::experience::with_parents;
use crate::domain::graph::SkillGraph;
use crate::domain::validation::NAME_MAX;
use crate::domain::{FieldErrors, LinkedSkill, SkillLink, UserId};
use crate::ports::SkillRepository;
use crate::services::user_skill::NewSkill;
use crate::services::{ServiceError, ServiceResult};

/// One skill a role or project used, as sent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkInput {
    /// A stored skill, or a name for a custom one.
    pub skill: NewSkill,
    /// 1 to 5.
    pub level: u8,
}

/// A stored item with its links as Experience shows them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Linked<T> {
    /// The role or project.
    pub item: T,
    /// Its skills, parents first.
    pub skills: Vec<LinkedSkill>,
}

/// The levels of `links`, for the checks.
#[must_use]
pub fn levels(links: &[LinkInput]) -> Vec<u8> {
    links.iter().map(|link| link.level).collect()
}

/// Records a message under `field` for a custom name that is empty or too long.
pub fn check_names(errors: &mut FieldErrors, field: &str, links: &[LinkInput]) {
    for link in links {
        if let NewSkill::Custom(name) = &link.skill {
            errors.text(field, name, NAME_MAX);
        }
    }
}

/// Each list of links as stored: custom names found or created (by `user`), every id checked
/// (404 "skill" for an unknown one), each list with its parents. Also returns the graph,
/// reloaded when a custom skill was created.
pub async fn resolve(
    skills: &dyn SkillRepository,
    user: UserId,
    lists: &[&[LinkInput]],
) -> ServiceResult<(SkillGraph, Vec<Vec<SkillLink>>)> {
    let mut graph = SkillGraph::new(skills.graph(Some(user)).await?);
    let all = || lists.iter().flat_map(|list| list.iter());
    // Every id is checked before a custom skill is written, so a refused request leaves none.
    if all().any(|link| matches!(link.skill, NewSkill::Known(id) if graph.get(id).is_none())) {
        return Err(ServiceError::NotFound("skill"));
    }
    let mut created = false;
    for link in all() {
        if let NewSkill::Custom(name) = &link.skill
            && graph.named(name).is_none()
        {
            skills.find_or_create_custom(name.trim(), user).await?;
            created = true;
        }
    }
    if created {
        graph = SkillGraph::new(skills.graph(Some(user)).await?);
    }
    let mut stored = Vec::with_capacity(lists.len());
    for list in lists {
        let mut links = Vec::with_capacity(list.len());
        for link in *list {
            let node = match &link.skill {
                NewSkill::Known(id) => graph.get(*id),
                NewSkill::Custom(name) => graph.named(name),
            };
            let node = node.ok_or(ServiceError::NotFound("skill"))?;
            links.push(SkillLink {
                skill_id: node.id,
                level: link.level,
            });
        }
        stored.push(with_parents(&graph, &links));
    }
    Ok((graph, stored))
}
