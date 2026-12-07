//! The home stack's rule: none (a newcomer), or a chain from the list whose skills each have
//! valid years and a level among the draft's skills.

use crate::domain::UserSkillInput;
use crate::domain::stack_catalog::StackCatalog;
use crate::domain::validation::FieldErrors;

/// Checks the trimmed home stack `home` into `errors`, reading the skills' own errors in
/// `skill_errors`; returns the chain's label when it is in the list.
pub(super) fn check(
    catalog: &StackCatalog,
    home: &str,
    skills: &[UserSkillInput],
    skill_errors: &FieldErrors,
    errors: &mut FieldErrors,
) -> Option<String> {
    if home.is_empty() {
        return None;
    }
    let Some(chain) = catalog.home_chain(home) else {
        errors.add("homeStack", "Pick your home stack from the list.");
        return None;
    };
    let missing: Vec<&str> = (chain.ids.iter().zip(&chain.names))
        .filter(|(id, _)| {
            let key = |field: &str| format!("{field}:{}", id.0);
            !skills.iter().any(|s| s.skill_id == **id)
                || skill_errors.get(&key("years")).is_some()
                || skill_errors.get(&key("level")).is_some()
        })
        .map(|(_, name)| name.as_str())
        .collect();
    if !missing.is_empty() {
        let names = missing.join(" and ");
        errors.add(
            "homeStack",
            format!("Enter your years and level for {names}."),
        );
    }
    Some(chain.label.clone())
}
