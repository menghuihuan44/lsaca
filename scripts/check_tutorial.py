#!/usr/bin/env python3
"""Check the shape of every tutorial chapter.

The tutorial is a series, not a pile of pages: each chapter promises a runnable
example, an lsaca-and-Rust comparison table with reason labels, a Migrating from
Rust checklist, a summary, exercises and a link to the next chapter.  This gate
keeps that promise executable so a chapter cannot quietly lose one of its parts.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent
TUTORIAL = REPO_ROOT / "docs" / "tutorial"
APPENDIX = TUTORIAL / "appendix-a-rust-difference-matrix.md"
EXPECTED_CHAPTERS = 12
BT = chr(96)
FENCE = BT * 3
LABELS = (
    "Same",
    "Different model",
    "Not implemented yet",
    "Design tradeoff",
    "Tooling",
)


def chapter_files() -> list[Path]:
    return sorted(
        path
        for path in TUTORIAL.glob("*.md")
        if re.fullmatch(r"\d{2}-[a-z0-9-]+\.md", path.name)
    )


def section(text: str, heading: str) -> str | None:
    """Return the body of a level-2 section, up to the next level-2 heading."""
    match = re.search(rf"^## {re.escape(heading)}\s*$", text, re.MULTILINE)
    if match is None:
        return None
    body = text[match.end() :]
    following = re.search(r"^## ", body, re.MULTILINE)
    return body if following is None else body[: following.start()]


def subsection(text: str, heading: str) -> str | None:
    """Return the body of a level-3 subsection, up to the next level-2 heading."""
    match = re.search(rf"^### {re.escape(heading)}\s*$", text, re.MULTILINE)
    if match is None:
        return None
    body = text[match.end() :]
    following = re.search(r"^## ", body, re.MULTILINE)
    return body if following is None else body[: following.start()]


def check_chapter(path: Path, number: int, problems: list[str]) -> None:
    text = path.read_text(encoding="utf-8")
    name = path.name

    heading = re.search(r"^# (\d+)\. ", text, re.MULTILINE)
    if heading is None or int(heading.group(1)) != number:
        problems.append(f"{name}: expected a '# {number}. ...' title")

    for expected in ("## lsaca and Rust", "### Migrating from Rust"):
        count = len(re.findall(rf"^{re.escape(expected)}\s*$", text, re.MULTILINE))
        if count != 1:
            problems.append(f"{name}: expected exactly one '{expected}', found {count}")

    comparison = section(text, "lsaca and Rust")
    if comparison is not None:
        rows = [
            line
            for line in comparison.splitlines()
            if line.startswith("| ") and not line.startswith("| Topic")
        ]
        if "| Topic | Rust | lsaca | Why |" not in comparison:
            problems.append(f"{name}: comparison table header is missing")
        if len(rows) < 5:
            problems.append(f"{name}: comparison table has fewer than five rows")
        if not re.search(
            r"\*\*(?:Same|Different model|Not implemented yet|Design tradeoff|Tooling)\b",
            comparison,
        ):
            problems.append(f"{name}: comparison table has no reason label")

    migration = subsection(text, "Migrating from Rust")
    if migration is not None:
        bullets = [line for line in migration.splitlines() if line.startswith("* ")]
        if len(bullets) < 2:
            problems.append(f"{name}: migration checklist has fewer than two bullets")

    for expected in ("Summary", "Exercises"):
        count = len(re.findall(rf"^## {expected}\s*$", text, re.MULTILINE))
        if count != 1:
            problems.append(f"{name}: expected exactly one '## {expected}', found {count}")

    if not re.search(r"^" + FENCE + r"ls(?:,|\s|$)", text, re.MULTILINE):
        problems.append(f"{name}: no runnable 'ls' example")

    next_link = re.search(r"^Next: \[[^\]]+\]\(([^)]+)\)", text, re.MULTILINE)
    if next_link is None:
        problems.append(f"{name}: no 'Next:' link")
    else:
        target = (TUTORIAL / next_link.group(1)).resolve()
        if not target.exists():
            problems.append(f"{name}: 'Next:' target {next_link.group(1)} does not exist")


def check_index(problems: list[str]) -> None:
    readme = TUTORIAL / "README.md"
    text = readme.read_text(encoding="utf-8")
    for path in chapter_files():
        if f"]({path.name})" not in text:
            problems.append(f"README.md: chapter {path.name} is not in the chapter table")
    for label in LABELS:
        if f"**{label}**" not in text:
            problems.append(f"README.md: label '{label}' is not explained")
    if "Migrating from Rust" not in text:
        problems.append("README.md: the migration-checklist promise is not described")


def main() -> int:
    chapters = chapter_files()
    problems: list[str] = []
    if len(chapters) != EXPECTED_CHAPTERS:
        problems.append(
            f"expected {EXPECTED_CHAPTERS} numbered tutorial chapters, found {len(chapters)}"
        )
    for index, path in enumerate(chapters, start=1):
        check_chapter(path, index, problems)
    check_index(problems)

    if not APPENDIX.exists():
        problems.append("appendix-a-rust-difference-matrix.md: missing")

    if problems:
        print(f"tutorial structure: {len(problems)} problem(s)")
        for problem in problems:
            print(f"  {problem}")
        return 1

    print(
        f"tutorial structure: {len(chapters)} chapters, "
        f"{len(chapters)} comparison tables, {len(chapters)} migration checklists, "
        f"{len(chapters)} example sets; OK"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
