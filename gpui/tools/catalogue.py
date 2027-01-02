"""Writes the modules and the catalogue of the GPUI gallery from those of the Dioxus one.

An item enters as soon as its file exists in registry/gpui.
"""

import json
import re
import shutil
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TWIN = ROOT / "gallery/dioxus/src"
GALLERY = ROOT / "gpui/gallery/src"
WRITTEN_BY_HAND = {"ui", "core", "hooks", "lib"}
BUNDLES = ("blocks", "templates")
# The pages written by hand, each in a web program of its own.
OWN_SHELVES = ("docs", "kit")
# How much one web program holds. A template is a whole page: it counts for two items.
GROUP_SIZE = 70
TEMPLATE_WEIGHT = 2

MODULE = re.compile(r'#\[path = "([^"]+)"\]\s*pub mod (\w+);')
USE = re.compile(r"^use crate::components::([\w:]+)::(\w+);$", re.M)
SHARED = re.compile(r'#\[path = "([^"]+)"\]\s*pub mod parts \{(.*?)^\}', re.S | re.M)
SHARED_MODULE = re.compile(r'#\[path = "([^"]+)"\]\s*pub mod (\w+);')
WIDTH = re.compile(r'name: "([\w-]+)",\s*title: "[^\n]*",\s*width: PreviewWidth::(\w+)')
PAGE_NAME = re.compile(r'name: "([\w-]+)"')
VIEW = re.compile(r"fn (\w+)_view\(\) -> Element \{\s*rsx! \{\s*(\w+) \{\}")


def parts_of(category, text):
    """The files the items of a category share, as an inline module."""
    found = SHARED.search(text)
    if not found:
        return []
    path = found[1].replace("registry/dioxus", "registry/gpui")
    folder = (TWIN / "components" / category / path).resolve()
    lines = []
    for file, name in SHARED_MODULE.findall(found[2]):
        if (folder / file).is_file():
            lines.append(f'    #[path = "{file}"]')
            lines.append(f"    pub mod {name};")
    if not lines:
        return []
    return ["", "#[allow(dead_code)]", f'#[path = "{path}"]', "pub mod parts {", *lines, "}"]


def modules_of(category, text):
    """The modules of a category whose GPUI file exists, with that file."""
    text = SHARED.sub("", text)
    found = []
    for twin_path, name in MODULE.findall(text):
        path = twin_path.replace("registry/dioxus", "registry/gpui")
        file = (TWIN / "components" / category / path).resolve()
        if file.is_file():
            found.append((name, path, file))
    return found


def write(path, lines):
    path.parent.mkdir(parents=True, exist_ok=True)
    text = "\n".join(lines) + "\n"
    # From its input, rustfmt does not follow the `mod` lines into the items.
    formatted = subprocess.run(
        ["rustfmt", "--edition", "2024"], input=text, capture_output=True, text=True, check=True
    )
    path.write_text(formatted.stdout)


def write_modules():
    components = GALLERY / "components"
    index = []
    present = {}
    for folder in sorted((TWIN / "components").iterdir()):
        category = folder.name
        if not folder.is_dir() or category in WRITTEN_BY_HAND:
            continue
        text = (folder / "mod.rs").read_text()
        modules = modules_of(category, text)
        shutil.rmtree(components / category, ignore_errors=True)
        if not modules:
            continue
        lines = []
        for name, path, file in modules:
            lines.append(f'#[path = "{path}"]')
            lines.append(f"pub mod {name};")
            present[f"{category}::{name}"] = file
        lines += parts_of(category, text)
        write(components / category / "mod.rs", lines)
        index.append(f"pub mod {category};")
    for folder in sorted(WRITTEN_BY_HAND):
        index.append(f'#[path = "../../../../registry/gpui/{folder}/mod.rs"]')
        index.append(f"pub mod {folder};")
    write(components / "mod.rs", index)
    return present


