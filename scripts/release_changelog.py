#!/usr/bin/env python3
"""Changelog entries from pull request bodies: check one body, or write a release section (stub)."""
from __future__ import annotations

import sys
from dataclasses import dataclass
from typing import Optional, Sequence, Tuple

TAGS = ("Added", "Changed", "Fixed")
REPOSITORY = "flyingrobots/taskalisk"
TAG_GLOB = "v*"
COLLABORATOR_ASSOCIATIONS = frozenset({"OWNER", "MEMBER", "COLLABORATOR"})


class ChangelogError(ValueError):
    """A pull request body has no valid `## Changelog` section."""


@dataclass(frozen=True)
class Entry:
    tag: str
    text: str


@dataclass(frozen=True)
class PullRequest:
    number: int
    body: str
    login: str
    association: str


@dataclass(frozen=True)
class Release:
    text: str
    problems: Tuple[str, ...]
    notices: Tuple[str, ...]


def parse_changelog(body: str) -> Tuple[Entry, ...]:
    return ()


def render_release(pulls: Sequence[PullRequest], *, repo: str, version: str, date: str) -> Release:
    return Release("", (), ())


def main(argv: Optional[Sequence[str]] = None) -> int:
    return 0


if __name__ == "__main__":
    sys.exit(main())
