//! Ana, the demo user (AGENTS.md "Demo data"): the one source for "Skip to demo profile",
//! fixtures and tests.

use uuid::Uuid;

use crate::domain::UserId;

/// Ana's fixed id, so "Skip to demo profile" always opens the same profile.
pub const ANA: UserId = UserId(Uuid::from_u128(0x0193_0000_0000_7000_8000_0000_0000_0a0a));
/// Ana's name.
pub const ANA_NAME: &str = "Ana";
/// Ana's home stack chain.
pub const ANA_HOME_STACK: &str = "Python / Django";
/// Ana's skills by graph name: (name, level, years).
pub const ANA_SKILLS: [(&str, u8, u8); 5] = [
    ("Python", 4, 6),
    ("Django", 4, 5),
    ("PostgreSQL", 3, 5),
    ("Docker", 3, 3),
    ("Git", 4, 6),
];
/// One of Ana's jobs: title, company, first and last year (`None`: still there), skills used.
pub type DemoRole = (
    &'static str,
    &'static str,
    u16,
    Option<u16>,
    &'static [&'static str],
);

/// Ana's jobs, oldest first. Their years give each skill the years in `ANA_SKILLS`. `PostgreSQL` is not
/// linked: its parent SQL would join her five skills.
pub const ANA_ROLES: [DemoRole; 2] = [
    (
        "Software Engineer",
        "DataNest",
        2020,
        Some(2021),
        &["Python", "Git"],
    ),
    (
        "Backend Engineer",
        "Shopwave",
        2021,
        None,
        &["Python", "Django", "Git"],
    ),
];
/// The project Ana built at her current job: name, summary, years and skills.
pub const ANA_PROJECT: (&str, &str, u16, u16, &[&str]) = (
    "Order management API",
    "REST API for 40k orders a day, with background jobs and reporting.",
    2021,
    2024,
    &["Python", "Django"],
);
/// Ana's goal stack: Elixir / Phoenix.
pub const ANA_GOAL: &str = "elixir";
/// The plan skill (`ExUnit`) she leaves out of version 1 and adds for version 2.
pub const ANA_ADDED: &str = "exunit";
/// The levels she set for her finished steps: Elixir syntax, then Mix & Hex.
pub const ANA_DONE: [u8; 2] = [2, 3];
/// The exercise items ticked on her current step, Ecto.
pub const ANA_TICKED: u8 = 1;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ana_is_a_v7_user_with_her_five_skills() {
        assert_eq!(ANA.0.get_version_num(), 7);
        assert_eq!(ANA_SKILLS.len(), 5);
        assert!(
            ANA_SKILLS
                .iter()
                .all(|(_, level, _)| (1..=5).contains(level))
        );
    }
}
