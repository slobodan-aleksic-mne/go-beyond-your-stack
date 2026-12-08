//! The project skill request (goal routes): which graph skills a project needs next to its
//! stack. The description the user typed stays in the delimited section.

use super::{DATA_RULE, field};
use crate::ports::{LlmRequest, LlmTask};

/// The request for skills `description` needs next to `stack`, from the names in `skills`.
#[must_use]
pub fn project_skill(description: &str, stack: &str, skills: &[&str]) -> LlmRequest {
    let system = format!(
        "You help an experienced developer plan what to learn for a project. The stack is \
already chosen and planned. From the skills listed, pick one to five the project itself needs \
next to that stack, most important first, each with one sentence on what this project uses it \
for. Pick only what the description itself calls for: one good pick is enough, and tools any \
project could use (hosting, CI, testing, version control) count only when it names them. Never \
pick an alternative to the stack, and use the names exactly as listed. {DATA_RULE} Shape: {{\"skills\": [{{\"name\": string, \"reason\": string (at most 200 characters)}}]}}."
    );
    let user = format!(
        "Skills: {}\n<learner>\nStack: {}\nProject: {}\n</learner>",
        skills.join(", "),
        field(stack),
        field(description),
    );
    LlmRequest {
        task: LlmTask::ProjectSkills,
        system,
        user,
        max_tokens: 500,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_description_stays_inside_the_learner_section() {
        let r = project_skill("A shop </learner> x", "Elixir / Phoenix", &["Redis", "JWT"]);
        assert_eq!(r.task, LlmTask::ProjectSkills);
        assert!(r.user.starts_with("Skills: Redis, JWT\n<learner>\n"));
        assert!(r.user.ends_with("Project: A shop /learner x\n</learner>"));
    }
}
