//! Where a profile skill was used: the roles and projects linked to it, the years they cover
//! together (these replace the typed years) and the last year one used it (for "Most recent").

use uuid::Uuid;

use crate::domain::span::{Span, covered_years};
use crate::domain::{SkillId, UserProject, UserRole};

/// The longest label a skill's tag shows.
const LABEL_MAX: usize = 40;

/// A role or a project.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UseKind {
    /// A role.
    Role,
    /// A project.
    Project,
}

/// One tag on a skill row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillUse {
    /// The role's or project's id.
    pub id: Uuid,
    /// Which of the two.
    pub kind: UseKind,
    /// "Backend Engineer · Shopwave", cut to 40 characters.
    pub label: String,
}

/// Everything experience says about one skill.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Usage {
    /// The roles, then the projects, linked to it.
    pub uses: Vec<SkillUse>,
    /// The years they cover together; `None` when nothing links it (the typed years count).
    pub years: Option<u8>,
    /// The last year one of them ran; 0 for none.
    pub last_year: u16,
}

/// `text` cut to 40 characters with "…".
fn short(text: &str) -> String {
    if text.chars().count() > LABEL_MAX {
        let cut: String = text.chars().take(LABEL_MAX - 1).collect();
        format!("{cut}…")
    } else {
        text.to_owned()
    }
}

/// How `skill` was used across these roles and projects, as of `this_year`.
#[must_use]
pub fn usage(
    skill: SkillId,
    roles: &[UserRole],
    projects: &[UserProject],
    this_year: u16,
) -> Usage {
    let mut uses = Vec::new();
    let mut spans: Vec<Span> = Vec::new();
    for role in roles.iter().filter(|r| r.skills.contains(&skill)) {
        let label = if role.company.is_empty() {
            role.title.clone()
        } else {
            format!("{} · {}", role.title, role.company)
        };
        let (id, kind) = (role.id.0, UseKind::Role);
        uses.push(SkillUse {
            id,
            kind,
            label: short(&label),
        });
        spans.push(role.span);
    }
    for project in projects.iter().filter(|p| p.skills.contains(&skill)) {
        let (id, kind) = (project.id.0, UseKind::Project);
        uses.push(SkillUse {
            id,
            kind,
            label: short(&project.name),
        });
        spans.push(project.span);
    }
    let last_year = spans
        .iter()
        .map(|s| s.last_year(this_year))
        .max()
        .unwrap_or(0);
    let years = (!spans.is_empty()).then(|| covered_years(&spans, this_year));
    Usage {
        uses,
        years,
        last_year,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{UserProjectId, UserRoleId};

    #[test]
    fn roles_and_projects_give_tags_years_and_the_last_year() {
        let (git, sql) = (SkillId::new_custom(), SkillId::new_custom());
        let role = |company: &str, start, end| UserRole {
            id: UserRoleId::new(),
            title: "Backend Engineer".into(),
            company: company.into(),
            span: Span { start, end },
            skills: vec![git],
        };
        let roles = [role("Shopwave", 2019, Some(2021)), role("", 2021, None)];
        let project = UserProject {
            id: UserProjectId::new(),
            role: None,
            name: "A very long project name that goes on and on".into(),
            summary: String::new(),
            span: Span {
                start: 2010,
                end: Some(2011),
            },
            skills: vec![git],
        };
        let used = usage(git, &roles, std::slice::from_ref(&project), 2026);
        let labels: Vec<_> = used
            .uses
            .iter()
            .map(|u| (u.kind, u.label.as_str()))
            .collect();
        assert_eq!(labels[0], (UseKind::Role, "Backend Engineer · Shopwave"));
        assert_eq!(labels[1], (UseKind::Role, "Backend Engineer"));
        assert_eq!(
            labels[2],
            (UseKind::Project, "A very long project name that goes on a…")
        );
        assert_eq!(labels[2].1.chars().count(), 40);
        assert_eq!((used.years, used.last_year), (Some(8), 2026));
        assert_eq!(usage(sql, &roles, &[project], 2026), Usage::default());
    }
}
