"""Put the built smooth.exe in place of the installed one and switch updates off.

The official program is kept next to this script as official-smooth-0.6.0.exe.
`python swap.py official` puts it back.
"""
import os
import shutil
import subprocess
import sys
import time
import tomllib
from pathlib import Path

HERE = Path(__file__).resolve().parent
local = Path(os.environ["LOCALAPPDATA"])
exe = local / "Programs" / "Smooth" / "smooth.exe"
config = local / "Smooth" / "config.toml"
kept = HERE / "official-smooth-0.6.0.exe"
back = sys.argv[1:] == ["official"]
new = kept if back else HERE / "build" / "smooth.exe"

if not kept.exists():
    shutil.copy2(exe, kept)
subprocess.run([str(exe), "--quit"], check=True, timeout=30)
try:
    # The process that watches Smooth holds the file a moment longer.
    for attempt in range(100):
        try:
            shutil.copy2(new, exe)
            break
        except PermissionError:
            if attempt == 99:
                raise
            time.sleep(0.2)
    # An update would put the official program over this one.
    text = config.read_text(encoding="utf-8")
    old, now = ("updates = false", "updates = true") if back else ("updates = true", "updates = false")
    text = text.replace(old, now, 1)
    tomllib.loads(text)
    config.write_text(text, encoding="utf-8")
    print("In place:", new.name)
finally:
    # Through Explorer, so that Smooth does not belong to this terminal.
    subprocess.run(["explorer.exe", str(exe)])
