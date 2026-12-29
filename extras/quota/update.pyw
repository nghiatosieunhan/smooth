"""Ask every Antigravity account for its quota and write it in the format Smooth reads.

The accounts are: agy on Windows, agy in WSL Ubuntu, and one more for every folder in
~/agy-accounts in WSL (add-account.cmd makes one). Each is named after the email it is
signed in with. Run by the scheduled task "SmoothAntigravityQuota". If an account fails,
its last numbers stay in limits.json with their old time (Smooth then shows how old they
are) and the reason goes to last-error.txt.
"""
import json
import os
import re
import subprocess
import time
from concurrent.futures import ThreadPoolExecutor
from datetime import datetime
from pathlib import Path

HERE = Path(__file__).resolve().parent
AGY = (Path(os.environ["LOCALAPPDATA"]) / "Microsoft" / "WinGet" / "Packages"
       / "Google.AntigravityCLI_Microsoft.Winget.Source_8wekyb3d8bbwe" / "agy.exe")
LOGS = Path(os.environ["USERPROFILE"]) / ".gemini" / "antigravity-cli" / "log"
MINUTES = {"5h": 300, "weekly": 10080}
# Only these groups are shown; "Claude and GPT models" was left out on request.
GROUPS = {"Gemini Models": "Gemini"}
EMAIL = r"[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+(\.[A-Za-z0-9-]+)+"
WSL = ["wsl.exe", "-d", "Ubuntu", "--exec", "bash", "-lc"]


def run(command):
    return subprocess.run(command, stdin=subprocess.DEVNULL, capture_output=True,
                          encoding="utf-8", errors="replace", timeout=90,
                          creationflags=subprocess.CREATE_NO_WINDOW)


def on_windows():
    """What agy says, and the email its newest log names."""
    said = run([str(AGY), "usage", "--json"])
    email = ""
    for log in sorted(LOGS.glob("*.log"), key=lambda f: f.stat().st_mtime, reverse=True)[:5]:
        found = [m[0] for m in re.finditer(EMAIL, log.read_text(encoding="utf-8", errors="replace"))]
        if found:
            email = found[-1]
            break
    return said.stdout, said.stderr, email


def in_wsl(home):
    """The same for the account signed in to the folder `home`, a bash word."""
    said = run(WSL + [
        f'cd /tmp && H={home} && HOME="$H" "$HOME/.local/bin/agy" usage --json; echo; echo @@; '
        f'ls -t "$H"/.gemini/antigravity-cli/log/*.log 2>/dev/null | head -5 '
        f"| xargs -r grep -ohE '{EMAIL}' | head -1"])
    reply, _, email = said.stdout.rpartition("\n@@\n")
    return reply, said.stderr, email.strip()


def sources():
    found = {"wsl": lambda: in_wsl('"$HOME"'), "windows": on_windows}
    folders = run(WSL + ["ls -1 ~/agy-accounts 2>/dev/null"]).stdout.split()
    for folder in folders:
        if re.fullmatch(r"[A-Za-z0-9._-]+", folder):
            found[f"wsl:{folder}"] = lambda f=folder: in_wsl(f'"$HOME"/agy-accounts/{f}')
    return found


def accounts(key, ask):
    reply, errors, email = ask()
    try:
        groups = json.loads(reply)["command"]["data"]["groups"]
    except (ValueError, KeyError, TypeError):
        raise RuntimeError((errors or reply).strip()[-300:])
    found = []
    for group in groups:
        if group["name"] not in GROUPS:
            continue
        windows = []
        for bucket in group["buckets"]:
            left, length = bucket.get("remaining_fraction"), MINUTES.get(bucket.get("window"))
            if left is None or length is None:
                continue
            window = {"used": round((1 - left) * 100, 1), "minutes": length}
            if bucket.get("reset_time"):
                window["resets_at"] = bucket["reset_time"]
            windows.append(window)
        if windows:
            found.append({"email": email or key, "group": GROUPS[group["name"]], "source": key,
                          "seen": int(time.time()), "windows": windows})
    if not found:
        raise ValueError("agy returned no quota")
    return found


def name(results):
    """The part of the email before @, the whole of it where two share that part.

    Smooth knows an account by this name. The same email signed in twice is shown once.
    """
    emails = {a["email"] for a in results}
    short = [e.split("@")[0] for e in emails]
    named = {}
    for account in results:
        start = account["email"].split("@")[0]
        who = account["email"] if short.count(start) > 1 else start
        account["name"] = f"{who} {account['group']}"
        named.setdefault(account["name"], account)
    return list(named.values())


def main():
    try:
        before = json.loads((HERE / "limits.json").read_text(encoding="utf-8"))["accounts"]
    except (OSError, ValueError, KeyError):
        before = []
    asked = sources()
    with ThreadPoolExecutor(max_workers=4) as pool:
        jobs = {key: pool.submit(accounts, key, ask) for key, ask in asked.items()}
    result, errors = [], []
    for key, job in jobs.items():
        try:
            result += job.result()
        except Exception as e:
            old = [a for a in before if a.get("source") == key]
            result += old
            # A folder nobody ever signed in to is not an error.
            if old or not (key.startswith("wsl:") and "sign in" in str(e)):
                errors.append(f"{key}: {e}")
    if result:
        new = HERE / "limits.json.new"
        new.write_text(json.dumps({"accounts": name(result)}, indent=1), encoding="utf-8")
        os.replace(new, HERE / "limits.json")
    if errors:
        text = "".join(f"{datetime.now():%Y-%m-%d %H:%M} {e}\n" for e in errors)
        (HERE / "last-error.txt").write_text(text, encoding="utf-8")
        raise SystemExit(1)
    (HERE / "last-error.txt").unlink(missing_ok=True)


if __name__ == "__main__":
    main()
