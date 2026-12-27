// Writes the component pages of both galleries: one page per component the
// translator ported, at `/view/components/<category>/<name>`, as ndekoui's
// `app/view/components/[category]/[name]/page.tsx` serves them, and one per
// block or template, at `/view/<kind>/<group>/<name>`, as
// `app/view/[kind]/[group]/[name]/page.tsx` serves them.
//
//   node pages.mjs --upstream <ndekoui export> --repo <ndekoui-rs worktree>
//
// It reads ndekoui's catalogue (`app/components/_generated/catalog.ts`) for
// each component's title and its category's name, and
// `app/components/_catalog/preview-widths.ts` for the room its preview
// takes. A catalogue entry has a page once its Rust file exists in both
// flavours: `registry/<flavour>/components/<category>/<name>.rs`. For each
// flavour it writes, in catalogue order:
//   - `gallery/<flavour>/src/components/<category>/mod.rs`, which reads the
//     category's files from the registry, as `components/ui/mod.rs` reads
//     the parts;
//   - a `pub mod <category>;` line per category in
//     `gallery/<flavour>/src/components/mod.rs`, next to the lines already
//     there;
//   - `gallery/<flavour>/src/component_pages/table.rs`, the table of pages,
//     which `parts.py` cuts into the parts the browser loads.
// A block or template has a page once its folder exists in both flavours:
// `registry/<flavour>/<kind>/<group>/<name>/mod.rs`, in the order of
// `app/<kind>/_generated/index.ts`, which gives its title. For each flavour
// it writes `gallery/<flavour>/src/components/<kind>/mod.rs`, which reads
// each folder's `mod.rs` from the registry, a `pub mod <kind>;` line in
// `components/mod.rs`, and `gallery/<flavour>/src/bundle_pages/table.rs`.
// `gallery/<flavour>/src/bundle_pages/details.rs` holds what the pages that
// list them say: every group's name, and every entry's description and frame
// height, ported or not, so it only changes with ndekoui's index.
// Then it formats what it wrote: rustfmt, and dx fmt for Dioxus.
import { execFileSync } from 'node:child_process';
import crypto from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';

import { commentLines, rustString, snake } from './names.mjs';
import { ndekouiRequire, REPO, UPSTREAM } from './paths.mjs';

const require = ndekouiRequire;
const ts = require('typescript');

const FLAVOURS = ['leptos', 'dioxus'];

const WIDTHS = { compact: 'Compact', wide: 'Wide', full: 'Full' };

const DEFAULT_WIDTH = 'compact';

const CATALOG = 'app/components/_generated/catalog.ts';

const BUNDLE_INDEXES = {
  blocks: 'app/blocks/_generated/index.ts',
  templates: 'app/templates/_generated/index.ts',
};
const PREVIEW_WIDTHS = 'app/components/_catalog/preview-widths.ts';

const PARTS = path.join(import.meta.dirname, 'parts.py');

const PARTS_BUFFER = 64 * 1024 * 1024;

const TOOL_PATHS = [
  path.join(process.env.HOME, '.cache/ndekoui-rs-tools/bin'),
  path.join(process.env.HOME, '.cargo/bin'),
];

const FLAVOUR_TEXTS = {
  leptos: {
    framework: 'use leptos::prelude::*;',
    demoType: 'AnyView',
  },
  dioxus: {
    framework: 'use dioxus::prelude::*;',
    demoType: 'Element',
  },
};

function parseArguments(argv) {
  const options = {};
  for (let index = 0; index < argv.length; index += 2) {
    const key = argv[index].replace(/^--/, '');
    options[key] = argv[index + 1];
  }
  options.upstream ??= UPSTREAM;
  options.repo ??= REPO;
  return options;
}

function moduleName(text) {
  const underscored = text.replaceAll('-', '_');
  return snake(underscored);
}

function sourceOf(file) {
  const text = fs.readFileSync(file, 'utf8');
  return ts.createSourceFile(file, text, ts.ScriptTarget.Latest, true, ts.ScriptKind.TS);
}

function constantOf(source, name) {
  for (const statement of source.statements) {
    if (!ts.isVariableStatement(statement)) {
      continue;
    }
    for (const declaration of statement.declarationList.declarations) {
      const isNamed = ts.isIdentifier(declaration.name) && declaration.name.text === name;
      if (isNamed) {
        return declaration.initializer;
      }
    }
  }
  throw new Error(`${source.fileName} has no constant ${name}`);
}

