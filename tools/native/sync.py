"""Lists the items written for ndekoui-rs alone, which ndekoui does not have.

Each `registry/native/<group>.toml` describes one group. This tool finds the
files of its items and writes `registry/native.json`, the rows of
`parity.json`, both `items.toml` and the module lists and tables of the two
galleries. Run it again after any change: the result is always the same.
Usage: python3 -I tools/native/sync.py [--check-files]
"""
import json
import re
import subprocess
import sys
import tomllib
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / 'tools/translate'))
from parts import with_parts, without_parts  # noqa: E402

FLAVOURS = ('leptos', 'dioxus')
WIDTHS = {'compact': 'Compact', 'wide': 'Wide', 'full': 'Full'}
BUNDLES = ('blocks', 'templates')


def module_of(name):
    return name.replace('-', '_')


def component_of(name):
    return ''.join(part.capitalize() for part in name.split('-'))


def read_groups():
    groups = []
    for path in sorted((REPO / 'registry/native').glob('*.toml')):
        group = tomllib.loads(path.read_text())
        for item in group['items']:
            item['group'] = group
        groups.append(group)
    return groups


def folder_of(group, flavour):
    return REPO / 'registry' / flavour / group['kind'] / module_of(group['slug'])


def files_of(item, flavour):
    group = item['group']
    folder = folder_of(group, flavour)
    root = REPO / 'registry' / flavour
    module = module_of(item['name'])
    if group['kind'] in BUNDLES:
        paths = sorted((folder / module).rglob('*.rs'))
    elif group['kind'] == 'ui':
        paths = [root / 'ui' / f'{module}.rs']
    else:
        paths = [folder / f'{module}.rs']
    return [path.relative_to(root).as_posix() for path in paths if path.is_file()]


def problems_of(groups):
    problems = []
    seen = set()
    for group in groups:
        for item in group['items']:
            name = item['name']
            if name in seen:
                problems.append(f'{name} is listed twice')
            seen.add(name)
            leptos, dioxus = (files_of(item, flavour) for flavour in FLAVOURS)
            if not leptos:
                problems.append(f'{name} has no Leptos file')
            if leptos != dioxus:
                missing = sorted(set(leptos) ^ set(dioxus))
                problems.append(f'{name} differs between flavours: {missing}')
    return problems + unlisted_of(groups)


def unlisted_of(groups):
    """The categories a list of the site or of the MCP server forgets."""
    lists = {
        'gallery/shared/catalog.rs': '"{slug}"',
        'cli/src/mcp/catalogue.rs': '"{slug}"',
        'gallery/leptos/src/component_catalog/category_thumbnail.rs': '"{slug}" =>',
        'gallery/dioxus/src/component_catalog/category_thumbnail.rs': '"{slug}" =>',
    }
    slugs = {group['slug'] for group in groups if group['kind'] == 'components'}
    problems = []
    for path, pattern in lists.items():
        text = (REPO / path).read_text()
        for slug in sorted(slugs):
            if pattern.format(slug=slug) not in text:
                problems.append(f'{path} does not list {slug}')
    return problems


def entry_of(item):
    group = item['group']
    kind = group['kind']
    if kind == 'ui':
        item_type, file_type, categories = 'registry:ui', 'registry:ui', ['primitives']
    elif kind in BUNDLES:
        item_type, file_type = 'registry:block', 'registry:component'
        categories = [kind, group['slug']]
    else:
        item_type, file_type = 'registry:component', 'registry:component'
        categories = [kind, group['slug']]
    return {
        'name': item['name'],
        'type': item_type,
        'title': item['title'],
        'description': item['description'],
        'registryDependencies': ['https://ui.ndekocode.dev/r/theme.json'],
        'files': [{'path': path, 'type': file_type} for path in files_of(item, 'leptos')],
        'categories': categories,
    }


def write(path, text):
    if path.is_file() and path.read_text() == text:
        return
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text)


def write_registry(items):
    registry = {'items': [entry_of(item) for item in items]}
    write(REPO / 'registry/native.json', json.dumps(registry, indent=2) + '\n')


def write_parity(items):
    path = REPO / 'parity.json'
    lines = path.read_text().splitlines(keepends=True)
    kept = [line for line in lines if '"commit": "native"' not in line]
    start = kept.index('  "items": {\n') + 1
    rows = [
        f'    "{item["name"]}": {{"commit": "native", "leptos": "done", "dioxus": "done"}},\n'
        for item in items
    ]
    write(path, ''.join(kept[:start] + rows + kept[start:]))


