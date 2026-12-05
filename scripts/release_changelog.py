#!/usr/bin/env python3
"""Changelog entries from pull request bodies: check one body, or write a release section from merged ones.

Each pull request body carries a `## Changelog` section. `check` validates one body (the CI check);
`release` reads the bodies of the pull requests merged in a tag range through the GitHub REST API and
prints the release section for CHANGELOG.md. Standard library only; the settings below are the only
repository-specific part.
"""
from __future__ import annotations

import argparse
import datetime
import json
import os
import re
import subprocess
import sys
from dataclasses import dataclass
from pathlib import Path
from typing import Dict, List, Optional, Sequence, Tuple

# --- Settings: edit these to use the script in another repository. -------------------------------
REPOSITORY = "flyingrobots/taskalisk"  # owner/name whose pull requests `release` reads (--repo overrides)
TAGS = ("Added", "Changed", "Fixed")  # entry tags, in the order the release section lists them
HEADING = "Changelog"  # the pull request body section: `## Changelog`
TAG_GLOB = "v*"  # release tags; `release` starts after the latest one reachable from --to
CHANGELOG = "CHANGELOG.md"  # the file `release --write` edits (--changelog overrides)
# author_association values that mark a repository collaborator; any other author is credited.
COLLABORATOR_ASSOCIATIONS = frozenset({"OWNER", "MEMBER", "COLLABORATOR"})
# --------------------------------------------------------------------------------------------------

MAX_BODY_CHARS = 1_000_000  # GitHub caps a body at 65,536 characters; anything far larger is refused
GH_TIMEOUT_SECONDS = 60
REFERENCE = re.compile(r"(?<![\w.-])[A-Za-z0-9][A-Za-z0-9-]*/[A-Za-z0-9._-]+#[1-9][0-9]*\b")
FENCE = re.compile(r"^ {0,3}(`{3,}|~{3,})(.*)$")
ATX_HEADING = re.compile(r"^ {0,3}#{1,6}(?:[ \t]|$)")
SECTION_HEADING = re.compile(r"^ {0,3}##[ \t]+" + re.escape(HEADING) + r"[ \t]*$")
ENTRY = re.compile(r"^-[ \t]+(?P<tag>[A-Za-z][A-Za-z -]*?)[ \t]*:(?P<text>.*)$")
COMMENT = re.compile(r"<!--.*?(?:-->|\Z)", re.S)
REVERTS = re.compile(r"(?m)^Reverts (?P<repo>[A-Za-z0-9][A-Za-z0-9-]*/[A-Za-z0-9._-]+)#(?P<number>[1-9][0-9]*)[ \t]*$")
MERGE_SUBJECT = re.compile(r"^Merge pull request #(?P<number>[1-9][0-9]*)\b")
SQUASH_SUBJECT = re.compile(r"\(#(?P<number>[1-9][0-9]*)\)$")

HOW_TO_FIX = """Add this section to the pull request body:

## Changelog

- Added: <what a user can now do> (owner/repo#N)

Each entry is one line that starts with "- Added: ", "- Changed: " or "- Fixed: " and cites its issue as \
owner/repo#N. A change with nothing to tell users takes the single line "none" instead of entries."""


class ChangelogError(ValueError):
    """A pull request body has no valid `## Changelog` section; the message says what to add."""


class ReleaseError(RuntimeError):
    """`release` cannot read the history or a pull request (exit 3)."""


class ReleaseRefused(ValueError):
    """`release --write` would overwrite a released section (exit 1)."""


@dataclass(frozen=True)
class Entry:
    """One changelog line: a tag from TAGS and its text, which cites at least one owner/repo#N."""

    tag: str
    text: str


@dataclass(frozen=True)
class PullRequest:
    """The fields of a merged pull request that the release section uses."""

    number: int
    body: str
    login: str
    association: str


@dataclass(frozen=True)
class Release:
    """A rendered release section, the pull requests that block it, and informational notices."""

    text: str
    problems: Tuple[str, ...]
    notices: Tuple[str, ...]


def _refuse(message: str) -> ChangelogError:
    return ChangelogError(message + "\n\n" + HOW_TO_FIX)


