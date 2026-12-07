//! Why a step sits where it does when no carry-over explains it: the steps it builds on, by name.

use super::PlanSkill;

/// "Builds on Cargo, so it comes after it." or, with nothing before it, "… comes first".
#[must_use]
pub fn order_why(skill: &PlanSkill, skills: &[PlanSkill]) -> String {
    let names: Vec<&str> = skill
        .needs
        .iter()
        .filter_map(|id| skills.iter().find(|s| &s.id == id))
        .map(|s| s.short.as_str())
        .collect();
    match names.as_slice() {
        [] => format!("{} comes first: the other steps build on it.", skill.short),
        [one] => format!("Builds on {one}, so it comes after it."),
        [rest @ .., last] => format!(
            "Builds on {} and {last}, so it comes after them.",
            rest.join(", ")
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::stack_plan::tests::skill;

    #[test]
    fn the_reason_names_what_the_step_builds_on() {
        let mut a = skill("a", &[]);
        a.short = "Rust".into();
        let mut b = skill("b", &["a"]);
        b.short = "Cargo".into();
        let c = skill("c", &["a", "b", "gone"]);
        let d = skill("d", &["a", "b", "c"]);
        let all = [a.clone(), b.clone(), c.clone(), d.clone()];
        assert_eq!(
            order_why(&a, &all),
            "Rust comes first: the other steps build on it."
        );
        assert_eq!(order_why(&b, &all), "Builds on Rust, so it comes after it.");
        assert_eq!(
            order_why(&c, &all),
            "Builds on Rust and Cargo, so it comes after them."
        );
        assert_eq!(
            order_why(&d, &all),
            "Builds on Rust, Cargo and c, so it comes after them."
        );
    }
}
