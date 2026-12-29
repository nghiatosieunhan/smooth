"""Ask Claude Code in WSL for the plan usage and write it where Smooth looks for Claude limits.

`claude -p /usage` is answered locally by Claude Code: no prompt is sent to a model. The
file has the shape of what Claude Code gives a status line, which Smooth already reads.
If anything fails the file is left as it was and the reason goes to claude-error.txt.
"""
import json
import os
import re
import subprocess
from datetime import datetime, timedelta, timezone
from pathlib import Path

HERE = Path(__file__).resolve().parent
TARGET = Path(os.environ["LOCALAPPDATA"]) / "Smooth" / "claude.json"
# No hooks, MCP servers or saved session: only the question.
COMMAND = ("cd /tmp && TZ=UTC claude -p /usage --output-format json --no-session-persistence "
           "--strict-mcp-config --settings '{\"disableAllHooks\":true}'")
LINES = {"five_hour": "Current session", "seven_day": "Current week (all models)"}


def moment(text, now):
    """'4am', 'Dec 28, 4:59pm' or 'Jan 3, 2027, 2am' (UTC) as Unix seconds."""
    m = re.fullmatch(r"(?:([A-Z][a-z]{2}) (\d{1,2})(?:, (\d{4}))?(?:,| at) )?(\d{1,2})(?::(\d\d))?([ap]m)", text)
    if not m:
        raise ValueError(f"unknown reset time: {text!r}")
    month, day, year, hour, minute, half = m.groups()
    at = now.replace(hour=int(hour) % 12 + (12 if half == "pm" else 0), minute=int(minute or 0),
                     second=0, microsecond=0)
    if month:
        number = datetime.strptime(month, "%b").month
        at = at.replace(year=int(year or now.year), month=number, day=int(day))
        if not year and at < now - timedelta(days=1):
            at = at.replace(year=now.year + 1)
    elif at < now:
        at += timedelta(days=1)
    return int(at.timestamp())


def limits(reply):
    found = {}
    for key, title in LINES.items():
        m = re.search(re.escape(title) + r": (\d+(?:\.\d+)?)% used(?: · resets (.+?) \(UTC\))?$",
                      reply, re.MULTILINE)
        if m:
            reset = moment(m[2], datetime.now(timezone.utc)) if m[2] else 0
            found[key] = {"used_percentage": float(m[1]), "resets_at": reset}
    if not found:
        raise ValueError("no usage in the answer of Claude Code")
    return {"rate_limits": found}


def main():
    try:
        run = subprocess.run(["wsl.exe", "-d", "Ubuntu", "--", "bash", "-lc", COMMAND],
                             stdin=subprocess.DEVNULL, capture_output=True, encoding="utf-8",
                             errors="replace", timeout=150, creationflags=subprocess.CREATE_NO_WINDOW)
        if run.returncode != 0:
            raise RuntimeError(f"claude exit {run.returncode}: {run.stderr[-500:]}")
        text = json.dumps(limits(json.loads(run.stdout)["result"]))
        new = TARGET.with_name("claude.json.new")
        new.write_text(text, encoding="utf-8")
        os.replace(new, TARGET)
        (HERE / "claude-error.txt").unlink(missing_ok=True)
        print(text)
    except Exception as e:
        (HERE / "claude-error.txt").write_text(f"{datetime.now():%Y-%m-%d %H:%M} {e}\n", encoding="utf-8")
        raise SystemExit(f"failed: {e}")


if __name__ == "__main__":
    main()
