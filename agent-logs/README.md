# Agent logs

Readable logs of the Claude Code sessions that built this project, from 5 to 8 December 2026. They end on
the last day, during the last checks before the submission.

| Files | What they are |
|---|---|
| `session-01-*` | The main session, one file per day: design, frontend, API rules, Rust backend, AI, demo video, final checks |
| `session-02-*` | A short check of the git status |
| `session-03-*` | A side session: custom skills, project goals and page layout; on the last day, a project review and the demo page |
| `subagent-01-*`, `subagent-18-*` | `ui-reviewer`: the app reviewed in a real browser, early and at the end |
| `subagent-02-*` to `subagent-17-*` | `reviewer`: code reviews, most of them before a commit |
| `subagent-19-*` | `reviewer`: the guard of the user routes |
| `subagent-20-*` | `reviewer`: the Rust types refactor |
| `subagent-21-*` | `reviewer`: a refactor to less code, tried on a branch and not merged |

**What to look at first:** `session-01-2026-12-07.md` from 11:05 UTC, where the API and naming rules were
agreed step by step before any backend code, and the `reviewer` logs next to the commits that followed. The end of
`session-01-2026-12-08.md` (from 15:02 UTC) is the last search for bugs: new users, wrong input and random journeys.

**What is in them:** the instructions, the agent's replies, every tool call and the start of its result.

**What is left out:** home paths, names, emails, account ids and keys; screenshots; the model's hidden
reasoning; system prompts; and long outputs after their first lines.

Made with `scripts/scrub-session-logs.sh`.
