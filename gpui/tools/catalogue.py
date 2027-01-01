"""Writes the modules and the catalogue of the GPUI gallery from those of the Dioxus one.

An item enters as soon as its file exists in registry/gpui.
"""

import re
import shutil
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TWIN = ROOT / "gallery/dioxus/src"
GALLERY = ROOT / "gpui/gallery/src"
WRITTEN_BY_HAND = {"ui", "core", "hooks", "lib"}
BUNDLES = ("blocks", "templates")

MODULE = re.compile(r'#\[path = "([^"]+)"\]\s*pub mod (\w+);')
USE = re.compile(r"^use crate::components::([\w:]+)::(\w+);$", re.M)
WIDTH = re.compile(r'name: "([\w-]+)",\s*title: "[^\n]*",\s*width: PreviewWidth::(\w+)')
VIEW = re.compile(r"fn (\w+)_view\(\) -> Element \{\s*rsx! \{\s*(\w+) \{\}")


def modules_of(category):
    """The modules of a category whose GPUI file exists, with that file."""
    text = (TWIN / "components" / category / "mod.rs").read_text()
    found = []
    for twin_path, name in MODULE.findall(text):
        path = twin_path.replace("registry/dioxus", "registry/gpui")
        file = (TWIN / "components" / category / path).resolve()
        if file.is_file():
            found.append((name, path, file))
    return found


def write(path, lines):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("\n".join(lines) + "\n")


def write_modules():
    components = GALLERY / "components"
    index = []
    present = {}
    for folder in sorted((TWIN / "components").iterdir()):
        category = folder.name
        if not folder.is_dir() or category in WRITTEN_BY_HAND:
            continue
        modules = modules_of(category)
        shutil.rmtree(components / category, ignore_errors=True)
        if not modules:
            continue
        lines = []
        for name, path, file in modules:
            lines.append(f'#[path = "{path}"]')
            lines.append(f"pub mod {name};")
            present[f"{category}::{name}"] = file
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
    lines += ["", "use crate::scenes;", "use crate::stage::Page;"]
    lines += ["", "pub const SHELVES: &[(&str, &[Page])] = &["]
    lines.append('    ("scenes", scenes::PAGES),')
    lines += [f'    ("{name}", {name}::PAGES),' for name in names]
    lines.append("];")
    write(folder / "mod.rs", lines)
    return sum(len(items) for items in shelves.values())


count = write_catalogue(write_modules())
print(f"{count} items in the catalogue")
