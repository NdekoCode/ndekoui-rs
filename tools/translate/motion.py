"""Registers the motion items of `registry/<flavour>/core` and the examples
of their docs pages in both galleries: the modules of `components/core`, the
rows of each items.toml, and `docs/table.rs`, which lists the examples with
the titles and anchors of ndekoui's docs index. Everything is computed from
the files that exist, so running it again changes nothing.

Usage: python3 -I motion.py --repo <ndekoui-rs worktree> --upstream <ndekoui source>
       [--hand <folder with leptos/ and dioxus/> --slugs <slug> ...]
With --hand, first copies each slug's component and examples from there:
<flavour>/core/<slug>.rs and <flavour>/docs/<slug>/*.rs, with underscores in
place of dashes.
"""
import argparse
import re
import shutil
import subprocess
from pathlib import Path

FLAVOURS = ["leptos", "dioxus"]
ITEM_PREFIX = "motion-"
EXAMPLE = re.compile(
    r"slug: '(?P<slug>[^']+)',\s*example: '(?P<example>[^']+)',\s*"
    r"title: (?P<title>'[^']*'|\"[^\"]*\"),\s*pageTitle: (?P<page_title>'[^']*'|\"[^\"]*\"),\s*"
    r"anchor: '(?P<anchor>[^']*)'"
)
CRATE = re.compile(r"\b(ndekoui_(?:leptos|dioxus|core))::")
COMPONENT = re.compile(r"^pub fn ([A-Z]\w*)\(", re.M)
SECTION = re.compile(r"^\[(?P<name>[^\]]+)\]$", re.M)
ELEMENTS = {"leptos": "AnyView", "dioxus": "Element"}


def module_of(name):
    return name.replace("-", "_")


def item_name_of(slug):
    if slug.startswith(ITEM_PREFIX):
        return slug
    return ITEM_PREFIX + slug


def copy_hand(hand, repo, slug):
    for flavour in FLAVOURS:
        component = hand / flavour / "core" / f"{module_of(slug)}.rs"
        if component.is_file():
            shutil.copyfile(component, repo / "registry" / flavour / "core" / component.name)
        source = hand / flavour / "docs" / module_of(slug)
        if not source.is_dir():
            continue
        target = repo / "gallery" / flavour / "src/docs" / module_of(slug)
        target.mkdir(parents=True, exist_ok=True)
        for file in sorted(source.glob("*.rs")):
            shutil.copyfile(file, target / file.name)


def write_core_module(repo, flavour):
    """`components/core/mod.rs`: its own comment, then every core file."""
    path = repo / "gallery" / flavour / "src/components/core/mod.rs"
    comment = [line for line in path.read_text().splitlines() if line.startswith("//!")]
    lines = [*comment, ""]
    for file in sorted((repo / "registry" / flavour / "core").glob("*.rs")):
        lines.append(f'#[path = "../../../../../registry/{flavour}/core/{file.name}"]')
        lines.append(f"pub mod {file.stem};")
    path.write_text("\n".join(lines) + "\n")


def crates_of(repo, flavour, slug):
    file = repo / "registry" / flavour / "core" / f"{module_of(slug)}.rs"
    names = set(CRATE.findall(file.read_text()))
    return sorted(name.replace("_", "-") for name in names)


def add_registry_row(repo, flavour, slug):
    """The item's row in items.toml, among the motion items, by name."""
    path = repo / "registry" / flavour / "items.toml"
    text = path.read_text()
    item = item_name_of(slug)
    names = [match["name"] for match in SECTION.finditer(text)]
    if item in names:
        return
    motion = [name for name in names if name.startswith(ITEM_PREFIX) and name != "motion-presets"]
    before = [name for name in motion if name < item]
    quoted = ", ".join(f'"{crate}"' for crate in crates_of(repo, flavour, slug))
    row = f"[{item}]\ncrates = [{quoted}]\n\n"
    anchor = f"[{motion[0]}]\n"
    position = text.index(anchor)
    if before:
        previous = text.index(f"[{before[-1]}]\n")
        position = text.index("\n\n", previous) + 2
    path.write_text(text[:position] + row + text[position:])


