//! "What carries over" on the goal card: the head start and up to three "from → to" pairs.

use crate::domain::stack_plan::StackPlan;

/// What the user's skills cover: the head start and up to three "from → to" pairs, or a sentence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CarryOver {
    /// "38% head start"; `None` when nothing carries over.
    pub head_start: Option<String>,
    /// (from, to) pairs, at most three.
    pub items: Vec<(String, String)>,
    /// The sentence shown instead of pairs.
    pub text: Option<String>,
}

/// "What carries over": the head start and three pairs, or a sentence when nothing does.
#[must_use]
pub fn carry_over(plan: &StackPlan) -> CarryOver {
    let items: Vec<_> = plan
        .skills
        .iter()
        .filter_map(|s| s.carry.as_ref().map(|c| (c.from.clone(), c.to.clone())))
        .take(3)
        .collect();
    if items.is_empty() {
        let text = "Nothing carries over yet: add the skills you have on this page to see your head start.";
        return CarryOver {
            head_start: None,
            items,
            text: Some(text.to_owned()),
        };
    }
    CarryOver {
        head_start: Some(format!("{}% head start", plan.head_start)),
        items,
        text: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::stack_plan::tests::{plan, skill};
    use crate::domain::stack_plan::{Carry, PlanSkill};

    #[test]
    fn carry_over_shows_the_head_start_and_three_pairs() {
        let carried = |id: &str| PlanSkill {
            carry: Some(Carry {
                from: format!("{id} home"),
                to: id.into(),
                text: String::new(),
            }),
            ..skill(id, &[])
        };
        let plan = plan(vec![carried("a"), carried("b"), carried("c"), carried("d")]);
        let carry = carry_over(&plan);
        assert_eq!(
            (carry.head_start.as_deref(), carry.items.len(), carry.text),
            (Some("40% head start"), 3, None)
        );
        assert_eq!(carry.items[0], ("a home".to_owned(), "a".to_owned()));
    }
}
