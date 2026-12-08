# Submission text

For the challenge page in the Proxify Hackathons app, before **Wed 9 Dec, 09:00 CET**.

| Field | Text |
|---|---|
| Repository | https://github.com/slobodan-aleksic-mne/go-beyond-your-stack |
| Stack | Rust (Axum, sqlx, PostgreSQL), with a display-only React client |
| Demo video | https://github.com/slobodan-aleksic-mne/go-beyond-your-stack/blob/main/docs/Go-Beyond-Your-Stack-Demo.mp4 |
| Decision log | `.worklog/README.md` |
| Agent files | `AGENTS.md`, the `CLAUDE.md` files, `.claude/`, `.githooks/`, `.mcp.json`; session logs in `agent-logs/` |

## Short description

Go Beyond Your Stack builds learning paths for developers who move to a new stack. It stores your
skills, experience and goal (a role, a project or a new stack), finds the missing skills from the skill
graph, puts them in learning order, tracks your progress and plans again when your goal or gap changes.
An LLM explains each new skill through what you already know. When it is slow, down or switched off,
the app keeps working with labelled fallbacks.

## The five capabilities

- **Skill profile:** skills with levels 1–5 and years, jobs, projects, and one goal.
- **Gap analysis:** the missing skills as a list and a tree; add or remove any of them.
- **Learning path:** ordered steps with the reason for their place, resources and a finish date.
- **Progress check:** finish a step, see what comes next, and preview what a change keeps, adds and
  drops. Finished work is never lost, and two changes at once end in a 409 instead of lost work.
- **Agent feature:** a lesson, three "explain more" answers and a level quiz for the current step; skill
  suggestions for a project; stack suggestions; drafts for custom skills. Every reply is checked before
  it is used, and the quiz is scored in Rust.

## When an LLM call fails

Each attempt has 10 seconds and is retried once. After that the user sees a labelled template, a word
match, or the level picker. The switch in the header shows the same fallbacks at any time.

## Extensions

Onboarding wizard, skill tree with carry-over, AI lesson and level quiz, XP / head start / badges, code
comparison, curated resources, study plan, custom skills, dark mode, mobile layout. Only what the video
shows counts.

## Known limits

No accounts or passwords (a profile belongs to its browser); English only; suggestions come from the 100 skills of the challenge's graph.
The rest is in the README.