def examples_of(upstream):
    text = (upstream / "app/docs/_generated/index.ts").read_text()
    examples = []
    for match in EXAMPLE.finditer(text):
        entry = match.groupdict()
        entry["title"] = entry["title"][1:-1]
        entry["page_title"] = entry["page_title"][1:-1]
        examples.append(entry)
    return examples


def example_file(repo, flavour, entry):
    folder = repo / "gallery" / flavour / "src/docs" / module_of(entry["slug"])
    return folder / f"{module_of(entry['example'])}.rs"


def is_ported(repo, entry):
    files = [example_file(repo, flavour, entry) for flavour in FLAVOURS]
    return all(file.is_file() for file in files)


def component_of(file, example):
    """The example's component: the one its file name gives, or its only one."""
    names = COMPONENT.findall(file.read_text())
    wanted = "".join(word.capitalize() for word in example.split("-"))
    for name in names:
        if name.lower() == wanted.lower():
            return name
    if len(names) == 1:
        return names[0]
    raise SystemExit(f"{file}: no component named {wanted} among {names}")


def demo_lines(flavour, module, component):
    if flavour == "leptos":
        body = f"    view! {{ <{component} /> }}.into_any()"
    else:
        body = f"    rsx! {{\n        {component} {{}}\n    }}"
    return [f"fn {module}() -> {ELEMENTS[flavour]} {{", body, "}", ""]


def write_docs_table(repo, flavour, examples):
    ported = [entry for entry in examples if is_ported(repo, entry)]
    modules, uses, rows, demos = [], [], [], []
    for entry in ported:
        module = module_of(entry["example"])
        component = component_of(example_file(repo, flavour, entry), entry["example"])
        modules.append(f'#[path = "{module_of(entry["slug"])}/{module}.rs"]')
        modules.append(f"mod {module};")
        uses.append(f"use self::{module}::{component};")
        rows += [
            "    DocsExample {",
            f'        slug: "{entry["slug"]}",',
            f'        example: "{entry["example"]}",',
            f'        title: "{entry["title"]}",',
            f'        page_title: "{entry["page_title"]}",',
            f'        anchor: "{entry["anchor"]}",',
            f"        demo: {module}_demo,",
            "    },",
        ]
        demos += demo_lines(flavour, f"{module}_demo", component)
    lines = [
        "//! The examples whose motion item is ported, in ndekoui's order.",
        "//! Written by tools/translate/motion.py: run it again, never edit it.",
        "",
        *modules,
        "",
        f"use {flavour}::prelude::*;",
        "",
        *sorted(uses),
        "use super::DocsExample;",
        "",
        "/// The examples whose motion item is ported, in ndekoui's order.",
        "pub const DOCS_EXAMPLES: &[DocsExample] = &[",
        *rows,
        "];",
        "",
        *demos,
    ]
    path = repo / "gallery" / flavour / "src/docs/table.rs"
    path.write_text("\n".join(lines).rstrip("\n") + "\n")
    format_command = ["rustfmt", "--edition", "2024", str(path)]
    subprocess.run(format_command, check=True)
    return len(ported)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--repo", required=True)
    parser.add_argument("--upstream", required=True)
    parser.add_argument("--hand")
    parser.add_argument("--slugs", nargs="*", default=[])
    arguments = parser.parse_args()
    repo = Path(arguments.repo).resolve()
    examples = examples_of(Path(arguments.upstream).expanduser())
    for slug in arguments.slugs:
        copy_hand(Path(arguments.hand), repo, slug)
    for flavour in FLAVOURS:
        write_core_module(repo, flavour)
        for slug in arguments.slugs:
            add_registry_row(repo, flavour, slug)
        count = write_docs_table(repo, flavour, examples)
        print(f"{flavour}: {count} of {len(examples)} examples")


if __name__ == "__main__":
    main()
