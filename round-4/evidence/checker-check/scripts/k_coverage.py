"""Structural coverage: which characters of the 'Review and merge gate' section fall inside a phrase the proposed
tests assert with assertIn on the section. Usage: python3 -I k_coverage.py COPY_DIR. Reads only; writes nothing."""
import ast, pathlib, re, sys
copy = pathlib.Path(sys.argv[1]).resolve()
md = (copy / "skills/taskalisk-execute/SKILL.md").read_text()
m = re.search(r"(?ms)^## Review and merge gate\n(.*?)(?=^## |\Z)", md); s = " ".join(m.group(1).split())
tree = ast.parse((copy / "tests/test_taskalisk_execute_skill.py").read_text())
phrases = set()
for node in ast.walk(tree):
    if isinstance(node, ast.Constant) and isinstance(node.value, str) and len(node.value) >= 6 and node.value in s:
        phrases.add(node.value)
cov = [False] * len(s)
for p in phrases:
    i = s.find(p)
    while i != -1:
        for k in range(i, i + len(p)): cov[k] = True
        i = s.find(p, i + 1)
# regex assertions in the section tests (fresh-context, before undraft, never review, log explicitly, Never poll)
for rx in [r"fresh[- ]context", r"(?i)before (you )?undraft", r"(?i)never review your own", r"log(ged)? (it |the timeout )?explicitly", r"Never poll CI or pull-request state"]:
    for mm in re.finditer(rx, s):
        for k in range(mm.start(), mm.end()): cov[k] = True
out, cur, start = [], None, 0
for k, c in enumerate(cov + [None]):
    if c != cur:
        if cur is False: out.append(s[start:k])
        cur, start = c, k
print(f"section chars {len(s)}, covered {sum(cov)} ({100*sum(cov)//len(s)}%), phrases {len(phrases)}")
for u in out:
    u = u.strip()
    if len(u) > 2: print("UNCOVERED:", u)
