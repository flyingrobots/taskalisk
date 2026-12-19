#!/bin/sh
# Replay bounded Moriarty probes for baker-street-pr-577-r2.
# Writes only under $TMPDIR/…
set -eu
CASE=$TMPDIR/…
WT=~/git/taskalisk-wt-rfc-0020
OUT=$CASE/probes/replay
mkdir -p "$OUT"
export GIT_OPTIONAL_LOCKS=0
cd "$CASE"

{
  echo "timestamp=$(date -Iseconds)"
  echo "pwd=$(pwd)"
  echo "GIT_OPTIONAL_LOCKS=$GIT_OPTIONAL_LOCKS"
  git -C "$WT" rev-parse HEAD
  git -C "$WT" status --porcelain=v1
} > "$OUT/worktree-before.txt"

python3.13 "$CASE/probes/parser_probe.py" > "$OUT/parser-probe.stdout.txt" 2> "$OUT/parser-probe.stderr.txt"
echo $? > "$OUT/parser-probe.exit.txt"

python3.13 "$CASE/probes/link_probe.py" > "$OUT/link-probe.stdout.txt" 2> "$OUT/link-probe.stderr.txt"
echo $? > "$OUT/link-probe.exit.txt"

python3.13 "$CASE/probes/consistency_probe.py" > "$OUT/consistency-probe.stdout.txt" 2> "$OUT/consistency-probe.stderr.txt"
echo $? > "$OUT/consistency-probe.exit.txt"

wide-md --check \
  "$CASE/docs/rfc/0020-published-read-scope.md" \
  "$CASE/docs/decisions/0020-published-read-scope.md" \
  "$CASE/docs/rfc/README.md" \
  "$CASE/docs/README.md" \
  > "$OUT/wide-md-check.stdout.txt" 2> "$OUT/wide-md-check.stderr.txt"
echo $? > "$OUT/wide-md-check.exit.txt"

python3.13 - <<'PY' > "$OUT/hash-and-symlink.json"
import hashlib, json, os, subprocess
from pathlib import Path

GIT_ENV = os.environ.copy()
GIT_ENV["GIT_OPTIONAL_LOCKS"] = "0"

CASE = Path("$TMPDIR/…")
WT = Path("~/git/taskalisk-wt-rfc-0020")
files = [
    "docs/rfc/0020-published-read-scope.md",
    "docs/decisions/0020-published-read-scope.md",
    "docs/rfc/README.md",
    "docs/README.md",
    "docs/threat-model.md",
]
rows = []
for rel in files:
    wt = WT / rel
    scratch = CASE / rel
    def sha(p):
        data = p.read_bytes()
        return hashlib.sha256(data).hexdigest(), len(data)
    wt_sha, wt_n = sha(wt)
    sc_sha, sc_n = sha(scratch)
    blob = subprocess.check_output(
        ["git", "-C", str(WT), "rev-parse", f"HEAD:{rel}"],
        env=GIT_ENV,
    ).decode().strip()
    rows.append({
        "path": rel,
        "worktree_sha256": wt_sha,
        "scratch_sha256": sc_sha,
        "bytes": wt_n,
        "match": wt_sha == sc_sha and wt_n == sc_n,
        "git_blob": blob,
    })

link_blob = subprocess.check_output(
    ["git", "-C", str(WT), "rev-parse", "HEAD:skills/taskalisk/references/threat-model.md"],
    env=GIT_ENV,
).decode().strip()
link_bytes = subprocess.check_output(
    ["git", "-C", str(WT), "cat-file", "-p", link_blob],
    env=GIT_ENV,
)
mode = subprocess.check_output(
    ["git", "-C", str(WT), "ls-tree", "HEAD", "skills/taskalisk/references/threat-model.md"],
    env=GIT_ENV,
).decode().strip()
target_blob = subprocess.check_output(
    ["git", "-C", str(WT), "rev-parse", "HEAD:docs/threat-model.md"],
    env=GIT_ENV,
).decode().strip()
out = {
    "files": rows,
    "symlink": {
        "ls_tree": mode,
        "symlink_blob": link_blob,
        "symlink_blob_bytes": link_bytes.decode(),
        "target_blob": target_blob,
        "contents_api_reported_sha": "e342fe32cd52e4e5c719fd2697e8a4e31b47fd17",
        "contents_api_decoded_git_blob": "d1f5b40e201edb116762fddb2713065388844f8b",
        "reported_sha_equals_symlink_blob": link_blob == "e342fe32cd52e4e5c719fd2697e8a4e31b47fd17",
        "decoded_blob_equals_target": target_blob == "d1f5b40e201edb116762fddb2713065388844f8b",
        "reported_sha_equals_decoded_blob": False,
    },
}
print(json.dumps(out, indent=2))
PY

python3.13 - <<'PY' > "$OUT/claim-lines.json"
from pathlib import Path
import json
files = {
    "rfc": Path("round-2/evidence/moriarty/docs/rfc/0020-published-read-scope.md"),
    "adr": Path("round-2/evidence/moriarty/docs/decisions/0020-published-read-scope.md"),
}
needles = [
    "Editor",
    "home owner plus `--trust-owner` and `--trust-repo`",
    "home-owner-only",
    "C6 is amended",
    "original draft",
    "FAQ",
    "symlink",
    "widen the read scope",
    "Editor's Edition",
    "Editor’s Edition",
]
out = {}
for name, path in files.items():
    lines = path.read_text().splitlines()
    hits = []
    for i, line in enumerate(lines, 1):
        if any(n in line for n in needles):
            hits.append({"line": i, "text": line})
    out[name] = hits
print(json.dumps(out, indent=2, ensure_ascii=False))
PY

{
  echo "timestamp=$(date -Iseconds)"
  git -C "$WT" rev-parse HEAD
  git -C "$WT" status --porcelain=v1
} > "$OUT/worktree-after.txt"
