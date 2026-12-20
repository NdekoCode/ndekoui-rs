"""Checks what run.mjs translated, file by file, as a lane checks an item:
formats each Rust file (rustfmt, then `dx fmt` for Dioxus), lints the files
in a scratch library crate per flavour (clippy -D warnings, for the host and
for wasm32), then compares their server markup with React's (markup.py).

Usage: python3 -I check.py --repo <ndekoui-rs worktree> --target <cargo target>
                           --work <dir> --out <run.mjs --out> --report <run.mjs --report>
                           [file ...]

A file is `registry/ndeko/components/<category>/<name>.tsx`; without files,
every translated file of the report. Writes <work>/results.json, with each
check of each file: `passed` or what failed."""
import argparse
import json
import os
import re
import shutil
import subprocess
import sys
import tomllib
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent)]
from paths import REPO, lanes_directory  # noqa: E402
from strip_comments import without_comments  # noqa: E402
LANES = lanes_directory()
TOOLS_PATH = os.path.expanduser("~/.cache/ndekoui-rs-tools/bin")
SKIPPED_DEPENDENCIES = {"console_error_panic_hook", "wasm-bindgen-test"}
FLAVOURS = ["leptos", "dioxus"]
WASM = "wasm32-unknown-unknown"
LINT_ROUNDS = 4


def environment(target):
    variables = dict(os.environ)
    variables["CARGO_TARGET_DIR"] = target
    variables["CARGO_INCREMENTAL"] = "0"
    cargo_bin = os.path.expanduser("~/.cargo/bin")
    variables["PATH"] = f"{TOOLS_PATH}:{cargo_bin}:{variables['PATH']}"
    return variables


def in_slot(command):
    return command


def dependency_lines(repo, flavour):
    """The gallery's dependencies, with the workspace's versions and the
    gallery's features: the lint crate builds as the gallery does."""
    root = tomllib.loads((repo / "Cargo.toml").read_text())
    shared = root["workspace"]["dependencies"]
    gallery = tomllib.loads((repo / f"gallery/{flavour}/Cargo.toml").read_text())
    lines = []
    for name, spec in gallery["dependencies"].items():
        if name in SKIPPED_DEPENDENCIES:
            continue
        if name.startswith("ndekoui-"):
            folder = name.removeprefix("ndekoui-")
            lines.append(f'{name} = {{ path = "{repo}/crates/{folder}" }}')
            continue
        features = []
        if isinstance(spec, dict) and spec.get("workspace"):
            features = list(spec.get("features", []))
            spec = shared[name]
        if isinstance(spec, str):
            spec = {"version": spec}
        spec = dict(spec)
        spec["features"] = sorted(set(features) | set(spec.get("features", [])))
        parts = []
        for key, value in spec.items():
            if isinstance(value, bool):
                parts.append(f"{key} = {str(value).lower()}")
            elif isinstance(value, list):
                inner = ", ".join(f'"{item}"' for item in value)
                parts.append(f"{key} = [{inner}]")
            else:
                parts.append(f'{key} = "{value}"')
        lines.append(f"{name} = {{ {', '.join(parts)} }}")
    return lines


def module_name(path):
    """The module the lint crate names a file by: its folder's name for a
    `mod.rs`, which holds an item of several files, else its own."""
    if path.name == "mod.rs":
        return path.parent.name
    return path.stem


def parts_folder(path):
    """The `parts` folder beside a category's component that shares parts
    with others of its category, else None."""
    is_component = path.parent.parent.name == "components"
    folder = path.parent / "parts"
    if is_component and folder.is_dir():
        return folder
    return None


def module_lines(files):
    """The `mod` lines of the files: a file at the crate's root, or, for a
    component that shares parts, in a module of its category beside the
    category's `parts` module, as in a project."""
    lines = []
    categories = {}
    for path in files:
        folder = parts_folder(path)
        if folder is None:
            lines.append(f'#[path = "{path}"]')
            lines.append(f"pub mod {module_name(path)};")
            continue
        categories.setdefault(path.parent.name, []).append(path)
    for category, paths in categories.items():
        lines.append(f"pub mod {category} {{")
        for path in paths:
            lines.append(f'    #[path = "{path}"]')
            lines.append(f"    pub mod {module_name(path)};")
        lines.append("    pub mod parts {")
        folder = parts_folder(paths[0])
        for part in sorted(folder.glob("*.rs")):
            lines.append(f'        #[path = "{part}"]')
            lines.append(f"        pub mod {part.stem};")
        lines.append("    }")
        lines.append("}")
    return lines