def _sections(lines: Sequence[str]) -> List[Tuple[int, List[str]]]:
    """Each `## Changelog` section outside code fences: its first content line number and its lines."""
    sections: List[Tuple[int, List[str]]] = []
    current: Optional[List[str]] = None
    fence: Optional[str] = None
    for number, line in enumerate(lines, start=1):
        opened = FENCE.match(line)
        if fence is not None:
            if opened and opened.group(1)[0] == fence[0] and len(opened.group(1)) >= len(fence) \
                    and not opened.group(2).strip():
                fence = None
        elif opened and not (opened.group(1)[0] == "`" and "`" in opened.group(2)):
            fence = opened.group(1)
        elif SECTION_HEADING.match(line):
            current = []
            sections.append((number + 1, current))
            continue
        elif ATX_HEADING.match(line):
            current = None
            continue
        if current is not None:
            current.append(line)
    return sections


def _entry(line: str, number: int) -> Entry:
    match = ENTRY.match(line)
    if not match:
        raise _refuse("Body line {} is not a changelog entry: `{}`.".format(number, line))
    tag, text = match.group("tag"), match.group("text").strip()
    if tag not in TAGS:
        raise _refuse("Body line {}: `{}` is not a changelog tag; use {} or {}.".format(
            number, tag, ", ".join(TAGS[:-1]), TAGS[-1]))
    if not REFERENCE.search(text):
        raise _refuse("Body line {}: the entry `{}` cites no issue; add its reference as owner/repo#N.".format(number, line))
    return Entry(tag, text)


def parse_changelog(body: str) -> Tuple[Entry, ...]:
    """The entries of the body's one `## Changelog` section; `()` when it says `none`.

    The section runs from its heading to the next heading or the end of the body. Headings inside
    fenced code blocks do not count, HTML comments are ignored, and CRLF bodies read as LF.
    Raises ChangelogError, whose message says what to add.
    """
    if len(body) > MAX_BODY_CHARS:
        raise ChangelogError("The body is {} characters, more than {}.".format(len(body), MAX_BODY_CHARS))
    lines = body.replace("\r\n", "\n").replace("\r", "\n").split("\n")
    sections = _sections(lines)
    if not sections:
        raise _refuse("The pull request body has no `## {}` section.".format(HEADING))
    if len(sections) > 1:
        raise _refuse("The body has {} `## {}` sections; keep one.".format(len(sections), HEADING))
    first, content = sections[0]
    # A comment becomes as many newlines as it spanned, so line numbers stay true.
    uncommented = COMMENT.sub(lambda m: "\n" * m.group(0).count("\n"), "\n".join(content)).split("\n")
    meaningful = [(first + i, line.strip()) for i, line in enumerate(uncommented) if line.strip()]
    if not meaningful:
        raise _refuse("The `## {}` section is empty.".format(HEADING))
    if any(line == "none" for _, line in meaningful):
        if len(meaningful) > 1:
            raise _refuse("`none` stands alone; remove it or remove the entries.")
        return ()
    return tuple(_entry(line, number) for number, line in meaningful)


def _sentence(text: str) -> str:
    return text if text.endswith((".", "!", "?")) else text + "."


def _reverted_pairs(pulls: Sequence[PullRequest], repo: str) -> Dict[int, int]:
    """Reverted pull request number -> the reverting one, for pairs that are both in `pulls`."""
    numbers = {p.number for p in pulls}
    pairs: Dict[int, int] = {}
    for pull in pulls:
        for match in REVERTS.finditer(pull.body.replace("\r\n", "\n")):
            target = int(match.group("number"))
            if match.group("repo").lower() == repo.lower() and target in numbers and target != pull.number:
                pairs[target] = pull.number
    return pairs