def names_crate(item, flavour):
    """Whether the item or a part it imports names the crate of its flavour."""
    root = REPO / 'registry' / flavour
    parts = folder_of(item['group'], flavour) / 'parts'
    waiting = [root / path for path in files_of(item, flavour)]
    read = set()
    while waiting:
        path = waiting.pop()
        if path in read or not path.is_file():
            continue
        read.add(path)
        text = path.read_text()
        if f'ndekoui_{flavour}' in text:
            return True
        names = re.findall(r'\bparts::(\w+)', text)
        if path.parent == parts:
            names += re.findall(r'\bsuper::(\w+)', text)
        waiting += [parts / f'{name}.rs' for name in names]
    return False


def write_manifests(items):
    for flavour in FLAVOURS:
        path = REPO / 'registry' / flavour / 'items.toml'
        kept = []
        native = {item['name'] for item in items}
        previous = json.loads(subprocess.run(
            ['git', 'show', 'HEAD:registry/native.json'], cwd=REPO, capture_output=True, text=True,
        ).stdout or '{"items": []}')
        native |= {item['name'] for item in previous['items']}
        for block in re.split(r'\n(?=\[)', path.read_text().rstrip('\n')):
            name = re.match(r'\[([^\]]+)\]', block)
            if name and name[1] in native:
                continue
            kept.append(block.rstrip('\n'))
        for item in items:
            crates = f'"ndekoui-{flavour}"' if names_crate(item, flavour) else ''
            kept.append(f'[{item["name"]}]\ncrates = [{crates}]')
        write(path, '\n\n'.join(kept) + '\n')


def module_list(flavour, group):
    """The module file of a category of components: each item, then its parts."""
    folder = folder_of(group, flavour)
    base = f'../../../../../registry/{flavour}/components/{folder.name}'
    lines = []
    for path in sorted(folder.glob('*.rs')):
        lines.append(f'#[path = "{base}/{path.name}"]\npub mod {path.stem};')
    parts = sorted((folder / 'parts').glob('*.rs'))
    if parts:
        inner = '\n'.join(f'    #[path = "{part.name}"]\n    pub mod {part.stem};' for part in parts)
        lines.append(f'\n#[allow(dead_code)]\n#[path = "{base}/parts"]\npub mod parts {{\n{inner}\n}}')
    return '\n'.join(lines) + '\n'


def write_modules(groups):
    for flavour in FLAVOURS:
        source = REPO / 'gallery' / flavour / 'src/components'
        top = source / 'mod.rs'
        modules = set(re.findall(r'^pub mod (\w+);', top.read_text(), re.M))
        for group in groups:
            kind = group['kind']
            if kind == 'components':
                name = module_of(group['slug'])
                modules.add(name)
                write(source / name / 'mod.rs', module_list(flavour, group))
                continue
            path = source / kind / 'mod.rs'
            text = path.read_text()
            for item in group['items']:
                module = module_of(item['name'])
                if re.search(rf'^pub mod {module};', text, re.M):
                    continue
                inside = f'{module}.rs' if kind == 'ui' else f'{module_of(group["slug"])}/{module}/mod.rs'
                target = f'../../../../../registry/{flavour}/{kind}/{inside}'
                text = text.rstrip('\n') + f'\n#[path = "{target}"]\npub mod {module};\n'
            write(path, text)
        lines = ''.join(f'pub mod {module};\n' for module in sorted(modules))
        write(top, lines)


def without_items(text, names, struct):
    """Drops the rows, the imports and the demos of the given items."""
    for name in names:
        module = module_of(name)
        text = re.sub(rf'    {struct} \{{\n(?:        (?!name:).*\n)*        name: "{name}",\n(?:        .*\n)*?    \}},\n', '', text)
        text = re.sub(rf'^use crate::components::\w+::{module}::\w+;\n', '', text, flags=re.M)
        text = re.sub(rf'^use crate::components::(?:blocks|templates)::{module}::\w+;\n', '', text, flags=re.M)
        text = re.sub(rf'\nfn {module}_view\(\) -> \w+ \{{\n(?:    .*\n)*\}}\n', '', text)
    return text


def with_row(text, row, marks, struct):
    """Puts a row after the last one of its group, or at the end of the table."""
    end = -1
    for match in re.finditer(rf'    {struct} \{{\n(?:        .*\n)*    \}},\n', text):
        if all(mark in match[0] for mark in marks):
            end = match.end()
    if end < 0:
        end = text.index('\n];') + 1
    return text[:end] + row + text[end:]


