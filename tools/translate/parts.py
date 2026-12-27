"""Cuts the pages of a gallery's table into parts the browser loads one at a
time: one part per category of components, per group of blocks or templates, or
per docs page. The generators of the tables (pages.mjs, motion.py and
tools/native/sync.py) write the rows and one `<demo>_view` function per row.
This file writes what follows them, from the rows alone: the function each row
names, which loads its part, and one `#[wasm_split]` function per part.

Usage: python3 -I parts.py <leptos|dioxus> <ComponentPage|BundlePage|DocsExample>
It reads the table on its input and prints it with its parts.
"""
import re
import sys

ELEMENTS = {"leptos": "AnyView", "dioxus": "Element"}
FIELD = re.compile(r'^        (\w+): "?(.*?)"?,$', re.M)


def component_part(row):
    return row["category"]


def bundle_part(row):
    return f"{row['kind']}_{row['group']}"


def docs_part(row):
    return f"docs_{row['slug']}"


# For each kind of row: its part, and the field that names it.
TABLES = {
    "ComponentPage": (component_part, "name"),
    "BundlePage": (bundle_part, "name"),
    "DocsExample": (docs_part, "example"),
}


def rows_of(text, struct):
    bodies = re.findall(rf"^    {struct} \{{\n(.*?)^    \}},", text, re.M | re.S)
    return [dict(FIELD.findall(body)) for body in bodies]


def without_parts(text, flavour):
    """The table alone: its parts always come last."""
    first = re.search(rf"\nfn \w+\(\) -> {ELEMENTS[flavour]} \{{\n    lazy_demo\(", text)
    if first is None:
        return text
    return text[: first.start()]


def part_text(flavour, part, demos):
    wrappers = []
    arms = []
    for name, demo in demos:
        wrappers.append(
            f"\nfn {demo}() -> {ELEMENTS[flavour]} {{\n"
            f'    lazy_demo(|| Box::pin({part}_part("{name}")))\n'
            "}\n"
        )
        arms.append(f'        "{name}" => {demo}_view,\n')
    return (
        "".join(wrappers)
        + f"\n#[wasm_split({part}, fallible)]\n"
        + f"fn {part}_part(name: &str) -> Result<Demo, SplitLoaderError> {{\n"
        + "    let demo: Demo = match name {\n"
        + "".join(arms)
        + '        _ => unreachable!("the table names each item of its part"),\n'
        + "    };\n"
        + "    Ok(demo)\n"
        + "}\n"
    )


def with_parts(text, flavour, struct):
    part_of, name_field = TABLES[struct]
    parts = {}
    for row in rows_of(text, struct):
        part = part_of(row).replace("-", "_")
        demos = parts.setdefault(part, [])
        demos.append((row[name_field], row["demo"]))
    table = without_parts(text, flavour).rstrip("\n") + "\n"
    texts = [part_text(flavour, part, demos) for part, demos in parts.items()]
    return table + "".join(texts)


def main():
    flavour, struct = sys.argv[1:]
    text = sys.stdin.read()
    sys.stdout.write(with_parts(text, flavour, struct))


if __name__ == "__main__":
    main()
