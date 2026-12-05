---
name: log-decision
description: Add a decision entry to .worklog/README.md and tag the commit with a Decision trailer. Use before every commit to check whether the staged work carries out a decision, whenever a real choice between alternatives is made (architecture, data, interface, testing, tooling, security, agent setup, product trade-off), or when the user says "log this decision".
---

# Log a decision

The hackathon judges read `.worklog/README.md` next to the git history. Every decision must
be traceable to commits. Follow these steps exactly.

## 0. Before every commit: is there a decision?

Git is the source of facts: read the staged diff (`git diff --cached`) and `git log`, not
memory. Then ask:
- Does it carry out an **existing** decision? Add its `Decision: D<n>` trailer.
- Does it carry out a **new** decision? Write the entry (steps 1–2) and stage
  `.worklog/README.md` with the code.
- Neither? Commit without a trailer.

Log only meaningful decisions: architecture, data, interface, testing, tooling, security,
agent setup and product trade-offs. **Do not log** routine implementation, small edits, or
anything where there was no real alternative or trade-off.

## 1. Find the next ID

Read `.worklog/README.md`, find the highest `### D<n>.` heading and use `D<n+1>`.
IDs are assigned in order and never reused or renumbered.

## 2. Write the entry

Append under `## Decisions`, before `## Anything else`, using this block:

```
### D<n>. <Short title in plain words>

- **When:** day <1–5>
- **Area:** <architecture | data | interface | testing | tooling | security | agent setup | product>
- **Context:** <the problem or question, one or two lines>
- **Options considered:** <at least two real alternatives>
- **Choice:** <what we went with>
- **Why:** <reasons, including the trade-off we accepted>
- **Agent's role:** <what the agent proposed or implemented, and where the user made, steered or corrected the decision>
- **Commits:** <filled in after committing>
- **Looking back:** TBD
```

Rules:
- **Verified facts only.** Never invent alternatives, reasons, commit hashes or agent behaviour.
  If the alternatives or the reason are not known from the conversation or the repository,
  ask the user before writing the entry.
- "Agent's role" is honest and specific: what the agent proposed or built, and where the user
  decided, corrected or overruled it.
- Never include names, file paths, emails, account IDs, API keys, environment values or secrets.
- A few lines per field, plain language, written for a human reviewer.
- Keep the whole file under 200 lines; tighten older entries rather than exceed it.
- Only add or update `D<n>` entries. Never rewrite or remove the worklog header or the
  organizers' instructions; touch other worklog content only when the user asks.

## 3. Commit it with the code

The entry goes in the **same commit as the first code that carries the decision out**, or in an
earlier commit. Never backfill entries at the end of the project.

End the commit message with one trailer line per decision:

```
Add PostgreSQL service and sqlx migrations

Decision: D2
```

The `commit-msg` hook in `.githooks/` rejects a trailer whose `D<n>` has no entry.
Never squash, rebase, amend or force-push, and never touch the initial setup commit.

## 4. Fill in the hash

Right after committing, the Commits field may stay short or empty: the hash only exists once
`git commit` succeeds. In a **later** commit, replace placeholders with the exact short hashes
(never amend). Follow-up commits that carry out the decision get the same trailer, and their
hashes are added to the list. A commit that only updates Commits fields gets **no** trailer;
if one was trailered anyway, list its hash too, so `git log --grep` and the entry always match.

## 5. Check

After each decision commit:

```
git log --grep="Decision: D<n>" --oneline
git log --oneline -- .worklog/README.md
```

After **every** commit, report to the user: the exact files staged, the decision ID used
(or "none, routine work"), and the short commit hash.

## 6. Before submission

- Every `Decision:` trailer points to a `D<n>` entry, and every entry lists its commits.
- Keep the worklog header and the instructions that organizers placed in the file.
- Delete only the example decision entry.
- Replace each `TBD` in **Looking back** with a factual reflection based on what happened.
- The log must show growth across many commits, not one submission commit.
