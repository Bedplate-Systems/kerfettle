"""Run native conformance, linked C differential tests, and dependency checks."""
import json
import os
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
run(swarf, "test", *sorted(Path("examples").glob("*.sw")), *sorted(Path("tests/conformance").glob("*.sw")))
with tempfile.TemporaryDirectory() as work:
    obj = Path(work) / "kernel.o"
    program = Path(work) / ("caller" + exe)
    run(swarf, "build", "tests/integration/kernel.sw", "--object", "-o", obj)
    run(os.environ.get("SWARF_CLANG", "clang"), "tests/integration/caller.c", obj, "-o", program)
    run(program)
print("C ABI: 8181 inputs passed")