function excerptOf(node) {
  const text = node.getText();
  return text.slice(0, 40);
}

function keyOf(name) {
  const isPlain = ts.isIdentifier(name) || ts.isStringLiteral(name);
  if (!isPlain) {
    throw new Error(`a computed key: ${excerptOf(name)}`);
  }
  return name.text;
}

function propertiesOf(object) {
  if (!ts.isObjectLiteralExpression(object)) {
    throw new Error(`not an object literal: ${excerptOf(object)}`);
  }
  const properties = new Map();
  for (const property of object.properties) {
    if (!ts.isPropertyAssignment(property)) {
      throw new Error(`not a plain property: ${excerptOf(property)}`);
    }
    const key = keyOf(property.name);
    properties.set(key, property.initializer);
  }
  return properties;
}

function textOf(properties, name) {
  const node = properties.get(name);
  const isText = node !== undefined && ts.isStringLiteralLike(node);
  if (!isText) {
    throw new Error(`no text ${name}`);
  }
  return node.text;
}

function textMapOf(object) {
  const texts = new Map();
  for (const [key, node] of propertiesOf(object)) {
    if (!ts.isStringLiteralLike(node)) {
      throw new Error(`${key} is not a text`);
    }
    texts.set(key, node.text);
  }
  return texts;
}

function catalogOf(upstream) {
  const file = path.join(upstream, CATALOG);
  const source = sourceOf(file);
  const list = constantOf(source, 'catalog');
  const categories = [];
  for (const element of list.elements) {
    const properties = propertiesOf(element);
    const entries = [];
    const entryList = properties.get('entries');
    for (const entryNode of entryList.elements) {
      const entry = propertiesOf(entryNode);
      const name = textOf(entry, 'name');
      const title = textOf(entry, 'title');
      entries.push({ name, title });
    }
    const slug = textOf(properties, 'slug');
    const name = textOf(properties, 'name');
    categories.push({ slug, name, entries });
  }
  return categories;
}

function widthsOf(upstream) {
  const file = path.join(upstream, PREVIEW_WIDTHS);
  const source = sourceOf(file);
  const categoryWidths = constantOf(source, 'CATEGORY_WIDTHS');
  const entryWidths = constantOf(source, 'ENTRY_WIDTHS');
  const byCategory = textMapOf(categoryWidths);
  const byEntry = textMapOf(entryWidths);
  return { byCategory, byEntry };
}

function widthOf(widths, category, name) {
  let width = DEFAULT_WIDTH;
  const categoryWidth = widths.byCategory.get(category);
  if (categoryWidth !== undefined) {
    width = categoryWidth;
  }
  const entryWidth = widths.byEntry.get(name);
  if (entryWidth !== undefined) {
    width = entryWidth;
  }
  const value = WIDTHS[width];
  if (value === undefined) {
    throw new Error(`${name}: unknown width ${width}`);
  }
  return value;
}

function registryFile(repo, flavour, category, name) {
  const fileName = `${moduleName(name)}.rs`;
  const folder = moduleName(category);
  return path.join(repo, 'registry', flavour, 'components', folder, fileName);
}

