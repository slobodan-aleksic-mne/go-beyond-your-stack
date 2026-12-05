---
name: never-say-it-twice
description: Turn a user correction into a permanent rule so it never has to be said again. Use whenever the user corrects you, repeats an earlier instruction, says "again", "I already said", "we decided", "don't", "stop", or undoes something you did — and when a hook reminds you that a correction was detected.
---

# Never say it twice

A correction the user has to repeat is a process failure. Each one becomes a rule, in the same
turn, in the place an agent will read next time.

## 1. Fix the immediate problem

Do what the user asked first. Don't argue the correction; if it conflicts with an existing rule,
say so in one line and follow the user.

## 2. Write the lesson as a rule

One sentence, specific and testable. Say what to do, not only what to avoid, and why in a few
words.

- Bad: "Be careful with routes."
- Good: "Axum 0.8 routes use `{param}`, never `:param` (the old syntax compiles but never matches)."

## 3. Put it where it will be read

Pick the **most specific** owner:

| The lesson is about… | Write it in |
| --- | --- |
| Rust code shape or a crate API | `.claude/skills/rust-axum-patterns/SKILL.md` (fix the example too) |
| React code shape | `.claude/skills/react-client-patterns/SKILL.md` |
| A backend rule (layers, errors, SQL) | `backend/CLAUDE.md` |
| A frontend rule (display only, features) | `frontend/CLAUDE.md` |
| The domain (skills, gap, path, progress) | `AGENTS.md`, "Domain rules" |
| How to work with the user, git, process | `AGENTS.md`, "Learned rules" |

If the rule already exists but was missed, don't duplicate it: make it clearer or move it higher,
and add a short example.

## 4. Make a tool catch it, when possible

Prefer automation over memory:

- A pattern in code → extend `.claude/hooks/frontend-guard.sh`, `protect-files.sh` or
  `backend/tests/architecture.rs`.
- A review judgement → add a line to `.claude/agents/reviewer.md` or `ui-reviewer.md`.
- A Rust idiom → a lint in `backend/Cargo.toml` `[lints.clippy]`.

Test the hook or check once before committing.

## 5. Commit it on its own

```
Learn: <the rule in a few words>

<one or two lines: what happened and what changed>
```

Example:

```
Learn: keep presentational sorting out of frontend-guard

The hook blocked alphabetical sorting of a dropdown. Narrowed it to domain data and said so
in frontend/CLAUDE.md.
```

If the lesson changes the approach (not just a detail), also add a decision-log entry with the
`log-decision` skill.

## 6. Confirm in one line

Tell the user where the rule now lives, e.g. "Added to backend/CLAUDE.md and the reviewer
checklist." No more than that.

## Before every task

Read `AGENTS.md` → **Learned rules**. Those mistakes must not happen again.