def render_release(pulls: Sequence[PullRequest], *, repo: str, version: str, date: str) -> Release:
    """The `## version - date` section: entries grouped by TAGS, then by pull request number, then in
    body order. A pull request and its revert (GitHub's `Reverts owner/repo#N` line) in the same range
    both drop out. A pull request without a valid section is a problem; the caller must not publish."""
    pairs = _reverted_pairs(pulls, repo)
    dropped = set(pairs) | set(pairs.values())
    notices = ["{0}#{1} is reverted by {0}#{2} in this range; neither is listed.".format(repo, a, b)
               for a, b in sorted(pairs.items())]
    # A revert that is itself reverted restores the original change; the net entry needs a person.
    problems = ["{0}#{1} reverts {0}#{2}, and is itself reverted by {0}#{3}; write the net entry by hand.".format(
        repo, b, a, pairs[b]) for a, b in sorted(pairs.items()) if b in pairs]
    grouped: Dict[str, List[str]] = {tag: [] for tag in TAGS}
    for pull in sorted(pulls, key=lambda p: p.number):
        if pull.number in dropped:
            continue
        try:
            entries = parse_changelog(pull.body)
        except ChangelogError as error:
            problems.append("{}#{}: {}".format(repo, pull.number, str(error).split("\n", 1)[0]))
            continue
        credit = "" if pull.association in COLLABORATOR_ASSOCIATIONS else " Contributed by @{}.".format(pull.login)
        for entry in entries:
            grouped[entry.tag].append("- {} Pull request {}#{}.{}".format(
                _sentence(entry.text), repo, pull.number, credit))
    parts = ["## {} - {}\n".format(version, date)]
    for tag in TAGS:
        if grouped[tag]:
            parts.append("\n### {}\n\n{}\n".format(tag, "\n".join(grouped[tag])))
    if len(parts) == 1:
        parts.append("\nNo user-visible changes.\n")
    return Release("".join(parts), tuple(problems), tuple(notices))


def _git(*args: str) -> str:
    result = subprocess.run(["git"] + list(args), capture_output=True, text=True, check=False,
                            timeout=GH_TIMEOUT_SECONDS)
    if result.returncode != 0:
        raise ReleaseError("git {} failed: {}".format(" ".join(args), result.stderr.strip()[:500]))
    return result.stdout


def _revision(name: str, flag: str) -> str:
    if not name or name.startswith("-"):
        raise ReleaseError("{} must name a revision, not `{}`.".format(flag, name))
    return name


def pull_numbers(start: str, end: str) -> Tuple[List[int], List[str]]:
    """The pull requests merged into `end` since `start`, from first-parent commit subjects: GitHub's
    `Merge pull request #N` merge commits and `(#N)` squash commits. Also the commits that are neither."""
    log = _git("log", "--first-parent", "--format=%h %s", "{}..{}".format(start, end), "--")
    numbers: List[int] = []
    others: List[str] = []
    for line in log.splitlines():
        subject = line.split(" ", 1)[1] if " " in line else ""
        match = MERGE_SUBJECT.match(subject) or SQUASH_SUBJECT.search(subject)
        if match:
            number = int(match.group("number"))
            if number not in numbers:
                numbers.append(number)
        else:
            others.append(line)
    return numbers, others


def fetch_pull(gh: str, repo: str, number: int) -> PullRequest:
    """One REST call: `gh api repos/{repo}/pulls/{number}`. Raises ReleaseError on any failure."""
    result = subprocess.run([gh, "api", "repos/{}/pulls/{}".format(repo, number)], capture_output=True,
                            text=True, check=False, timeout=GH_TIMEOUT_SECONDS)
    where = "{}#{}".format(repo, number)
    if result.returncode != 0:
        raise ReleaseError("reading {} failed: {}".format(where, result.stderr.strip()[:500]))
    try:
        data = json.loads(result.stdout)
        user = data["user"]
        pull = PullRequest(number=int(data["number"]), body=data.get("body") or "", login=str(user["login"]),
                           association=str(data["author_association"]))
        merged = data.get("merged_at")
    except (ValueError, KeyError, TypeError) as error:
        raise ReleaseError("{}: unexpected API answer ({})".format(where, error)) from error
    if pull.number != number or not merged:
        raise ReleaseError("{} is not a merged pull request.".format(where))
    return pull


def insert_release(changelog: str, section: str, version: str) -> str:
    """`changelog` with `section` above its first released section (the first `## ` heading that is
    not `## Unreleased`), or at the end. Refuses a version that already has a heading."""
    if re.search(r"(?m)^## " + re.escape(version) + r"(?:\s|$)", changelog):
        raise ReleaseRefused("the changelog already has a `## {}` section; nothing was written.".format(version))
    match = re.search(r"(?m)^## (?!Unreleased\b)", changelog)
    if match is None:
        return changelog.rstrip("\n") + "\n\n" + section
    return changelog[:match.start()] + section + "\n" + changelog[match.start():]


