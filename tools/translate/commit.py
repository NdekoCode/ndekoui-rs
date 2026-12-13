"""Commits each component that check.py passed, one item per commit, in the
lane's worktree: both flavours' files at their registry places, the item in
each items.toml, its parity row, its page in both galleries (pages.mjs),
then `feat(components): port <item>`. A block or template brings every
file of its folder, and its commit is `feat(blocks): port <item>` or
`feat(templates): port <item>`. Before each commit,
`cargo xtask build-registry` must accept the item; the dist/ it writes is
put back, since the integrator rebuilds it.

Usage: python3 -I commit.py --repo <ndekoui-rs worktree> --target <cargo target>
                            --ndekoui <ndekoui checkout> --results <check.py results.json>
                            [--upstream <ndekoui export>] [item ...]"""
import argparse
import json
import os
import re
import shutil
import subprocess
import sys
import textwrap
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from paths import REPO, UPSTREAM, lanes_directory, ndekoui_directory  # noqa: E402
LANES = lanes_directory()
PAGES = HERE / "pages.mjs"
TOOLS_PATH = os.path.expanduser("~/.cache/ndekoui-rs-tools/bin")
FLAVOURS = ["leptos", "dioxus"]
CHECKS = ["lint=passed", "same as ndekoui=passed", "unit tests=n/a"]
LISTS = ["parity.json", "registry/leptos/items.toml", "registry/dioxus/items.toml"]

# What pages.mjs writes in each gallery.
GALLERY_PATHS = [
    "gallery/leptos/src/component_pages",
    "gallery/leptos/src/bundle_pages",
    "gallery/leptos/src/components",
    "gallery/dioxus/src/component_pages",
    "gallery/dioxus/src/bundle_pages",
    "gallery/dioxus/src/components",
]

# The kinds of items that keep a folder each, by the folder of their files.
BUNDLE_KINDS = ["blocks", "templates"]


def environment(target):
    variables = dict(os.environ)
    variables["CARGO_TARGET_DIR"] = target
    variables["CARGO_INCREMENTAL"] = "0"
    cargo_bin = os.path.expanduser("~/.cargo/bin")
    variables["PATH"] = f"{TOOLS_PATH}:{cargo_bin}:{variables['PATH']}"
    return variables


def git(repo, *arguments):
    run = subprocess.run(["git", *arguments], cwd=repo, capture_output=True, text=True)
    if run.returncode != 0:
        sys.exit(f"git {' '.join(arguments)} failed:\n{run.stderr}")
    return run.stdout


def registry_entry(upstream, name):
    registry = json.loads((Path(upstream) / "registry.json").read_text())
    for item in registry["items"]:
        if item["name"] == name:
            return item
    sys.exit(f"{name} is not in ndekoui's registry.json")


def listing(item, flavour, code):
    crate_name = f"ndekoui_{flavour}"
    names_crate = f"{crate_name}::" in code
    crates = "[]"
    if names_crate:
        crates = f'["ndekoui-{flavour}"]'
    return f"\n[{item}]\ncrates = {crates}\n"


def add_listing(repo, item, flavour, code):
    path = repo / f"registry/{flavour}/items.toml"
    text = path.read_text()
    is_listed = re.search(rf"^\[{re.escape(item)}\]$", text, re.M) is not None
    if is_listed:
        sys.exit(f"{item} is listed in {path} already")
    path.write_text(text + listing(item, flavour, code))


def build_registry(repo, target, ndekoui):
    command = ["cargo", "xtask", "build-registry", "--ndekoui", ndekoui]
    run = subprocess.run(command, cwd=repo, capture_output=True, text=True, env=environment(target))
    restore_dist(repo)
    if run.returncode != 0:
        tail = "\n".join(run.stderr.splitlines()[-8:])
        return f"build-registry failed:\n{tail}"
    return None


def write_pages(repo, upstream):
    command = ["node", str(PAGES), "--upstream", upstream, "--repo", str(repo)]
    run = subprocess.run(command, capture_output=True, text=True)
    if run.returncode != 0:
        return f"pages.mjs failed:\n{run.stderr.strip()}"
    return None


def restore_gallery(repo):
    git(repo, "checkout", "--", *GALLERY_PATHS)
    untracked = git(repo, "ls-files", "--others", "--exclude-standard", *GALLERY_PATHS)
    for line in untracked.splitlines():
        (repo / line).unlink()


def roll_back(repo, paths, created):
    """Puts the lists and the gallery back, removes the files the item
    added and restores those it rewrote, as a category's shared part that
    an item committed earlier."""
    git(repo, "checkout", "--", *LISTS)
    for path in created:
        path.unlink()
    rewritten = [path for path in paths if path not in created]
    if rewritten:
        git(repo, "checkout", "--", *rewritten)
    for path in created:
        remove_empty_folders(repo, path.parent)
    restore_gallery(repo)


