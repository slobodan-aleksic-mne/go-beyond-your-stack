//! A role on Profile → Experience: a general job title (never a stack), an optional company,
//! its years and the skills it used. Its projects are `UserProject`s that name it.

use crate::domain::experience::check_links;
use crate::domain::span::Span;
use crate::domain::validation::NAME_MAX;
use crate::domain::{FieldErrors, SkillId, UserRoleId};

/// The most skills one role links.
pub const ROLE_LINKS_MAX: usize = 20;
/// The most projects one role holds.
pub const ROLE_PROJECTS_MAX: usize = 10;

/// A stored role.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserRole {
    /// The role.
    pub id: UserRoleId,
    /// A title from the job title list ("Backend Engineer").
    pub title: String,
    /// Optional: "" when not given.
    pub company: String,
    /// Its years.
    pub span: Span,
    /// The skills it used, parents included.
    pub skills: Vec<SkillId>,
}

impl UserRole {
    /// How a project built in it names it: "At Shopwave", or "As Backend Engineer" without a
    /// company.
    #[must_use]
    pub fn context(&self) -> String {
        if self.company.is_empty() {
            format!("As {}", self.title)
        } else {
            format!("At {}", self.company)
        }
    }
}

/// The listed title for `value`, case and spaces ignored (" backend  engineer" →
/// "Backend Engineer"); `None` when it is not listed.
#[must_use]
pub fn job_title_of(titles: &[String], value: &str) -> Option<String> {
    let wanted = value
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase();
    titles
        .iter()
        .find(|title| title.to_lowercase() == wanted)
        .cloned()
}

/// The checks a role's create and update share: a listed title, a company of at most 80
/// characters, real years in order, and at most 20 links at levels 1–5.
pub fn check_role(
    errors: &mut FieldErrors,
    title: Option<&str>,
    company: &str,
    span: Span,
    levels: &[u8],
    this_year: u16,
) {
    if title.is_none() {
        errors.add("title", "Pick a job title from the list.");
    }
    if company.trim().chars().count() > NAME_MAX {
        errors.add("company", format!("Keep it under {NAME_MAX} characters."));
    }
    span.check(errors, "", None, this_year);
    check_links(errors, "skills", levels, ROLE_LINKS_MAX);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titles_match_ignoring_case_and_spaces() {
        let titles = vec!["Backend Engineer".to_owned(), "QA Engineer".to_owned()];
        assert_eq!(
            job_title_of(&titles, "  backend   ENGINEER "),
            Some("Backend Engineer".to_owned())
        );
        assert_eq!(job_title_of(&titles, "Backend Engineer, Go"), None);
    }

    #[test]
    fn a_project_names_its_role_by_company_or_title() {
        let mut role = UserRole {
            id: UserRoleId::new(),
            title: "Backend Engineer".into(),
            company: "Shopwave".into(),
            span: Span {
                start: 2021,
                end: None,
            },
            skills: Vec::new(),
        };
        assert_eq!(role.context(), "At Shopwave");
        role.company.clear();
        assert_eq!(role.context(), "As Backend Engineer");
    }

    #[test]
    fn role_checks_report_each_field() {
        let span = Span {
            start: 2021,
            end: None,
        };
        let mut errors = FieldErrors::default();
        check_role(&mut errors, Some("Backend Engineer"), "", span, &[3], 2026);
        assert!(errors.finish().is_ok());
        let mut errors = FieldErrors::default();
        let late = Span {
            start: 2030,
            end: None,
        };
        check_role(&mut errors, None, &"x".repeat(81), late, &[3; 21], 2026);
        assert_eq!(errors.get("title"), Some("Pick a job title from the list."));
        assert_eq!(errors.get("company"), Some("Keep it under 80 characters."));
        assert_eq!(errors.get("skills"), Some("Link at most 20 skills."));
        assert!(errors.get("startYear").is_some());
    }
}
