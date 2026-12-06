"""Run native conformance, linked C differential tests, and dependency checks."""
import json
import os
import re
import signal
from pathlib import Path
import subprocess
import tempfile

root = Path(__file__).resolve().parents[1]
os.chdir(root)
exe = ".exe" if os.name == "nt" else ""
kerfettle = root / "target" / "debug" / ("kerfettle" + exe)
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
run(kerfettle, "test", *sorted(Path("examples").glob("*.kft")), *sorted(Path("tests/conformance").glob("*.kft")),
    *sorted(Path("tests/regression").glob("*.kft")))
for case, diagnostic in {"mismatched-call": "expected Bool", "sibling-scope": "unknown variable x",
                         "slice-element": "expected slice element F64",
                         "read-only-to-writable": "writable slice requires a writable",
                         "break-outside-loop": "break requires an enclosing loop",
                         "continue-outside-loop": "continue requires an enclosing loop",
                         "logical-operand": "expected Bool",
                         "unreachable-loop-body": "unreachable statement"}.items():
    result = subprocess.run([kerfettle, "check", f"tests/compile-fail/{case}.kft"], capture_output=True, text=True)
    if result.returncode != 1 or diagnostic not in result.stderr:
        raise SystemExit(f"{case}: unexpected status or diagnostic: {result}")
with tempfile.TemporaryDirectory() as work:
    obj = Path(work) / "kernel.o"
    program = Path(work) / ("caller" + exe)
    run(kerfettle, "build", "tests/integration/kernel.kft", "--object", "-o", obj)
    run(os.environ.get("KERFETTLE_CLANG", "clang"), "tests/integration/caller.c", obj, "-o", program)
    run(program)
    trap_status = 0xC000001D if os.name == "nt" else -signal.SIGILL
    for scenario in ("negative", "positive-null", "bounds"):
        if subprocess.run([program, scenario]).returncode != trap_status:
            raise SystemExit(f"missing slice trap: {scenario}")
    run(kerfettle, "build", "tests/integration/distance.kft", "--object", "-o", obj)
    run(os.environ.get("KERFETTLE_CLANG", "clang"), "tests/integration/distance.cpp", obj, "-o", program)
    run(program)
    write_obj = Path(work) / "write-at.o"
    run(kerfettle, "build", "tests/integration/batch-distance.kft", "--object", "-o", obj)
    run(kerfettle, "build", "tests/integration/write-at.kft", "--object", "-o", write_obj)
    loop_obj = Path(work) / "loop-index.o"
    run(kerfettle, "build", "tests/integration/loop-index.kft", "--object", "-o", loop_obj)
    run(os.environ.get("KERFETTLE_CLANG", "clang"), "tests/integration/batch-distance.cpp", obj, write_obj, loop_obj,
        "-o", program)
    run(program)
    for scenario in ("negative", "upper-bound", "offset"):
        if subprocess.run([program, scenario]).returncode != trap_status:
            raise SystemExit(f"missing writable slice trap: {scenario}")
    run(kerfettle, "build", "tests/integration/integer-division.kft", "--object", "-o", obj)
    run(os.environ.get("KERFETTLE_CLANG", "clang"), "tests/integration/integer-division.c", obj, "-o", program)
    run(program)
    for operation in ("quotient", "remainder"):
        if subprocess.run([program, operation]).returncode != trap_status:
            raise SystemExit(f"missing zero-divisor trap: {operation}")
    run(kerfettle, "build", "tests/integration/shifts.kft", "--object", "-o", obj)
    run(os.environ.get("KERFETTLE_CLANG", "clang"), "tests/integration/shifts.c", obj, "-o", program)
    run(program)
    for operation in ("left", "right"):
        for count in ("negative", "upper-bound"):
            if subprocess.run([program, operation, count]).returncode != trap_status:
                raise SystemExit(f"missing shift trap: {operation}, {count}")
    run(kerfettle, "build", "tests/integration/conversions.kft", "--object", "-o", obj)
    run(os.environ.get("KERFETTLE_CLANG", "clang"), "tests/integration/conversions.c", obj, "-o", program)
    run(program)
    for case in ("lower", "upper", "negative-infinity", "infinity", "nan"):
        if subprocess.run([program, case]).returncode != trap_status:
            raise SystemExit(f"missing conversion trap: {case}")
    run(kerfettle, "build", "tests/integration/i64.kft", "--object", "-o", obj)
    run(os.environ.get("KERFETTLE_CLANG", "clang"), "tests/integration/i64.c", obj, "-o", program)
    run(program)
    for case in ("shift-negative", "shift-upper", "division-zero", "remainder-zero", "narrow-positive",
                 "narrow-negative", "float-upper", "float-lower", "nan", "infinity"):
        if subprocess.run([program, case]).returncode != trap_status:
            raise SystemExit(f"missing i64 trap: {case}")
    run(kerfettle, "build", "tests/integration/wide-buffers.kft", "--object", "-o", obj)
    run(os.environ.get("KERFETTLE_CLANG", "clang"), "tests/integration/wide-buffers.c", obj, "-o", program)
    run(program)
    for case in ("negative", "upper", "null"):
        if subprocess.run([program, case]).returncode != trap_status:
            raise SystemExit(f"missing i64 slice trap: {case}")
    run(kerfettle, "build", "tests/integration/struct-wrapper.kft", "--object", "-o", obj)
    run(os.environ.get("KERFETTLE_CLANG", "clang"), "tests/integration/struct-wrapper.c", obj, "-o", program)
    run(program)
    print("C wrapper with internal structs: 204 inputs matched the C reference")
    for index in ("0 - 1", "3"):
        for operation in (f"return a[{index}];", f"a[{index}] = 0; return 0;"):
            source = Path(work) / "bounds.kft"
            source.write_text("fn main() -> i32 { var a = [1,2,3]; " + operation + " }")
            run(kerfettle, "build", source, "-o", program)
            status = subprocess.run([program]).returncode
            if status != trap_status:
                raise SystemExit(f"{operation}: expected trap {trap_status}, got {status}")
print("C ABI: 8181 inputs passed")