def demo_of(flavour, name):
    component = component_of(name)
    module = module_of(name)
    if flavour == 'leptos':
        return f'\nfn {module}_view() -> AnyView {{\n    view! {{ <{component} /> }}.into_any()\n}}\n'
    return f'\nfn {module}_view() -> Element {{\n    rsx! {{ {component} {{}} }}\n}}\n'


def with_import(text, line):
    start = text.index('use crate::components::')
    return text[:start] + line + text[start:]


def write_component_table(items, names):
    for flavour in FLAVOURS:
        path = REPO / 'gallery' / flavour / 'src/component_pages/table.rs'
        table = without_parts(path.read_text(), flavour)
        text = without_items(table, names, 'ComponentPage')
        for item in items:
            group = item['group']
            name = item['name']
            module = module_of(name)
            category = module_of(group['slug'])
            width = WIDTHS[item.get('width', 'wide')]
            row = (
                '    ComponentPage {\n'
                f'        category: "{group["slug"]}",\n'
                f'        category_name: "{group["name"]}",\n'
                f'        name: "{name}",\n'
                f'        title: {json.dumps(item["title"], ensure_ascii=False)},\n'
                f'        width: PreviewWidth::{width},\n'
                f'        demo: {module},\n'
                '    },\n'
            )
            text = with_row(text, row, [f'category: "{group["slug"]}",'], 'ComponentPage')
            text = with_import(text, f'use crate::components::{category}::{module}::{component_of(name)};\n')
            text = text.rstrip('\n') + '\n' + demo_of(flavour, name)
        write(path, with_parts(text, flavour, 'ComponentPage'))


def write_bundle_tables(items, names, groups):
    for flavour in FLAVOURS:
        folder = REPO / 'gallery' / flavour / 'src/bundle_pages'
        path = folder / 'table.rs'
        table = without_parts(path.read_text(), flavour)
        text = without_items(table, names, 'BundlePage')
        details_path = folder / 'details.rs'
        details = without_items(details_path.read_text(), names, 'BundleDetails')
        for item in items:
            group = item['group']
            kind, slug, name = group['kind'], group['slug'], item['name']
            module = module_of(name)
            row = (
                '    BundlePage {\n'
                f'        kind: "{kind}",\n        group: "{slug}",\n        name: "{name}",\n'
                f'        title: {json.dumps(item["title"], ensure_ascii=False)},\n        demo: {module},\n'
                '    },\n'
            )
            text = with_row(text, row, [f'kind: "{kind}",', f'group: "{slug}",'], 'BundlePage')
            text = with_import(text, f'use crate::components::{kind}::{module}::{component_of(name)};\n')
            text = text.rstrip('\n') + '\n' + demo_of(flavour, name)
            height = f'Some({item["preview_height"]})' if 'preview_height' in item else 'None'
            detail = (
                '    BundleDetails {\n'
                f'        name: "{name}",\n'
                f'        description: {json.dumps(item["description"], ensure_ascii=False)},\n'
                f'        preview_height: {height},\n    }},\n'
            )
            end = details.rindex('\n];') + 1
            details = details[:end] + detail + details[end:]
        for group in groups:
            row = (
                '    BundleGroup {\n'
                f'        kind: "{group["kind"]}",\n        slug: "{group["slug"]}",\n'
                f'        name: "{group["name"]}",\n    }},\n'
            )
            head = f'kind: "{group["kind"]}",\n        slug: "{group["slug"]}",'
            if head not in details:
                details = with_row(details, row, [f'kind: "{group["kind"]}",'], 'BundleGroup')
        write(path, with_parts(text, flavour, 'BundlePage'))
        write(details_path, details)


def main():
    groups = read_groups()
    problems = problems_of(groups)
    if problems:
        print('\n'.join(problems))
    if '--check-files' in sys.argv or problems:
        sys.exit(1 if problems else 0)
    items = [item for group in groups for item in group['items']]
    names = [item['name'] for item in items]
    components = [item for item in items if item['group']['kind'] == 'components']
    bundles = [item for item in items if item['group']['kind'] in BUNDLES]
    write_registry(items)
    write_parity(items)
    write_manifests(items)
    write_modules(groups)
    write_component_table(components, names)
    write_bundle_tables(bundles, names, [group for group in groups if group['kind'] in BUNDLES])
    changed = [
        str(REPO / 'gallery' / flavour / 'src' / file)
        for flavour in FLAVOURS
        for file in ('component_pages/table.rs', 'bundle_pages/table.rs', 'bundle_pages/details.rs')
    ]
    subprocess.run(['rustfmt', '--edition', '2024', '--config', 'skip_children=true', *changed], capture_output=True)
    print(f'{len(items)} native items in {len(groups)} groups')


main()