def remove_empty_folders(repo, folder):
    """Removes the folder and its parents while they are empty, up to the
    flavour's registry folder: an item's folder and its group's."""
    registries = {repo / "registry" / flavour for flavour in FLAVOURS}
    while folder not in registries and folder.is_dir():
        has_files = any(folder.iterdir())
        if has_files:
            return
        folder.rmdir()
        folder = folder.parent


def restore_dist(repo):
    git(repo, "checkout", "--", "dist")
    untracked = git(repo, "ls-files", "--others", "--exclude-standard", "dist")
    for line in untracked.splitlines():
        (repo / line).unlink()


def bundle_kind(result):
    """`blocks` or `templates` for an item that keeps a folder, else None."""
    parts = result["file"].split("/")
    kind = parts[2]
    if kind in BUNDLE_KINDS:
        return kind
    return None


def message(item, entry, result):
    description = entry.get("description", "").rstrip(".")
    first = description[:1]
    rest = description[1:]
    lowered = first.lower() + rest
    category = entry["categories"][-1]
    scope = "components"
    files = "file"
    kind = bundle_kind(result)
    if kind is not None:
        scope = kind
        files = "files"
    body = (
        f"{entry.get('title', item)}: {lowered}. The translator wrote both "
        f"flavours from ndekoui's {files}, and they draw the same server markup. "
        f"Both galleries show it at /view/{scope}/{category}/{item}."
    )
    wrapped = textwrap.fill(body, width=72, break_on_hyphens=False, break_long_words=False)
    return f"feat({scope}): port {item}\n\n{wrapped}\n"


def commit_item(repo, target, ndekoui, upstream, result, checks_registry):
    item = result["item"]
    outputs = result.get("outputs", [result["output"]])
    paths = []
    created = []
    for flavour in FLAVOURS:
        sources = result.get("files", {}).get(flavour, [result["paths"][flavour]])
        codes = []
        for source, output in zip(sources, outputs, strict=True):
            source = Path(source)
            destination = repo / f"registry/{flavour}" / output
            destination.parent.mkdir(parents=True, exist_ok=True)
            is_new = not destination.exists()
            shutil.copyfile(source, destination)
            paths.append(destination)
            if is_new:
                created.append(destination)
            codes.append(source.read_text())
        add_listing(repo, item, flavour, "\n".join(codes))
    parity = [sys.executable, "-I", str(LANES / "parity.py"), str(repo), item, "--new", *CHECKS]
    subprocess.run(parity, check=True, capture_output=True, text=True)
    problem = write_pages(repo, upstream)
    should_build_registry = problem is None and checks_registry
    if should_build_registry:
        problem = build_registry(repo, target, ndekoui)
    if problem is not None:
        roll_back(repo, paths, created)
        return problem
    entry = registry_entry(upstream, item)
    files = [str(path.relative_to(repo)) for path in paths]
    git(repo, "add", *files, *LISTS, *GALLERY_PATHS)
    run = subprocess.run(["git", "commit", "-q", "-F", "-"], cwd=repo, input=message(item, entry, result), capture_output=True, text=True)
    if run.returncode != 0:
        return f"git commit failed: {run.stderr.strip()}"
    sha = git(repo, "rev-parse", "--short", "HEAD").strip()
    return f"committed {sha}"


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--repo", default=str(REPO))
    parser.add_argument("--target", required=True)
    parser.add_argument("--ndekoui", default=str(ndekoui_directory()))
    parser.add_argument("--results", required=True)
    parser.add_argument("--upstream", default=UPSTREAM)
    # --no-registry: one `cargo xtask build-registry` after the whole wave
    # instead of one per item.
    parser.add_argument("--no-registry", action="store_true")
    parser.add_argument("items", nargs="*")
    arguments = parser.parse_args()
    repo = Path(arguments.repo).resolve()
    status = git(repo, "status", "--porcelain")
    if status.strip():
        sys.exit(f"{repo} has changes: commit or drop them first")
    results = json.loads(Path(arguments.results).read_text())
    passed = [result for result in results if all(value == "passed" for value in result["checks"].values())]
    if arguments.items:
        wanted = set(arguments.items)
        passed = [result for result in passed if result["item"] in wanted]
    parity = json.loads((repo / "parity.json").read_text())
    for result in passed:
        is_listed = result["item"] in parity["items"]
        if is_listed:
            print(f"{result['item']}: in parity.json already")
            continue
        outcome = commit_item(repo, arguments.target, arguments.ndekoui, arguments.upstream, result, not arguments.no_registry)
        print(f"{result['item']}: {outcome}")


if __name__ == "__main__":
    main()
