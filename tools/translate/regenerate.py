"""Translates every component, block and template again with this folder's
translator, formats each Rust file as check.py does (rustfmt, then `dx fmt`
for Dioxus), and compares it with the file the registry holds.

Usage: python3 -I tools/translate/regenerate.py [--work <dir>] [--upstream <ndekoui export>]

Prints, for components and for blocks and templates, how many translated
files match the registry, which differ, which the registry does not hold
(translated, not landed), and which the registry holds that the translator
no longer writes. Exits 1 when a file differs."""
import argparse
import filecmp
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
# `python3 -I` leaves the script's folder out of sys.path: put it back for paths.py.
sys.path.insert(0, str(HERE))
from paths import REPO, UPSTREAM  # noqa: E402

TOOLS_PATH = os.path.expanduser("~/.cache/ndekoui-rs-tools/bin")
CARGO_PATH = os.path.expanduser("~/.cargo/bin")
FLAVOURS = ["leptos", "dioxus"]
# Each translator script, the registry folders its output lands in.
RUNS = [
    ("components", "run.mjs", ["components"]),
    ("blocks and templates", "items.mjs", ["blocks", "templates"]),
]


def environment():
    path = os.pathsep.join([TOOLS_PATH, CARGO_PATH, os.environ.get("PATH", "")])
    return {**os.environ, "PATH": path}


def translate(script, upstream, out):
    icons = REPO / "crates" / "leptos" / "src" / "icons" / "generated.rs"
    command = [
        "node", str(HERE / script),
        "--upstream", upstream,
        "--icons", str(icons),
        "--out", str(out),
        "--report", str(out.with_suffix(".json")),
    ]
    translated = subprocess.run(command, capture_output=True, text=True)
    if translated.returncode != 0:
        sys.exit(f"{script} failed:\n{translated.stderr.strip()}")


def format_file(path, flavour):
    env = environment()
    subprocess.run(["rustfmt", "--edition", "2024", str(path)], check=True, capture_output=True, cwd=REPO, env=env)
    if flavour == "dioxus":
        subprocess.run(["dx", "fmt", "--file", str(path)], check=True, capture_output=True, cwd=REPO, env=env)


def rust_files(folder):
    if not folder.exists():
        return set()
    return {path.relative_to(folder) for path in folder.rglob("*.rs")}


def compare(out, flavour, kinds):
    counts = {"same": 0, "different": [], "not in registry": [], "registry only": []}
    for kind in kinds:
        written = out / flavour / kind
        held = REPO / "registry" / flavour / kind
        written_files = rust_files(written)
        held_files = rust_files(held)
        for relative in sorted(written_files):
            label = f"{flavour}/{kind}/{relative}"
            if relative not in held_files:
                counts["not in registry"].append(label)
                continue
            path = written / relative
            format_file(path, flavour)
            is_same = filecmp.cmp(path, held / relative, shallow=False)
            if is_same:
                counts["same"] += 1
                continue
            counts["different"].append(label)
        for relative in sorted(held_files - written_files):
            counts["registry only"].append(f"{flavour}/{kind}/{relative}")
    return counts


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--work", help="folder for the translated files (default: a temporary one)")
    parser.add_argument("--upstream", default=UPSTREAM)
    parser.add_argument("--verbose", action="store_true", help="list the files of every group")
    arguments = parser.parse_args()
    work = arguments.work
    if work is None:
        work = tempfile.mkdtemp(prefix="regenerate-")
    work = Path(work)
    shutil.rmtree(work, ignore_errors=True)
    work.mkdir(parents=True)
    different_total = 0
    for name, script, kinds in RUNS:
        out = work / Path(script).stem
        translate(script, arguments.upstream, out)
        for flavour in FLAVOURS:
            counts = compare(out, flavour, kinds)
            different = counts["different"]
            different_total += len(different)
            summary = (
                f"{name}, {flavour}: {counts['same']} same, {len(different)} different, "
                f"{len(counts['not in registry'])} not in registry, {len(counts['registry only'])} registry only"
            )
            print(summary)
            for label in different:
                print(f"  different: {label}")
            if arguments.verbose:
                for group in ["not in registry", "registry only"]:
                    for label in counts[group]:
                        print(f"  {group}: {label}")
    print(f"{different_total} different")
    if different_total > 0:
        sys.exit(1)


if __name__ == "__main__":
    main()
