#!/bin/sh
# Replayable Moriarty probes for baker-street-pr-577-r3.
# Writes only under $TMPDIR/…
set -eu
WRITE=$TMPDIR/…
WT=~/git/taskalisk-wt-rfc-0020
HEAD=1a8cea364ef13d53998b5a00ec1eb621f8fe68c9
LOG=$WRITE/logs
mkdir -p "$LOG" "$WRITE/scratch/docs/rfc" "$WRITE/scratch/docs/decisions"

{
  echo "cwd=$(pwd)"
  echo "date=$(date -Iseconds)"
  echo "HEAD_before=$(git -C "$WT" rev-parse HEAD)"
  echo "porcelain_before=$(git -C "$WT" status --porcelain)"
} > "$LOG/identity-before.txt"

python3.13 "$WRITE/probes/inspect_docs.py" > "$LOG/inspect_docs.stdout" 2> "$LOG/inspect_docs.stderr"
echo "inspect_docs_exit=$?" >> "$LOG/inspect_docs.stdout"

# wide-md --check on scratch copies only
cp $TMPDIR/… "$WRITE/scratch/docs/rfc/"
cp $TMPDIR/… "$WRITE/scratch/docs/decisions/"
cp $TMPDIR/… "$WRITE/scratch/docs/rfc/"
cp $TMPDIR/… "$WRITE/scratch/docs/"
set +e
wide-md --check \
  "$WRITE/scratch/docs/rfc/0020-published-read-scope.md" \
  "$WRITE/scratch/docs/decisions/0020-published-read-scope.md" \
  "$WRITE/scratch/docs/rfc/README.md" \
  "$WRITE/scratch/docs/README.md" \
  > "$LOG/wide-md-check.stdout" 2> "$LOG/wide-md-check.stderr"
echo $? > "$LOG/wide-md-check.exit"
set -e

{
  echo "HEAD_after=$(git -C "$WT" rev-parse HEAD)"
  echo "porcelain_after=$(git -C "$WT" status --porcelain)"
} > "$LOG/identity-after.txt"

# Confirm scratch copies were not rewritten by --check
python3.13 - <<'PY' > "$LOG/scratch-unchanged.txt"
from pathlib import Path
import hashlib
pairs = [
    ("$TMPDIR/…",
     "round-3/evidence/moriarty/scratch/docs/rfc/0020-published-read-scope.md"),
    ("$TMPDIR/…",
     "round-3/evidence/moriarty/scratch/docs/decisions/0020-published-read-scope.md"),
    ("$TMPDIR/…",
     "round-3/evidence/moriarty/scratch/docs/rfc/README.md"),
    ("$TMPDIR/…",
     "round-3/evidence/moriarty/scratch/docs/README.md"),
]
ok = True
for src, dst in pairs:
    a = hashlib.sha256(Path(src).read_bytes()).hexdigest()
    b = hashlib.sha256(Path(dst).read_bytes()).hexdigest()
    print(f"{dst} match={a==b} sha256={b}")
    ok = ok and a == b
print("all_match", ok)
PY