def shelf_of(module, file):
    category = module.split("::")[0]
    if category not in BUNDLES:
        return category
    place = file.relative_to(ROOT / "registry/gpui" / category)
    return f"{category}_{place.parts[0]}"


def write_catalogue(present):
    shelves = {}
    for table in ("component_pages/table.rs", "bundle_pages/table.rs"):
        text = (TWIN / table).read_text()
        module_of = {name: module for module, name in USE.findall(text)}
        frame_of = dict(WIDTH.findall(text))
        for view, component in VIEW.findall(text):
            module = module_of[component]
            if module not in present:
                continue
            shelf = shelf_of(module, present[module])
            slug = view.replace("_", "-")
            frame = frame_of.get(slug, "Page")
            shelves.setdefault(shelf, []).append((slug, frame, module, component))
    folder = GALLERY / "catalogue"
    shutil.rmtree(folder, ignore_errors=True)
    for shelf, items in shelves.items():
        lines = ["use gpui::IntoElement;", ""]
        lines += [f"use crate::components::{module}::{name};" for *_, module, name in items]
        lines += ["use crate::stage::{Frame, Page};", "", "pub const PAGES: &[Page] = &["]
        for slug, frame, _, component in items:
            lines.append("    Page {")
            lines.append(f'        name: "{slug}",')
            lines.append(f"        frame: Frame::{frame},")
            lines.append(f"        draw: || {component}::new().into_any_element(),")
            lines.append("    },")
        lines.append("];")
        write(folder / f"{shelf}.rs", lines)
    names = sorted(shelves)
    lines = [f"pub mod {name};" for name in names]
    lines += ["", "use crate::stage::Page;", "use crate::{docs, kit};"]
    lines += ["", "pub const SHELVES: &[(&str, &[Page])] = &["]
    lines += [f'    ("{name}", {name}::PAGES),' for name in OWN_SHELVES]
    lines += [f'    ("{name}", {name}::PAGES),' for name in names]
    lines.append("];")
    write(folder / "mod.rs", lines)
    return shelves


def groups_of(shelves):
    """Shelves in alphabetical order, cut in programs a browser loads fast enough."""
    groups = [[name] for name in OWN_SHELVES]
    size = GROUP_SIZE
    for shelf in sorted(shelves):
        weight = len(shelves[shelf])
        if shelf.startswith("templates_"):
            weight *= TEMPLATE_WEIGHT
        if size + weight > GROUP_SIZE:
            groups.append([])
            size = 0
        groups[-1].append(shelf)
        size += weight
    return groups


def write_programs(shelves):
    folder = GALLERY / "bin"
    for old in folder.glob("pages_*.rs"):
        old.unlink()
    group_of = {}
    for number, shelves_in in enumerate(groups_of(shelves)):
        lines = ["use ndekoui_gpui_gallery::stage::start;"]
        own = shelves_in[0]
        if own in OWN_SHELVES:
            lines += [f"use ndekoui_gpui_gallery::{own};", "", "fn main() {"]
            lines += [f"    start(&[{own}::PAGES]);", "}"]
            text = (GALLERY / own / "mod.rs").read_text()
            group_of.update((name, number) for name in PAGE_NAME.findall(text))
        else:
            lines += ["use ndekoui_gpui_gallery::catalogue;", "", "fn main() {", "    start(&["]
            lines += [f"        catalogue::{shelf}::PAGES," for shelf in shelves_in]
            lines += ["    ]);", "}"]
        lines[:2] = sorted(lines[:2])
        write(folder / f"pages_{number:02}.rs", lines)
        for shelf in shelves_in:
            for slug, *_ in shelves.get(shelf, []):
                group_of[slug] = number
    text = json.dumps(group_of, indent=0, sort_keys=True)
    (GALLERY.parent / "pages.json").write_text(text + "\n")


shelves = write_catalogue(write_modules())
write_programs(shelves)
count = sum(len(items) for items in shelves.values())
print(f"{count} items in the catalogue")
