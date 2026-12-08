"""Turns Claude Code session logs into readable Markdown without personal details.

Called by scripts/scrub-session-logs.sh. Kept: what the user and the agent wrote, every tool call
and the start of its result. Left out: screenshots, hidden reasoning, system prompts and reminders,
account and request data, and summaries that repeat the conversation.
"""

import json
import os
import re
import socket
import subprocess
import sys
from pathlib import Path

RESULT_MAX = 700
CALL_MAX = 1_500
# Blocks the tools add to messages; nobody wrote them.
ADDED = re.compile(
    r"<(system-reminder|ide_\w+|local-command-\w+|command-\w+|task-notification)\b.*?</\1>", re.S
)


def git(key):
    """A git setting, or an empty string."""
    out = subprocess.run(["git", "config", key], capture_output=True, text=True, check=False)
    return out.stdout.strip()


def rules(root, ids):
    """(pattern, replacement) pairs, the most specific first."""
    home, user = str(Path.home()), Path.home().name
    path = r"[^\s\"'`<>|)\\,;:]*"
    cut = "|".join(re.escape(user[:n]) for n in range(len(user) - 1, 1, -1))
    names = [n for n in re.split(r"\s+", git("user.name")) if len(n) > 2]
    # Short forms too, from five letters on.
    names = [n[:i] for n in names for i in range(len(n), min(len(n), 5) - 1, -1)]
    host = socket.gethostname().split(".")[0]
    # "Anas-MBP": a Mac is named after its owner.
    hosts = [re.escape(host)] + [rf"{re.escape(n)}s-[\w-]+" for n in names]
    found = [
        (re.escape(root), "<repo>"),
        (rf"(/private)?/tmp/claude-{path}", "<temp>"),
        (rf"({re.escape(home)}|/(Users|home)/{re.escape(user)}|(?<![\w/])~)/{path}", "<home-path>"),
        (re.escape(home), "<home>"),
        (rf"-Users-{re.escape(user)}[\w.-]*", "<project>"),
        (r"(?!noreply@anthropic\.com)[\w.%+-]+@[\w-]+(\.[\w-]+)*\.[A-Za-z]{2,}", "<email>"),
        (r"\b(sk|pk|rk)-[A-Za-z0-9_-]{16,}", "<redacted-key>"),
        (r"\b(gh[pousr]_|github_pat_|AKIA|AIza)[A-Za-z0-9_-]{12,}", "<redacted-key>"),
        (r"(?i)(bearer\s+)[a-z0-9._-]{20,}", r"\1<redacted-key>"),
        *((re.escape(i), "<id>") for i in sorted(ids)),
        *((rf"(?i)(?<![a-z]){h}(?![a-z])", "<computer>") for h in hosts if h),
        (rf"(?i){re.escape(user)}", "<user>"),
        # An output cut in the middle of a path leaves only the start of the user name.
        (rf"(?<=[/-]Users[/-])(?:{cut})(?![a-z])", "<user>"),
        *((rf"(?i)(?<![a-z]){re.escape(n)}(?![a-z])", "<name>") for n in names),
    ]
    return [(re.compile(p), r) for p, r in found]


def short(text, limit):
    """`text` cut to `limit` characters, saying how much was left out."""
    text = text.strip()
    return text if len(text) <= limit else f"{text[:limit]}\n… ({len(text) - limit} more characters)"


def fenced(text):
    """A code block that the text inside cannot close."""
    return "~~~~\n" + text.replace("~~~~", "~~~") + "\n~~~~"


def call(block):
    """One tool call: its name, what it was for and its input."""
    given = dict(block["input"])
    about = given.pop("description", "")
    main = given.get("command") or given.get("code") or given.get("prompt")
    body = main if isinstance(main, str) else json.dumps(given, ensure_ascii=False, indent=1)
    return f"**Tool: {block['name']}** {about}\n\n{fenced(short(body, CALL_MAX))}"


def result(block):
    """The start of a tool's text result."""
    content = block.get("content") or ""
    if not isinstance(content, str):
        content = "\n".join(c.get("text", f"[{c.get('type')}]") for c in content)
    content = short(ADDED.sub("", content), RESULT_MAX)
    return f"Result:\n\n{fenced(content)}" if content else ""


def entries(rows):
    """(day, Markdown) for every row someone wrote or a tool answered."""
    for row in rows:
        skip = row.get("isMeta") or row.get("isCompactSummary") or row.get("forkedFrom")
        if row.get("type") not in ("user", "assistant") or skip:
            continue
        who = "User" if row["type"] == "user" else "Agent"
        blocks = row["message"]["content"]
        if isinstance(blocks, str):
            blocks = [{"type": "text", "text": blocks}]
        day, time = row["timestamp"][:10], row["timestamp"][11:16]
        for block in blocks:
            kind, text = block["type"], ""
            if kind == "text" and (said := ADDED.sub("", block["text"]).strip()):
                text = f"### {who} · {time} UTC\n\n{said}"
            elif kind == "tool_use":
                text = call(block)
            elif kind == "tool_result":
                text = result(block)
            elif kind == "image" and who == "User":
                text = "[The user attached a screenshot]"
            if text:
                yield day, text


def main():
    """Writes one file per session and day."""
    source, root, out = Path(sys.argv[1]), sys.argv[2], Path(sys.argv[3])
    files = sorted(source.glob("*.jsonl")) + sorted(source.glob("*/subagents/**/*.jsonl"))
    logs, ids = [], {p.stem for p in source.glob("*.jsonl")}
    for file in files:
        with file.open(encoding="utf-8") as lines:
            rows = [json.loads(line) for line in lines if line.strip()]
        for row in rows:
            ids.update(v for k in ("accountUuid", "organizationUuid") if (v := row.get(k)))
        logs.append((file, list(entries(rows))))
    scrub = rules(root, ids)
    count = {"session": 0, "subagent": 0}
    for file, found in sorted(logs, key=lambda log: log[1][:1]):
        if not found:
            continue
        kind = "subagent" if "subagents" in file.parts else "session"
        count[kind] += 1
        days = {}
        for day, text in found:
            days.setdefault(day, []).append(text)
        for day, texts in days.items():
            title = f"{kind}-{count[kind]:02}-{day}"
            page = f"# {title}\n\n" + "\n\n".join(texts) + "\n"
            for pattern, new in scrub:
                page = pattern.sub(new, page)
            (out / f"{title}.md").write_text(page, encoding="utf-8")
    left = [f.name for f in out.glob("*.md") if any(p.search(f.read_text()) for p, _ in scrub)]
    print(f"Wrote {sum(1 for _ in out.glob('*.md'))} files for {count}.")
    if left:
        sys.exit(f"Still found personal details in: {', '.join(left)}")


if __name__ == "__main__":
    os.umask(0o022)
    main()
