//! The gap view as the client reads it, from the domain's view.

use super::{
    EmptyGap, GapAddable, GapCard, GapGroup, GapMissing, GapOrder, GapQuest, GapStart, StackGap,
    UserGapItemList,
};
use crate::domain::user_gap_item::{self as gap, tier_label};

impl From<Option<gap::GapView>> for UserGapItemList {
    fn from(view: Option<gap::GapView>) -> Self {
        let Some(v) = view else {
            return Self::Empty(EmptyGap {
                title: "Choose a goal first".into(),
                text:
                    "Pick a stack, a role or a project; the gap shows what you still need to learn."
                        .into(),
            });
        };
        let q = v.quest;
        let percent = (q.xp_earned * 100 + q.xp_total / 2)
            .checked_div(q.xp_total)
            .unwrap_or(0);
        Self::Stack(Box::new(StackGap {
            editable: v.editable,
            quest: GapQuest {
                title: q.title,
                goal_label: q.goal_label,
                tier_label: tier_label(q.tier).to_owned(),
                tier: q.tier.into(),
                hours: q.hours,
                xp_total: q.xp_total,
                xp_earned: q.xp_earned,
                xp_percent: u8::try_from(percent).unwrap_or(100),
                head_start: q.head_start,
                estimate: q.estimate,
            },
            version: v.version,
            action: if v.built { "continue" } else { "generate" }.to_owned(),
            lock_note: v.lock_note,
            missing: GapMissing::of(&v.missing.0, v.missing.1),
            tree: v.tree.into(),
            order: v.order.map(|(text, note)| GapOrder {
                text,
                source: "graph".into(),
                note,
            }),
            groups: v
                .groups
                .into_iter()
                .map(|g| GapGroup {
                    id: g.id,
                    title: g.title,
                    meta: g.meta,
                    cards: g.cards.into_iter().map(GapCard::from).collect(),
                })
                .collect(),
            start_here: v.start_here.map(|(id, name, text)| GapStart {
                skill_id: id.0,
                name,
                text,
            }),
            review: v.review.map(Into::into),
            addable: v
                .addable
                .into_iter()
                .map(|(id, name)| GapAddable {
                    skill_id: id.0,
                    name,
                })
                .collect(),
        }))
    }
}
