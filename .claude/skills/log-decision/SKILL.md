---
name: log-decision
description: Add a decision entry to .worklog/README.md and tag the commit with a Decision trailer. Use whenever a real choice between alternatives is made (stack, library, data model, architecture, agent setup, scope cut), or when the user says "log this decision".
---

# Log a decision

The hackathon judges read `.worklog/README.md` next to the git history. Every decision must
be traceable to commits. Follow these steps exactly.

## 1. Find the next ID

Read `.worklog/README.md`, find the highest `### D<n>.` heading and use `D<n+1>`.
IDs are never reused or renumbered.

## 2. Write the entry

Append under `## Decisions`, before `## Anything else`, using this block:

```
### D<n>. <Short title in plain words>

- **When:** day <1–5>
- **Area:** <architecture | data | testing | tooling | interface | agent setup | scope>
- **Context:** <the problem or question, one or two lines>
- **Options considered:** <at least two real alternatives>
- **Choice:** <what we went with>
- **Why:** <reasons, including the trade-off we accepted>
- **Agent's role:** <what the agent proposed or did, and where the user steered, corrected or overruled it>
- **Commits:** <filled in after committing>
- **Looking back:** <leave as "TBD" until the end>
```

Rules:
- A few lines per field. Plain language, written for a human reviewer.
- "Agent's role" must be honest and specific. Include disagreements and overrides.
- No names, emails, paths or other personal details.
- Keep the whole file under 200 lines; tighten older entries rather than exceed it.

## 3. Commit it with the code

The entry goes in the **same commit as the first code that carries the decision out**, or in an
earlier commit. Never batch entries at the end of the project.

End the commit message with one trailer line per decision:

```
Add PostgreSQL service and sqlx migrations

Decision: D2
```

## 4. Fill in the hash

After committing, put the short hash in the entry's **Commits** field. That edit goes into the
next commit (never amend). Later commits that also carry out the decision get the same trailer,
and their hashes are added to the list.

## 5. Check

```
git log --grep="Decision: D<n>" --oneline
```