def write_lint_crate(repo, work, flavour, files):
    folder = work / "lint" / flavour
    source = folder / "src"
    source.mkdir(parents=True, exist_ok=True)
    manifest = [
        "[package]",
        f'name = "translator-lint-{flavour}"',
        'version = "0.0.0"',
        'edition = "2024"',
        "publish = false",
        "",
        "[dependencies]",
        *dependency_lines(repo, flavour),
        "",
        "[lints.rust]",
        'unsafe_code = "forbid"',
        "",
        "[workspace]",
        "",
    ]
    (folder / "Cargo.toml").write_text("\n".join(manifest))
    lock = folder / "Cargo.lock"
    lock.write_text((repo / "Cargo.lock").read_text())
    lines = [
        "//! The translated components, linted beside the gallery's items.",
        "",
        f'#[path = "{repo}/gallery/{flavour}/src/components/mod.rs"]',
        "pub mod components;",
    ]
    lines += module_lines(files)
    (source / "lib.rs").write_text("\n".join(lines) + "\n")
    return folder


def failing_files(output, files, owners):
    """The files a clippy run with `--message-format=short` blames, each
    item's message counted against the file that holds the item."""
    blamed = set()
    by_path = {str(path): path for path in files}
    by_path.update(owners)
    for line in output.splitlines():
        match = re.match(r"^(/[^:]+\.rs):\d+:\d+: (error|warning)", line)
        if match is None:
            continue
        path = by_path.get(match.group(1))
        if path is not None:
            blamed.add(path)
    return blamed


def log_name(wasm):
    if wasm:
        return "clippy-wasm.txt"
    return "clippy.txt"


def check_name(flavour, wasm):
    if wasm:
        return f"clippy {flavour} wasm"
    return f"clippy {flavour}"


def status_of(checks):
    failed = {name: value for name, value in checks.items() if value != "passed"}
    if not failed:
        return "ok"
    return "; ".join(f"{name}: {value}" for name, value in failed.items())


def first_messages(output, path, owners):
    """The first messages about an item, from any of its files."""
    paths = [str(path)]
    for file, owner in owners.items():
        if owner == path:
            paths.append(file)
    messages = []
    for line in output.splitlines():
        for file in paths:
            if line.startswith(f"{file}:"):
                messages.append(line.removeprefix(f"{file}:"))
    return messages[:3]


def lint(repo, work, flavour, files, target, wasm, owners):
    """Clippy over the files, dropping the files it blames until the rest
    passes. `owners` maps the other files of an item to its root file.
    Returns {path: "passed" or the first messages}."""
    results = {}
    remaining = list(files)
    for _ in range(LINT_ROUNDS):
        if not remaining:
            break
        folder = write_lint_crate(repo, work, flavour, remaining)
        command = ["cargo", "clippy", "--offline", "--lib", "--message-format=short"]
        if wasm:
            command += ["--target", WASM]
        command += ["--", "-D", "warnings"]
        run = subprocess.run(in_slot(command), cwd=folder, capture_output=True, text=True, env=environment(target))
        log = folder / log_name(wasm)
        log.write_text(run.stderr)
        if run.returncode == 0:
            for path in remaining:
                results[path] = "passed"
            return results
        blamed = failing_files(run.stderr, remaining, owners)
        if not blamed:
            tail = "\n".join(run.stderr.splitlines()[-20:])
            sys.exit(f"{flavour}: clippy failed outside the translated files, see {log}\n{tail}")
        for path in blamed:
            results[path] = "; ".join(first_messages(run.stderr, path, owners))
        remaining = [path for path in remaining if path not in blamed]
    for path in remaining:
        results.setdefault(path, "not run: too many rounds")
    return results


def format_files(paths, flavour, target):
    results = {}
    for path in paths:
        path.write_text(without_comments(path.read_text()))
        formatted = subprocess.run(["rustfmt", "--edition", "2024", str(path)], capture_output=True, text=True, env=environment(target))
        if formatted.returncode != 0:
            results[path] = "rustfmt: " + formatted.stderr.strip().splitlines()[0]
            continue
        if flavour == "dioxus":
            dx = subprocess.run(["dx", "fmt", "--file", str(path)], capture_output=True, text=True, env=environment(target))
            checked = subprocess.run(["dx", "fmt", "--check", "--file", str(path)], capture_output=True, text=True, env=environment(target))
            is_clean = dx.returncode == 0 and checked.returncode == 0
            if not is_clean:
                results[path] = "dx fmt: " + (dx.stderr + checked.stdout).strip()[:200]
                continue
        again = subprocess.run(["rustfmt", "--edition", "2024", "--check", str(path)], capture_output=True, text=True, env=environment(target))
        if again.returncode != 0:
            results[path] = "rustfmt --check after dx fmt"
            continue
        results[path] = "passed"
    return results


def component_name(path):
    text = path.read_text()
    match = re.search(r"^pub fn ([A-Za-z0-9_]+)\(", text, re.M)
    return match.group(1)


