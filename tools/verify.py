"""Run native conformance, linked C differential tests, and dependency checks."""
import json
import os
import re
from pathlib import Path
import subprocess
import tempfile

root = Path(__file__).resolve().parents[1]
os.chdir(root)
exe = ".exe" if os.name == "nt" else ""
swarf = root / "target" / "debug" / ("swarf" + exe)
def run(*args):
    subprocess.run(args, check=True)

metadata = json.loads(subprocess.check_output(["cargo", "metadata", "--locked", "--format-version", "1"]))
if len(metadata["packages"]) != 1:
    raise SystemExit("Review third-party package licenses before updating the dependency baseline")
for doc in root.rglob("*.md"):
    if "target" in doc.relative_to(root).parts:
        continue
    for link in re.findall(r"\[[^\]]+\]\(([^ )]+)\)", doc.read_text(encoding="utf-8")):
        if "://" not in link and not (doc.parent / link.split("#")[0]).exists():
            raise SystemExit(f"{doc}: missing documentation target {link}")
run(swarf, "test", *sorted(Path("examples").glob("*.sw")), *sorted(Path("tests/conformance").glob("*.sw")),
    *sorted(Path("tests/regression").glob("*.sw")))
for case, diagnostic in {"mismatched-call": "expected Bool", "sibling-scope": "unknown variable x"}.items():
    result = subprocess.run([swarf, "check", f"tests/compile-fail/{case}.sw"], capture_output=True, text=True)
    if result.returncode != 1 or diagnostic not in result.stderr:
        raise SystemExit(f"{case}: unexpected status or diagnostic: {result}")
with tempfile.TemporaryDirectory() as work:
    obj = Path(work) / "kernel.o"
    program = Path(work) / ("caller" + exe)
    run(swarf, "build", "tests/integration/kernel.sw", "--object", "-o", obj)
    run(os.environ.get("SWARF_CLANG", "clang"), "tests/integration/caller.c", obj, "-o", program)
    run(program)
print("C ABI: 8181 inputs passed")