function componentOf(file, name) {
  const text = fs.readFileSync(file, 'utf8');
  const matches = [...text.matchAll(/^pub fn ([A-Z][A-Za-z0-9]*)\(/gm)];
  const names = matches.map((match) => match[1]);
  const named = folderComponentOf(name);
  if (names.includes(named)) {
    return named;
  }
  if (names.length !== 1) {
    throw new Error(`${file} should export one component, or ${named}`);
  }
  return names[0];
}

function portedComponent(repo, category, name) {
  const files = FLAVOURS.map((flavour) => registryFile(repo, flavour, category, name));
  const exists = files.every((file) => fs.existsSync(file));
  if (!exists) {
    return null;
  }
  const [leptosName, dioxusName] = files.map((file) => componentOf(file, name));
  if (leptosName !== dioxusName) {
    throw new Error(`${name} is ${leptosName} in Leptos and ${dioxusName} in Dioxus`);
  }
  return leptosName;
}

function pagesOf(upstream, repo) {
  const widths = widthsOf(upstream);
  const pages = [];
  for (const category of catalogOf(upstream)) {
    for (const entry of category.entries) {
      const component = portedComponent(repo, category.slug, entry.name);
      if (component === null) {
        continue;
      }
      pages.push({
        category: category.slug,
        categoryName: category.name,
        categoryModule: moduleName(category.slug),
        name: entry.name,
        module: moduleName(entry.name),
        title: entry.title,
        width: widthOf(widths, category.slug, entry.name),
        component,
      });
    }
  }
  return pages;
}

function partModulesOf(repo, flavour, categoryModule) {
  const folder = path.join(repo, 'registry', flavour, 'components', categoryModule, 'parts');
  const exists = fs.existsSync(folder);
  if (!exists) {
    return [];
  }
  const names = fs.readdirSync(folder);
  const rustNames = names.filter((name) => name.endsWith('.rs'));
  const modules = rustNames.map((name) => name.slice(0, -3));
  return modules.sort();
}

function partsModuleLines(flavour, categoryModule, partModules) {
  const hasParts = partModules.length > 0;
  if (!hasParts) {
    return [];
  }
  const folder = `../../../../../registry/${flavour}/components/${categoryModule}/parts`;
  const lines = [
    '',
    '#[allow(dead_code)]',
    `#[path = "${folder}"]`,
    'pub mod parts {',
  ];
  for (const partModule of partModules) {
    lines.push(`    #[path = "${partModule}.rs"]`);
    lines.push(`    pub mod ${partModule};`);
  }
  lines.push('}');
  return lines;
}

function categoryModuleText(flavour, categoryModule, pages, partModules) {
  const doc = [
    `The components of the \`${categoryModule}\` category, read from the registry`,
    'itself, so the gallery shows the very code that `cargo ndekoui add` copies',
    'into a project. The translator\'s `pages.mjs` writes this file.',
  ];
  const docText = doc.join(' ');
  const lines = [...commentLines('//!', docText), ''];
  for (const page of pages) {
    const file = `../../../../../registry/${flavour}/components/${categoryModule}/${page.module}.rs`;
    lines.push(`#[path = "${file}"]`);
    lines.push(`pub mod ${page.module};`);
  }
  const partLines = partsModuleLines(flavour, categoryModule, partModules);
  lines.push(...partLines);
  return `${lines.join('\n')}\n`;
}

function componentsModuleText(text, categoryModules) {
  const trimmed = text.trimEnd();
  const lines = trimmed.split('\n');
  const firstModule = lines.findIndex((line) => line.startsWith('pub mod '));
  if (firstModule === -1) {
    throw new Error('components/mod.rs has no module lines');
  }
  const header = lines.slice(0, firstModule);
  const moduleLines = lines.slice(firstModule);
  const names = new Set();
  for (const line of moduleLines) {
    const match = /^pub mod ([a-z0-9_]+);$/.exec(line);
    if (match === null) {
      throw new Error(`components/mod.rs has a line the generator does not know: ${line}`);
    }
    names.add(match[1]);
  }
  for (const name of categoryModules) {
    names.add(name);
  }
  const sorted = [...names];
  sorted.sort();
  const written = sorted.map((name) => `pub mod ${name};`);
  const allLines = [...header, ...written];
  return `${allLines.join('\n')}\n`;
}

function optionalNumberOf(properties, name) {
  const node = properties.get(name);
  if (node === undefined) {
    return null;
  }
  if (!ts.isNumericLiteral(node)) {
    throw new Error(`${name} is not a number`);
  }
  return Number(node.text);
}

function bundleIndexOf(upstream, kind) {
  const file = path.join(upstream, BUNDLE_INDEXES[kind]);
  const source = sourceOf(file);
  const list = constantOf(source, 'groups');
  const groups = [];
  const entries = [];
  for (const element of list.elements) {
    const properties = propertiesOf(element);
    const group = textOf(properties, 'slug');
    const groupName = textOf(properties, 'name');
    groups.push({ kind, slug: group, name: groupName });
    const entryList = properties.get('entries');
    for (const entryNode of entryList.elements) {
      const entry = propertiesOf(entryNode);
      const name = textOf(entry, 'name');
      const title = textOf(entry, 'title');
      const description = textOf(entry, 'description');
      const previewHeight = optionalNumberOf(entry, 'previewHeight');
      entries.push({ kind, group, name, title, description, previewHeight });
    }
  }
  return { groups, entries };
}

function defaultExportOf(file) {
  const source = sourceOf(file);
  for (const statement of source.statements) {
    const modifiers = ts.getModifiers(statement) ?? [];
    const kinds = modifiers.map((modifier) => modifier.kind);
    const isExported = kinds.includes(ts.SyntaxKind.ExportKeyword);
    const isDefault = kinds.includes(ts.SyntaxKind.DefaultKeyword);
    const isDefaultFunction = ts.isFunctionDeclaration(statement) && isExported && isDefault;
    if (isDefaultFunction) {
      return statement.name.text;
    }
    const isAssignment = ts.isExportAssignment(statement) && ts.isIdentifier(statement.expression);
    if (isAssignment) {
      return statement.expression.text;
    }
  }
  throw new Error(`${file} exports nothing by default`);
}

function bundleFile(repo, flavour, bundle) {
  const groupModule = moduleName(bundle.group);
  const folderModule = moduleName(bundle.name);
  return path.join(repo, 'registry', flavour, bundle.kind, groupModule, folderModule, 'mod.rs');
}

function folderComponentOf(name) {
  const words = name.split('-');
  const capitalized = words.map((word) => word.charAt(0).toUpperCase() + word.slice(1));
  return capitalized.join('');
}

function definesComponent(file, component) {
  const text = fs.readFileSync(file, 'utf8');
  const definition = new RegExp(`^pub fn ${component}\\(`, 'm');
  return definition.test(text);
}

function portedBundle(upstream, repo, bundle) {
  const files = FLAVOURS.map((flavour) => bundleFile(repo, flavour, bundle));
  const exists = files.every((file) => fs.existsSync(file));
  if (!exists) {
    return null;
  }
  const index = path.join(upstream, 'registry/ndeko', bundle.kind, bundle.group, bundle.name, 'index.tsx');
  const names = [defaultExportOf(index), folderComponentOf(bundle.name)];
  const component = names.find((name) => files.every((file) => definesComponent(file, name)));
  if (component === undefined) {
    throw new Error(`${files.join(', ')} have no component ${names.join(' or ')}`);
  }
  return component;
}

function bundlePagesOf(upstream, repo) {
  const pages = [];
  const modules = new Set();
  for (const kind of Object.keys(BUNDLE_INDEXES)) {
    const { entries } = bundleIndexOf(upstream, kind);
    for (const bundle of entries) {
      const component = portedBundle(upstream, repo, bundle);
      if (component === null) {
        continue;
      }
      const module = moduleName(bundle.name);
      const isRepeated = modules.has(module);
      if (isRepeated) {
        throw new Error(`two blocks or templates are named ${module}`);
      }
      modules.add(module);
      pages.push({ ...bundle, groupModule: moduleName(bundle.group), module, component });
    }
  }
  return pages;
}

function demoFunction(flavour, page) {
  const type = FLAVOUR_TEXTS[flavour].demoType;
  if (flavour === 'leptos') {
    return [
      `fn ${page.module}_view() -> ${type} {`,
      `    view! { <${page.component} /> }.into_any()`,
      '}',
    ].join('\n');
  }
  return [
    `fn ${page.module}_view() -> ${type} {`,
    '    rsx! {',
    `        ${page.component} {}`,
    '    }',
    '}',
  ].join('\n');
}

function pageRow(page) {
  return [
    '    ComponentPage {',
    `        category: ${rustString(page.category)},`,
    `        category_name: ${rustString(page.categoryName)},`,
    `        name: ${rustString(page.name)},`,
    `        title: ${rustString(page.title)},`,
    `        width: PreviewWidth::${page.width},`,
    `        demo: ${page.module},`,
    '    },',
  ].join('\n');
}

function tableText(flavour, pages) {
  const header = [
    '',
    FLAVOUR_TEXTS[flavour].framework,
    'use wasm_split_helpers::{SplitLoaderError, wasm_split};',
    '',
    'use super::ComponentPage;',
  ];
  const uses = pages.map((page) => `use crate::components::${page.categoryModule}::${page.module}::${page.component};`);
  const rows = pages.map(pageRow);
  const demos = pages.map((page) => demoFunction(flavour, page));
  const lines = [
    ...header,
    ...uses,
    'use crate::kit::PreviewWidth;',
    'use crate::lazy_demo::{Demo, lazy_demo};',
    '',
    '#[rustfmt::skip]',
    'pub const COMPONENT_PAGES: &[ComponentPage] = &[',
    ...rows,
    '];',
  ];
  const parts = [lines.join('\n'), ...demos];
  return `${parts.join('\n\n')}\n`;
}

function withParts(flavour, struct, table) {
  return execFileSync('python3', ['-I', PARTS, flavour, struct], {
    input: table,
    encoding: 'utf8',
    maxBuffer: PARTS_BUFFER,
  });
}

function bundleModuleText(flavour, kind, pages) {
  const doc = [
    `The ${kind} the translator ported, each read from its folder in the`,
    'registry, so the gallery shows the very code that `cargo ndekoui add`',
    'copies into a project. The translator\'s `pages.mjs` writes this file.',
  ];
  const docText = doc.join(' ');
  const lines = [...commentLines('//!', docText), ''];
  for (const page of pages) {
    const file = `../../../../../registry/${flavour}/${kind}/${page.groupModule}/${page.module}/mod.rs`;
    lines.push(`#[path = "${file}"]`);
    lines.push(`pub mod ${page.module};`);
  }
  return `${lines.join('\n')}\n`;
}

function bundleRow(page) {
  return [
    '    BundlePage {',
    `        kind: ${rustString(page.kind)},`,
    `        group: ${rustString(page.group)},`,
    `        name: ${rustString(page.name)},`,
    `        title: ${rustString(page.title)},`,
    `        demo: ${page.module},`,
    '    },',
  ].join('\n');
}

function bundleTableText(flavour, pages) {
  const header = [
    '',
  ];
  const hasPages = pages.length > 0;
  if (hasPages) {
    header.push(FLAVOUR_TEXTS[flavour].framework);
    header.push('use wasm_split_helpers::{SplitLoaderError, wasm_split};');
    header.push('');
  }
  header.push('use super::BundlePage;');
  if (hasPages) {
    header.push('use crate::lazy_demo::{Demo, lazy_demo};');
  }
  const uses = pages.map((page) => `use crate::components::${page.kind}::${page.module}::${page.component};`);
  const rows = pages.map(bundleRow);
  const demos = pages.map((page) => demoFunction(flavour, page));
  const lines = [
    ...header,
    ...uses,
    '',
    '#[rustfmt::skip]',
    'pub const BUNDLE_PAGES: &[BundlePage] = &[',
    ...rows,
    '];',
  ];
  const parts = [lines.join('\n'), ...demos];
  return `${parts.join('\n\n')}\n`;
}

function bundleGroupRow(group) {
  return [
    '    BundleGroup {',
    `        kind: ${rustString(group.kind)},`,
    `        slug: ${rustString(group.slug)},`,
    `        name: ${rustString(group.name)},`,
    '    },',
  ].join('\n');
}

function rustOption(value) {
  if (value === null) {
    return 'None';
  }
  return `Some(${value})`;
}

function bundleDetailsRow(entry) {
  return [
    '    BundleDetails {',
    `        name: ${rustString(entry.name)},`,
    `        description: ${rustString(entry.description)},`,
    `        preview_height: ${rustOption(entry.previewHeight)},`,
    '    },',
  ].join('\n');
}

function bundleDetailsText(upstream) {
  const kinds = Object.keys(BUNDLE_INDEXES);
  const indexes = kinds.map((kind) => bundleIndexOf(upstream, kind));
  const groups = indexes.flatMap((index) => index.groups);
  const entries = indexes.flatMap((index) => index.entries);
  const lines = [
    '',
    'use super::{BundleDetails, BundleGroup};',
    '',
    '#[rustfmt::skip]',
    'pub const BUNDLE_GROUPS: &[BundleGroup] = &[',
    ...groups.map(bundleGroupRow),
    '];',
    '',
    '#[rustfmt::skip]',
    'pub const BUNDLE_DETAILS: &[BundleDetails] = &[',
    ...entries.map(bundleDetailsRow),
    '];',
  ];
  return `${lines.join('\n')}\n`;
}

function byKind(pages) {
  const groups = new Map();
  for (const page of pages) {
    const group = groups.get(page.kind) ?? [];
    group.push(page);
    groups.set(page.kind, group);
  }
  return groups;
}

function format(file, flavour) {
  const toolPath = TOOL_PATHS.join(':');
  const environment = { ...process.env, PATH: `${toolPath}:${process.env.PATH}` };
  execFileSync('rustfmt', ['--edition', '2024', file], { env: environment });
  if (flavour === 'dioxus') {
    execFileSync('dx', ['fmt', '--file', file], { env: environment, stdio: 'ignore' });
  }
}

const FORMAT_CACHE = path.join(process.env.HOME, '.cache/ndekoui-rs-tools/pages-format-cache.json');

function readFormatCache() {
  if (!fs.existsSync(FORMAT_CACHE)) {
    return {};
  }
  return JSON.parse(fs.readFileSync(FORMAT_CACHE, 'utf8'));
}

const formatCache = readFormatCache();

function hashOf(text) {
  return crypto.createHash('sha256').update(text).digest('hex');
}

function isFormattedAlready(file, rawHash) {
  const entry = formatCache[file];
  if (entry === undefined || entry.raw !== rawHash) {
    return false;
  }
  if (!fs.existsSync(file)) {
    return false;
  }
  const currentHash = hashOf(fs.readFileSync(file, 'utf8'));
  return currentHash === entry.formatted;
}

function write(file, text, flavour) {
  const rawHash = hashOf(text);
  if (isFormattedAlready(file, rawHash)) {
    return;
  }
  fs.mkdirSync(path.dirname(file), { recursive: true });
  fs.writeFileSync(file, text);
  format(file, flavour);
  const formattedHash = hashOf(fs.readFileSync(file, 'utf8'));
  formatCache[file] = { raw: rawHash, formatted: formattedHash };
}

function byCategory(pages) {
  const groups = new Map();
  for (const page of pages) {
    const group = groups.get(page.categoryModule) ?? [];
    group.push(page);
    groups.set(page.categoryModule, group);
  }
  return groups;
}

function writeFlavour(repo, flavour, pages, bundlePages, bundleDetails) {
  const source = path.join(repo, 'gallery', flavour, 'src');
  const groups = byCategory(pages);
  for (const [categoryModule, group] of groups) {
    const file = path.join(source, 'components', categoryModule, 'mod.rs');
    const partModules = partModulesOf(repo, flavour, categoryModule);
    const text = categoryModuleText(flavour, categoryModule, group, partModules);
    write(file, text, flavour);
  }
  const kinds = byKind(bundlePages);
  for (const [kind, group] of kinds) {
    const file = path.join(source, 'components', kind, 'mod.rs');
    const text = bundleModuleText(flavour, kind, group);
    write(file, text, flavour);
  }
  const componentsFile = path.join(source, 'components', 'mod.rs');
  const componentsText = fs.readFileSync(componentsFile, 'utf8');
  const categoryModules = [...groups.keys()];
  const kindModules = [...kinds.keys()];
  const modules = [...categoryModules, ...kindModules];
  const newComponentsText = componentsModuleText(componentsText, modules);
  write(componentsFile, newComponentsText, flavour);
  const tableFile = path.join(source, 'component_pages', 'table.rs');
  const table = withParts(flavour, 'ComponentPage', tableText(flavour, pages));
  write(tableFile, table, flavour);
  const bundleTableFile = path.join(source, 'bundle_pages', 'table.rs');
  const bundleTable = withParts(flavour, 'BundlePage', bundleTableText(flavour, bundlePages));
  write(bundleTableFile, bundleTable, flavour);
  const bundleDetailsFile = path.join(source, 'bundle_pages', 'details.rs');
  write(bundleDetailsFile, bundleDetails, flavour);
}

function main() {
  const options = parseArguments(process.argv.slice(2));
  const repo = path.resolve(options.repo);
  const pages = pagesOf(options.upstream, repo);
  const bundlePages = bundlePagesOf(options.upstream, repo);
  const bundleDetails = bundleDetailsText(options.upstream);
  for (const flavour of FLAVOURS) {
    writeFlavour(repo, flavour, pages, bundlePages, bundleDetails);
  }
  fs.mkdirSync(path.dirname(FORMAT_CACHE), { recursive: true });
  fs.writeFileSync(FORMAT_CACHE, JSON.stringify(formatCache));
  const categories = byCategory(pages);
  const summary = `pages: ${pages.length} components in ${categories.size} categories, ${bundlePages.length} blocks and templates\n`;
  process.stdout.write(summary);
}

main();
