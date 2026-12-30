#!/usr/bin/env python3
"""Claude Code PreToolUse hook on reading tools and the shell (`.claude/settings.json`).
Exit 2 blocks the call.

It stops an agent from reading what AGENTS.md S2 forbids: the source and design documents
of the projects in the owner's local list, one name a line, `#` starting a comment, at
`$<NAME>_FORBIDDEN_SOURCES` or `~/.config/<NAME>/forbidden-sources`, `NAME` being the one in
`scripts/audit/project.py`. As a backstop for S1 it also stops reads of the copyleft
projects in `COPYLEFT`. The list stays outside the repository, which names no other project
of its owner's. It matches names, never a directory on this machine. A path segment that
starts with a forbidden name is blocked: `~/x/<name>/src`, `../<name>-design.md`,
`github.com/<org>/<name>/...`. A project site (`www.<name>.org`) is a host, not such a
segment, so its public documentation stays readable. A path inside this repository passes.

Read: the path fields of Read, Grep, Glob and NotebookEdit (and Glob's pattern), WebFetch's
URL, and Bash's command. In a command only a segment after a `/` counts, so that text
mentioning a name passes, and only the local list is matched, since the shell also runs
the tools `COPYLEFT` names. A name written another way, or a copyleft project not listed,
passes; the rules bind regardless. The message names the rule that applies: S2 for the
local list, S1 for the rest.

With `--check`, the audit's: fails unless the local list exists and names a project.
"""

import json
import os
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(ROOT / "scripts" / "audit"))
import project  # noqa: E402  (the one place the project's name is written)

# Copyleft (GPL, LGPL, AGPL, MPL, EPL) projects an agent might reach for in this project's
# domain, as the start of a path segment, matched case-insensitively. Empty
# until one is known in this field. A name here is a third party's, never
# one of the owner's projects, which go in the local list.
COPYLEFT = []
TOKEN = re.compile(r"[^\s'\"`;|&()<>=,]+")
PATH_FIELDS = ("file_path", "path", "notebook_path")


def list_variable() -> str:
    return re.sub(r"[^A-Z0-9]", "_", project.NAME.upper()) + "_FORBIDDEN_SOURCES"


def local_list() -> Path:
    named = os.environ.get(list_variable())
    return Path(named) if named else Path.home() / ".config" / project.NAME / "forbidden-sources"


def local_names() -> list:
    try:
        lines = local_list().read_text().splitlines()
    except OSError:
        return []
    names = (line.split("#", 1)[0].strip() for line in lines)
    return [n for n in names if n]


def pattern(names: list):
    if not names:
        return None
    return re.compile("^(" + "|".join(re.escape(n) for n in names) + ")", re.IGNORECASE)


def inside_project(token: str, cwd: str) -> bool:
    if "://" in token:
        return False
    path = Path(os.path.expanduser(token))
    if not path.is_absolute():
        path = Path(cwd) / path
    return Path(os.path.normpath(path)).is_relative_to(ROOT)


def forbidden(token: str, cwd: str, names: list, whole_path: bool) -> str:
    """The forbidden segment `token` names, or an empty string."""
    segments = token.split("/")
    candidates = segments if whole_path else segments[1:]
    hits = [s for s in candidates if any(n.match(s) for n in names)]
    if not hits or inside_project(token, cwd):
        return ""
    return hits[0]


def check() -> int:
    names = local_names()
    if names:
        print(f"  PASS ({len(names)} names in the local list)")
        return 0
    print(f"  FAIL: no names in the local list of forbidden sources at {local_list()}; "
          f"set ${list_variable()} or write the default (AGENTS.md S2)")
    return 1


def main() -> int:
    if sys.argv[1:] == ["--check"]:
        return check()
    call = json.load(sys.stdin)
    tool = call.get("tool_name", "")
    tool_input = call.get("tool_input", {})
    cwd = call.get("cwd") or os.getcwd()
    local = pattern(local_names())
    copyleft = pattern(COPYLEFT)
    own = [local] if local else []
    every = own + ([copyleft] if copyleft else [])
    checks = []
    if tool == "Bash":
        checks += [(t, own, False) for t in TOKEN.findall(tool_input.get("command", ""))]
    elif tool == "WebFetch":
        checks.append((tool_input.get("url", ""), every, False))
    else:
        values = [tool_input.get(f, "") for f in PATH_FIELDS]
        if tool == "Glob":
            values.append(tool_input.get("pattern", ""))
        checks += [(v, every, True) for v in values if isinstance(v, str) and v]
    for token, names, whole_path in checks:
        hit = forbidden(token, cwd, names, whole_path)
        if hit:
            rule = "S2" if local and local.match(hit) else "S1"
            print(f"Blocked by scripts/hooks/provenance_guard.py: {hit} is a source "
                  f"{project.NAME} may not read (AGENTS.md {rule}). Ask the human.",
                  file=sys.stderr)
            return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
