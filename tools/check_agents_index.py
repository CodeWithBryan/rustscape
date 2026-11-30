#!/usr/bin/env python3
"""Check that AGENTS.md's index and the docs' Rules sections lost no rule.

AGENTS.md was a list of one bullet per ported subsystem. Those bullets moved,
word for word, into a "Rules for changes" section at the top of each area's
doc, and AGENTS.md became a short index. tools/agents_index_manifest.json
records every moved bullet: a short head, the doc(s) it went to and its key
tokens (test suite names, oracle and xtask names, case counts and other
numbers, file paths, backticked spans and snake_case identifiers).

    python tools/check_agents_index.py --check
        Every manifest token is still present in AGENTS.md or in the
        bullet's doc(s); every destination doc is linked from the index (or
        from docs/content-index.md, which the index links) and has a Rules
        section; every index row's doc, code paths, suite names and xtask commands exist.

    python tools/check_agents_index.py --old OLD_AGENTS.md
        The same token check for an older AGENTS.md, bullet by bullet:
        each bullet is matched to a manifest entry by its opening words, or
        else to the doc its "See docs/x.md" names. Bullets that match
        nothing are reported as unmapped (fold them into a doc first).

A token that disappears on purpose (a suite renamed, a count changed by a
reviewed fixture change) is removed from the manifest by hand in the same
change, so the removal is visible in review.
"""

from __future__ import annotations

import argparse
import glob
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
AGENTS = ROOT / "AGENTS.md"
MANIFEST = ROOT / "tools" / "agents_index_manifest.json"
CONTENT_INDEX = ROOT / "docs" / "content-index.md"
RULES_HEADING = "## Rules for changes"


def normalize(text: str) -> str:
    return re.sub(r"\s+", " ", text).strip()


def parse_bullets(text: str) -> list[str]:
    """Top-level bullets ("- " at column 0) with their indented continuation."""
    bullets: list[list[str]] = []
    current: list[str] | None = None
    for line in text.split("\n"):
        if line.startswith("- "):
            current = [line]
            bullets.append(current)
        elif current is not None and (line.startswith(" ") or line == ""):
            current.append(line)
        else:
            current = None
    return ["\n".join(b).rstrip() for b in bullets]


def head(bullet: str) -> str:
    return normalize(bullet)[:72]


TOKEN_PATTERNS = [
    re.compile(r"suite::\w+::"),
    re.compile(r"\b[a-z0-9]+(?:-[a-z0-9]+)*-oracle\b"),
    re.compile(r"cargo xtask [\w-]+"),
    re.compile(r"(?<!\d)\d{1,3}(?:,\d{3})+(?!\d)"),
    re.compile(r"(?<![\d,])\d{2,}(?![\d,])"),
    re.compile(r"(?:[\w.*<>-]+/)+[\w.*<>-]*[\w*>]"),
    re.compile(r"`[^`]+`"),
    re.compile(r"\b[a-z][a-z0-9]*(?:_[a-z0-9]+)+\b"),
]


def tokens(text: str) -> list[str]:
    flat = normalize(text)
    found: dict[str, None] = {}
    for pattern in TOKEN_PATTERNS:
        for match in pattern.finditer(flat):
            found[match.group(0)] = None
    return list(found)


