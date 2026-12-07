//! A project on Profile → Experience: built in a role (inside its years) or on the side, with a
//! short summary and the skills it used.

use crate::domain::experience::check_links;
use crate::domain::span::Span;
use crate::domain::validation::NAME_MAX;
use crate::domain::{FieldErrors, SkillId, UserProjectId, UserRoleId};

/// The most skills one project links.
pub const PROJECT_LINKS_MAX: usize = 12;
/// The longest summary.
pub const SUMMARY_MAX: usize = 300;

/// A stored project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserProject {
    /// The project.
    pub id: UserProjectId,
    /// The role it was built in; `None` for a side project.
    pub role: Option<UserRoleId>,
    /// 1 to 80 characters.
    pub name: String,
    /// At most 300 characters; may be "".
    pub summary: String,
    /// Its years (inside the role's).
    pub span: Span,
    /// The skills it used, parents included.
    pub skills: Vec<SkillId>,
}

/// One project's checks; `at` prefixes the field keys for a project sent inside its role
/// ("projects.0.name"), and `role` is the span it must stay inside.
pub fn check_project(
    errors: &mut FieldErrors,
    at: &str,
    (name, summary): (&str, &str),
    span: Span,
    levels: &[u8],
    (role, this_year): (Option<&Span>, u16),
) {
    let field = |key: &str| format!("{at}{key}");
    errors.text(&field("name"), name, NAME_MAX);
    span.check(errors, at, role, this_year);
    if summary.trim().chars().count() > SUMMARY_MAX {
        errors.add(
            &field("summary"),
            format!("Keep it under {SUMMARY_MAX} characters."),
        );
    }
    check_links(errors, &field("skills"), levels, PROJECT_LINKS_MAX);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_checks_use_the_prefix_and_the_role_years() {
        let role = Span {
            start: 2019,
            end: Some(2021),
        };
        let fine = Span {
            start: 2020,
            end: Some(2021),
        };
        let mut errors = FieldErrors::default();
        check_project(
            &mut errors,
            "",
            ("Shop", ""),
            fine,
            &[2],
            (Some(&role), 2026),
        );
        assert!(errors.finish().is_ok());
        let mut errors = FieldErrors::default();
        let long = "x".repeat(301);
        let outside = Span {
            start: 2018,
            end: None,
        };
        let at = ("projects.1.", 2026);
        check_project(
            &mut errors,
            at.0,
            (" ", &long),
            outside,
            &[1; 13],
            (Some(&role), at.1),
        );
        assert_eq!(
            errors.get("projects.1.name"),
            Some("This field is required.")
        );
        assert_eq!(
            errors.get("projects.1.summary"),
            Some("Keep it under 300 characters.")
        );
        assert_eq!(
            errors.get("projects.1.skills"),
            Some("Link at most 12 skills.")
        );
        assert!(errors.get("projects.1.startYear").is_some());
    }
}
