#!/bin/bash
# Usage: run_fair.sh CASE NAME  -- fresh git-archive copy of HEAD, git apply the patch, run the record's command.
set -u
CASE="${1:?}"; N="${2:?}"; M="$CASE/evidence/moriarty"; D="$M/fair/$N"
mkdir "$D" || exit 2
mkdir "$D/src"
git -C "$CASE/subject" archive 27306877592020ebdc86192bd63ab1ec4390c414 | tar -x -C "$D/src" || exit 2
(cd "$D/src" && git -c core.autocrlf=false apply --verbose "$M/mutants/$N.patch") > "$D/apply.log" 2>&1 || { echo BLOCKED-apply > "$D/outcome"; exit 2; }
(cd "$D/src" && PYTHONDONTWRITEBYTECODE=1 timeout 120 python3 -m unittest -v tests.test_taskalisk_execute_skill) > "$D/stdout" 2> "$D/stderr"
echo $? > "$D/exit"