def read(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def linked_docs(text: str, base: str = "") -> set[str]:
    found = set(re.findall(r"\]\((docs/[\w./-]+\.md)\)", text))
    if base:
        found |= {base + m for m in re.findall(r"\]\(([\w-]+\.md)\)", text)}
    return found


def index_rows(agents: str) -> list[list[str]]:
    section = agents.split("\n## Index", 1)
    if len(section) < 2:
        return []
    rows = []
    for line in section[1].split("\n"):
        if line.startswith("## "):
            break
        if not line.startswith("|") or set(line) <= set("|-: "):
            continue
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if cells and cells[0] == "Area":
            continue
        rows.append(cells)
    return rows


def path_exists(path: str) -> bool:
    path = path.rstrip("/")
    bases = [ROOT, ROOT / "crates" / "server" / "src"]
    for base in bases:
        if any(ch in path for ch in "*?"):
            if glob.glob(str(base / path)):
                return True
        elif (base / path).exists() or (base / (path + ".rs")).exists():
            return True
    return False


def suite_exists(name: str) -> bool:
    return any(
        (ROOT / crate / "tests" / f"{name}.rs").exists()
        for crate in ["crates/server", "crates/client", "xtask"]
    )


def xtask_commands() -> str:
    return "\n".join(read(p) for p in sorted((ROOT / "xtask" / "src").rglob("*.rs")))


def check_index(agents: str, errors: list[str]) -> set[str]:
    docs: set[str] = set()
    commands = xtask_commands()
    rows = index_rows(agents)
    if not rows:
        errors.append("AGENTS.md: no '## Index' table found")
    for cells in rows:
        if len(cells) != 4:
            errors.append(f"index row has {len(cells)} cells, not 4: {cells}")
            continue
        area, code, doc, gates = cells
        row_docs = re.findall(r"\((docs/[\w./-]+\.md)\)", doc)
        if not row_docs:
            errors.append(f"index row '{area}': no doc link")
        for d in row_docs:
            if not (ROOT / d).exists():
                errors.append(f"index row '{area}': {d} does not exist")
            elif RULES_HEADING not in read(ROOT / d):
                errors.append(f"index row '{area}': {d} has no '{RULES_HEADING}' section")
        for p in re.findall(r"`([^`]+)`", code):
            if not path_exists(p):
                errors.append(f"index row '{area}': path {p} does not exist")
        for s in re.findall(r"suite::(\w+)::", gates):
            if not suite_exists(s):
                errors.append(f"index row '{area}': suite {s} has no tests/{s}.rs")
        for x in re.findall(r"`([a-z0-9-]+-(?:oracle|audit|interop|smoke))`", gates):
            if f'"{x}"' not in commands:
                errors.append(f"index row '{area}': xtask has no command {x}")
    docs |= linked_docs(agents)
    if "docs/content-index.md" in docs and CONTENT_INDEX.exists():
        docs |= linked_docs(read(CONTENT_INDEX), "docs/")
    return docs


def check_tokens(entries, agents: str, reachable: set[str], errors: list[str]) -> int:
    missing_total = 0
    cache: dict[str, str] = {}
    flat_agents = normalize(agents)
    for entry in entries:
        haystack = [flat_agents]
        for d in entry["docs"]:
            if d == "AGENTS.md":
                continue
            path = ROOT / d
            if not path.exists():
                errors.append(f"[{entry['head']}] destination {d} does not exist")
                continue
            if d not in reachable:
                errors.append(f"[{entry['head']}] destination {d} is not linked from the index")
            if d not in cache:
                text = read(path)
                if RULES_HEADING not in text:
                    errors.append(f"{d}: no '{RULES_HEADING}' section")
                cache[d] = normalize(text)
            haystack.append(cache[d])
        joined = "\n".join(haystack)
        missing = [t for t in entry["tokens"] if t not in joined and t not in entry["docs"]]
        if missing:
            missing_total += len(missing)
            errors.append(f"[{entry['head']}] missing in {entry['docs']}: {missing}")
    return missing_total


def entries_from_old(old: str, manifest: list[dict], reachable: set[str], errors: list[str]):
    by_head = {m["head"]: m for m in manifest}
    entries = []
    for bullet in parse_bullets(old):
        h = head(bullet)
        match = by_head.get(h)
        if match is None:
            match = next((m for m in manifest if h[:48] == m["head"][:48]), None)
        if match is not None:
            docs = match["docs"]
        else:
            see = re.findall(r"See (docs/[\w./-]+\.md)", normalize(bullet))
            docs = [see[-1]] if see and see[-1] in reachable else []
            if not docs:
                errors.append(f"unmapped bullet: {h}")
                continue
        entries.append({"head": h, "docs": docs, "tokens": tokens(bullet)})
    return entries


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--check", action="store_true", help="check against the manifest (default)")
    parser.add_argument("--old", type=Path, help="check an older AGENTS.md bullet by bullet")
    args = parser.parse_args()

    agents = read(AGENTS)
    manifest = json.loads(read(MANIFEST))
    errors: list[str] = []
    reachable = check_index(agents, errors)
    if args.old is not None:
        entries = entries_from_old(read(args.old), manifest, reachable, errors)
        source = str(args.old)
    else:
        entries = manifest
        source = "manifest"
    missing = check_tokens(entries, agents, reachable, errors)
    token_count = sum(len(e["tokens"]) for e in entries)
    for e in errors:
        print(e)
    print(
        f"check_agents_index: {source}: {len(entries)} bullets, {token_count} tokens, "
        f"{missing} missing; {len(index_rows(agents))} index rows; "
        f"{len(errors)} problem(s)"
    )
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