def _release(args: argparse.Namespace) -> int:
    end = _revision(args.to, "--to")
    start = _revision(args.start, "--from") if args.start else _git(
        "describe", "--tags", "--abbrev=0", "--match", TAG_GLOB, end).strip()
    numbers, others = pull_numbers(start, end)
    for line in others:
        print("notice: not a pull request merge: {}".format(line), file=sys.stderr)
    pulls = [fetch_pull(args.gh, args.repo, number) for number in numbers]
    date = args.date or datetime.datetime.now(datetime.timezone.utc).date().isoformat()
    release = render_release(pulls, repo=args.repo, version=args.version, date=date)
    for notice in release.notices:
        print("notice: " + notice, file=sys.stderr)
    sys.stdout.write(release.text)
    print("{} pull requests merged in {}..{}".format(len(pulls), start, end), file=sys.stderr)
    if release.problems:
        for problem in release.problems:
            print("problem: " + problem, file=sys.stderr)
        print("Fix each body above (it can be edited after the merge), then run this again.", file=sys.stderr)
        return 1
    if args.write:
        path = Path(args.changelog)
        try:
            text = insert_release(path.read_text(encoding="utf-8"), release.text, args.version)
        except ReleaseRefused as error:
            print("error: {}".format(error), file=sys.stderr)
            return 1
        path.write_text(text, encoding="utf-8")
        print("wrote the {} section to {}".format(args.version, path), file=sys.stderr)
    return 0


def _check(args: argparse.Namespace) -> int:
    if args.body_env is not None:
        body = os.environ.get(args.body_env, "")
    elif args.body_file == "-":
        body = sys.stdin.read()
    else:
        body = Path(args.body_file).read_text(encoding="utf-8")
    try:
        entries = parse_changelog(body)
    except ChangelogError as error:
        print(str(error))
        return 1
    if entries:
        print("The `## {}` section has {} entr{}.".format(HEADING, len(entries), "y" if len(entries) == 1 else "ies"))
    else:
        print("The `## {}` section says `none`.".format(HEADING))
    return 0


def _parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        description=__doc__.split("\n", 1)[0],
        epilog="Section grammar: a `## {}` heading, then either the single line `none`, or one line per "
               "entry, `- TAG: text`, where TAG is one of {} and the text cites its issue as owner/repo#N. "
               "Exit 0: ok; 1: an invalid body, a merged pull request without a valid section, or a version "
               "the changelog already has; 2: usage; 3: a git or API failure.".format(HEADING, ", ".join(TAGS)))
    commands = parser.add_subparsers(dest="command", required=True, metavar="{check,release}")
    check = commands.add_parser("check", help="check one pull request body; exit 1 with what to add")
    source = check.add_mutually_exclusive_group(required=True)
    source.add_argument("--body-env", metavar="NAME", help="read the body from this environment variable")
    source.add_argument("--body-file", metavar="PATH", help="read the body from this file, or - for stdin")
    release = commands.add_parser(
        "release", help="print the release section for the pull requests merged in a range",
        description="Print the release section for the pull requests merged after --from up to --to. "
                    "Reads each pull request once over the REST API with `gh api`. Never commits or pushes.")
    release.add_argument("--version", required=True, help="the release version, as in `## VERSION - DATE`")
    release.add_argument("--date", help="the release date, YYYY-MM-DD (default: today, UTC)")
    release.add_argument("--from", dest="start", metavar="REV",
                         help="start after this revision (default: the latest {} tag before --to)".format(TAG_GLOB))
    release.add_argument("--to", default="HEAD", metavar="REV", help="end at this revision (default: HEAD)")
    release.add_argument("--repo", default=REPOSITORY, help="owner/name (default: {})".format(REPOSITORY))
    release.add_argument("--gh", default="gh", help="the gh executable (default: gh)")
    release.add_argument("--write", action="store_true",
                         help="also insert the section into the changelog file; without it nothing is written")
    release.add_argument("--changelog", default=CHANGELOG, help="the file --write edits (default: {})".format(CHANGELOG))
    return parser


def main(argv: Optional[Sequence[str]] = None) -> int:
    args = _parser().parse_args(argv)
    if args.command == "check":
        return _check(args)
    try:
        return _release(args)
    except ReleaseError as error:
        print("error: {}".format(error), file=sys.stderr)
        return 3


if __name__ == "__main__":
    sys.exit(main())