def markup(repo, work, target, entries):
    """markup.py over the files that passed lint in both flavours. Returns
    {file: "passed" or the flavours that differ}."""
    names = []
    by_label = {}
    for entry in entries:
        label = entry["component"]
        names.append(f"{label}={entry['file']}#default")
        by_label[label] = entry["file"]
    results = {}
    if not names:
        return results
    command = [
        sys.executable, "-I", str(LANES / "markup" / "markup.py"),
        "--repo", str(repo), "--target", target, "--work", str(work / "markup"),
        "--extra", str(work / "files"), *names,
    ]
    run = subprocess.run(in_slot(command), capture_output=True, text=True, env=environment(target))
    (work / "markup.txt").write_text(run.stdout + run.stderr)
    differing = {}
    for match in re.finditer(r"^DIFFERS (\S+) \((\w+)\):", run.stdout, re.M):
        differing.setdefault(match.group(1), []).append(match.group(2))
    printed = re.findall(r"^(\w+): (\d+) compared, (\d+) different$", run.stdout, re.M)
    printed_flavours = {flavour for flavour, _, _ in printed}
    for label, file in by_label.items():
        missing = [flavour for flavour in FLAVOURS if flavour not in printed_flavours]
        if missing:
            results[file] = "printer failed: " + ", ".join(missing)
            continue
        flavours = differing.get(label)
        if flavours:
            results[file] = "different: " + ", ".join(flavours)
            continue
        results[file] = "passed"
    return results


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--repo", default=str(REPO))
    parser.add_argument("--target", required=True)
    parser.add_argument("--work", required=True)
    parser.add_argument("--out", required=True)
    parser.add_argument("--report", required=True)
    parser.add_argument("files", nargs="*")
    arguments = parser.parse_args()
    repo = Path(arguments.repo).resolve()
    work = Path(arguments.work).resolve()
    out = Path(arguments.out).resolve()
    report = json.loads(Path(arguments.report).read_text())
    translated = [entry for entry in report if entry["status"] == "translated"]
    if arguments.files:
        wanted = set(arguments.files)
        translated = [entry for entry in translated if entry["file"] in wanted or entry.get("item") in wanted]
    files_folder = work / "files"
    if files_folder.exists():
        shutil.rmtree(files_folder)
    entries = []
    owners = {flavour: {} for flavour in FLAVOURS}
    for entry in translated:
        paths = {}
        files = {}
        outputs = entry.get("outputs", [entry["output"]])
        for flavour in FLAVOURS:
            files[flavour] = []
            for output in outputs:
                source = out / flavour / output
                copy = files_folder / flavour / output
                copy.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(source, copy)
                files[flavour].append(copy)
            paths[flavour] = files_folder / flavour / entry["output"]
            for copy in files[flavour]:
                if copy != paths[flavour]:
                    owners[flavour][str(copy)] = paths[flavour]
        component = entry.get("component") or component_name(paths["leptos"])
        entries.append({"file": entry["file"], "item": entry["item"], "output": entry["output"], "outputs": outputs, "paths": paths, "files": files, "component": component, "checks": {}})
    for flavour in FLAVOURS:
        paths = [path for entry in entries for path in entry["files"][flavour]]
        formatted = format_files(paths, flavour, arguments.target)
        for entry in entries:
            failures = [formatted[path] for path in entry["files"][flavour] if formatted[path] != "passed"]
            status = "passed"
            if failures:
                status = failures[0]
            entry["checks"][f"fmt {flavour}"] = status
    for flavour in FLAVOURS:
        for wasm in [False, True]:
            key = check_name(flavour, wasm)
            ready = [entry["paths"][flavour] for entry in entries if all(value == "passed" for value in entry["checks"].values())]
            results = lint(repo, work, flavour, ready, arguments.target, wasm, owners[flavour])
            for entry in entries:
                entry["checks"][key] = results.get(entry["paths"][flavour], "not run")
    ready = [entry for entry in entries if all(value == "passed" for value in entry["checks"].values())]
    compared = markup(repo, work, arguments.target, ready)
    for entry in entries:
        entry["checks"]["markup"] = compared.get(entry["file"], "not run")
    for entry in entries:
        status = status_of(entry["checks"])
        print(f"{entry['file']}: {status}")
    passed = [entry for entry in entries if all(value == "passed" for value in entry["checks"].values())]
    print(f"{len(passed)} of {len(entries)} pass every check")
    for entry in entries:
        entry["paths"] = {flavour: str(path) for flavour, path in entry["paths"].items()}
        entry["files"] = {flavour: [str(path) for path in paths] for flavour, paths in entry["files"].items()}
    (work / "results.json").write_text(json.dumps(entries, indent=1) + "\n")


if __name__ == "__main__":
    main()
