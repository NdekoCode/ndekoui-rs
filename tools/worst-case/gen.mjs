#!/usr/bin/env node
// Makes the worst-case pages of ndekoui demos from their own React source.
//
//   node gen.mjs [--ndekoui <checkout>] [--commit <sha>] [--translate <run.mjs>]
//                [--report <file.json>] <item> ...
//
// For each item it reads the demo at the commit, then writes one variant
// per case of cases.json: the same file with its visible texts, its count
// or its list swapped for hard data. React's side gets the variants as
// they are, under src/generated/, for build.sh. The translator turns the
// same variants into Leptos and Dioxus modules, under each gallery's
// src/worst_case/generated/. Each item's page, at /view/worst-case/<item>,
// shows its cases one under the other on all three sides.
//
// The translated original is also compared with the registry's committed
// file, so a variant that does not stand for the shipped port is reported.
// Everything this tool writes is build output: run it before build.sh and
// before a gallery build with the `worst-case` feature.
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import process from 'node:process';
import { execFileSync } from 'node:child_process';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const REPO = path.resolve(HERE, '../..');
const DEFAULT_NDEKOUI = '/Users/ndekocode/Documents/Labs/Business/ndekoui';
const DEFAULT_TRANSLATE = path.join(DEFAULT_NDEKOUI, '.local/rust/tools/translate/run.mjs');
const FLAVOURS = ['leptos', 'dioxus'];
const REACT_OUT = path.join(HERE, 'src/generated');
const PAGE_PREFIX = '/view/worst-case/';
const MAIN_CLASS = 'mx-auto flex w-full max-w-xl flex-col gap-10 px-4 py-10';
const TITLE_CLASS = 'text-lg font-semibold';
const SECTION_CLASS = 'flex flex-col items-start gap-3';
const LABEL_CLASS = 'text-muted-foreground text-xs';

function parseArguments(argv) {
  const options = { items: [] };
  for (let index = 0; index < argv.length; index += 1) {
    const argument = argv[index];
    const isOption = argument.startsWith('--');
    if (!isOption) {
      options.items.push(argument);
      continue;
    }
    const key = argument.slice(2);
    index += 1;
    options[key] = argv[index];
  }
  return options;
}

function pascal(text) {
  const words = text.split(/[^A-Za-z0-9]+/).filter(Boolean);
  const capitalised = words.map((word) => word[0].toUpperCase() + word.slice(1));
  return capitalised.join('');
}

function snake(text) {
  const lower = text.toLowerCase();
  return lower.replace(/[^a-z0-9]+/g, '_');
}

function quoted(text) {
  const escaped = text.replaceAll('\\', '\\\\').replaceAll("'", "\\'");
  return `'${escaped}'`;
}

function rustString(text) {
  return JSON.stringify(text);
}

function gitShow(ndekoui, commit, file) {
  const spec = `${commit}:${file}`;
  return execFileSync('git', ['-C', ndekoui, 'show', spec], { encoding: 'utf8', maxBuffer: 64 * 1024 * 1024 });
}

// --- Finding what a demo shows -------------------------------------------

function unwrapped(ts, node) {
  let current = node;
  const K = ts.SyntaxKind;
  const wrappers = [K.AsExpression, K.SatisfiesExpression, K.ParenthesizedExpression];
  while (current && wrappers.includes(current.kind)) {
    current = current.expression;
  }
  return current;
}

function isStringNode(ts, node) {
  const K = ts.SyntaxKind;
  const isString = node.kind === K.StringLiteral;
  const isTemplate = node.kind === K.NoSubstitutionTemplateLiteral;
  return isString || isTemplate;
}

function isNumberText(text) {
  return /^[\d.,\s]+$/.test(text);
}

// The places of a demo that a case swaps: texts, numbers and lists, each
// as a range of the source.
function swapPlaces(ts, source, file, table) {
  const K = ts.SyntaxKind;
  const tree = ts.createSourceFile(file, source, ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
  const places = { texts: [], numbers: [], lists: [], component: null };
  const textConstant = new RegExp(table.textConstants);
  const numberConstant = new RegExp(table.numberConstants);

  const addText = (start, end, kind) => {
    places.texts.push({ start, end, kind });
  };
  const addStringNode = (node) => {
    const start = node.getStart(tree);
    addText(start, node.end, 'string');
  };
  const addListFields = (array) => {
    for (const element of array.elements) {
      const row = unwrapped(ts, element);
      const isObject = row.kind === K.ObjectLiteralExpression;
      if (!isObject) {
        continue;
      }
      for (const property of row.properties) {
        const isAssignment = property.kind === K.PropertyAssignment;
        if (!isAssignment) {
          continue;
        }
        const fieldName = property.name.getText(tree);
        const isTextField = table.textFields.includes(fieldName);
        const value = unwrapped(ts, property.initializer);
        const isString = isStringNode(ts, value);
        const isSwapped = isTextField && isString;
        if (isSwapped) {
          addStringNode(value);
        }
      }
    }
  };
  const visitConstant = (declaration) => {
    const name = declaration.name.getText(tree);
    const value = unwrapped(ts, declaration.initializer);
    if (!value) {
      return;
    }
    const isString = isStringNode(ts, value);
    const isTextName = textConstant.test(name);
    const isTextConstant = isString && isTextName;
    if (isTextConstant) {
      addStringNode(value);
      return;
    }
    const isNumber = value.kind === K.NumericLiteral;
    const isNumberName = numberConstant.test(name);
    const isNumberConstant = isNumber && isNumberName;
    if (isNumberConstant) {
      places.numbers.push({ start: value.getStart(tree), end: value.end, kind: 'value' });
      return;
    }
    const isArray = value.kind === K.ArrayLiteralExpression;
    if (!isArray) {
      return;
    }
    const hasRows = value.elements.length > 0;
    const firstRow = unwrapped(ts, value.elements[0]);
    const isObjectList = hasRows && firstRow.kind === K.ObjectLiteralExpression;
    if (isObjectList) {
      addListFields(value);
      places.lists.push({ name, array: value });
      return;
    }
    const isStringList = hasRows && isStringNode(ts, firstRow);
    const isTextList = isStringList && isTextName;
    if (isTextList) {
      for (const element of value.elements) {
        addStringNode(unwrapped(ts, element));
      }
    }
  };
  const visit = (node) => {
    const isJsxText = node.kind === K.JsxText;
    if (isJsxText) {
      const raw = source.slice(node.pos, node.end);
      const core = raw.trim();
      const hasText = core.length > 0;
      if (hasText) {
        const leading = raw.length - raw.trimStart().length;
        const start = node.pos + leading;
        const end = start + core.length;
        if (isNumberText(core)) {
          places.numbers.push({ start, end, kind: 'text' });
        } else {
          addText(start, end, 'jsx');
        }
      }
    }
    const isAttribute = node.kind === K.JsxAttribute;
    if (isAttribute) {
      const name = node.name.getText(tree);
      const isTextProp = table.textProps.includes(name);
      const initializer = node.initializer;
      const isStringValue = initializer !== undefined && initializer.kind === K.StringLiteral;
      const isSwapped = isTextProp && isStringValue;
      if (isSwapped) {
        addStringNode(initializer);
      }
    }
    const isModuleStatement = node.kind === K.VariableStatement && node.parent.kind === K.SourceFile;
    if (isModuleStatement) {
      for (const declaration of node.declarationList.declarations) {
        visitConstant(declaration);
      }
    }
    const isFunction = node.kind === K.FunctionDeclaration;
    if (isFunction) {
      const modifiers = node.modifiers ?? [];
      const kinds = modifiers.map((modifier) => modifier.kind);
      const isExported = kinds.includes(K.ExportKeyword);
      const isDefault = kinds.includes(K.DefaultKeyword);
      const isComponent = isExported && isDefault && node.name !== undefined;
      if (isComponent) {
        places.component = { start: node.name.getStart(tree), end: node.name.end, name: node.name.text };
      }
    }
    ts.forEachChild(node, visit);
  };
  visit(tree);
  return { places, tree };
}

// --- Writing the variants -------------------------------------------------

function applyEdits(source, edits) {
  const ordered = [...edits].sort((first, second) => second.start - first.start);
  let text = source;
  let floor = Infinity;
  for (const edit of ordered) {
    const overlaps = edit.end > floor;
    if (overlaps) {
      throw new Error(`overlapping edits at ${edit.start}`);
    }
    text = text.slice(0, edit.start) + edit.text + text.slice(edit.end);
    floor = edit.start;
  }
  return text;
}

function textEdits(places, value) {
  const edits = [];
  for (const place of places.texts) {
    const isJsx = place.kind === 'jsx';
    const isEmpty = value.length === 0;
    let text = quoted(value);
    if (isJsx) {
      text = value;
    }
    // An element left with no child at all has no Leptos children to
    // build, so an empty text stays as an empty expression.
    const isEmptyJsx = isJsx && isEmpty;
    if (isEmptyJsx) {
      text = "{''}";
    }
    edits.push({ start: place.start, end: place.end, text });
  }
  return edits;
}

function numberEdits(places, numberCase) {
  const edits = [];
  for (const place of places.numbers) {
    let text = numberCase.text;
    const isValue = place.kind === 'value';
    if (isValue) {
      text = String(numberCase.value);
    }
    edits.push({ start: place.start, end: place.end, text });
  }
  return edits;
}

function listEdits(source, tree, places, rows) {
  const edits = [];
  for (const list of places.lists) {
    const elements = list.array.elements.map((element) => source.slice(element.getStart(tree), element.end));
    const repeated = [];
    for (let index = 0; index < rows; index += 1) {
      const element = elements[index % elements.length];
      repeated.push(element);
    }
    const body = repeated.join(',\n  ');
    let text = '[]';
    const hasRows = repeated.length > 0;
    if (hasRows) {
      text = `[\n  ${body},\n]`;
    }
    edits.push({ start: list.array.getStart(tree), end: list.array.end, text });
  }
  return edits;
}

function assertJsxSafe(value) {
  const isUnsafe = /[{}<>]/.test(value);
  if (isUnsafe) {
    throw new Error(`case text ${value} cannot sit in JSX text`);
  }
}

// The variants of one demo: its cases that apply, each with its source.
function variantsOf(ts, source, file, table) {
  const { places, tree } = swapPlaces(ts, source, file, table);
  if (!places.component) {
    return { variants: [], places, reason: 'no default-exported function component' };
  }
  const variants = [];
  const rename = (key) => {
    const name = places.component.name + pascal(key);
    return { name, edit: { start: places.component.start, end: places.component.end, text: name } };
  };
  const hasTexts = places.texts.length > 0;
  if (hasTexts) {
    for (const textCase of table.textCases) {
      assertJsxSafe(textCase.text);
      const renamed = rename(textCase.key);
      const edits = [...textEdits(places, textCase.text), renamed.edit];
      variants.push({ ...textCase, component: renamed.name, source: applyEdits(source, edits) });
    }
  }
  const hasNumbers = places.numbers.length > 0;
  if (hasNumbers) {
    const numberCase = table.numberCase;
    const renamed = rename(numberCase.key);
    const edits = [...numberEdits(places, numberCase), renamed.edit];
    variants.push({ ...numberCase, component: renamed.name, source: applyEdits(source, edits) });
  }
  const hasLists = places.lists.length > 0;
  if (hasLists) {
    for (const listCase of table.listCases) {
      const renamed = rename(listCase.key);
      const edits = [...listEdits(source, tree, places, listCase.rows), renamed.edit];
      variants.push({ ...listCase, component: renamed.name, source: applyEdits(source, edits) });
    }
  }
  let reason = null;
  const isEmpty = variants.length === 0;
  if (isEmpty) {
    reason = 'no visible text, number or list to swap';
  }
  return { variants, places, reason };
}

// --- Translating them -----------------------------------------------------

// Lint and rustfmt passes over a committed port reorder its imports, drop
// a one-class `cn` call and reword an `allow` reason; none of them changes
// what the demo renders.
const USE_STATEMENT = /^(pub )?use [^;]*;/gm;
const SINGLE_CN = /\bcn\(&\[&([^\[\]]*?)\]\)/g;
const CN_IMPORT = /^usendekoui_(leptos|dioxus)::cn;$/;
const ALLOW_ATTRIBUTE = /#\[allow\([^\]]*\)\]/g;

function shapeOf(code) {
  let text = code.replaceAll("&'static ", '&');
  text = text.replace(ALLOW_ATTRIBUTE, '');
  text = text.replace(/\s+/g, '');
  text = text.replace(/,([}\])])/g, '$1');
  text = text.replace(/\b([a-z_][a-z0-9_]*):\1,/g, '$1,');
  text = text.replace(/\b([a-z_][a-z0-9_]*):\1}/g, '$1}');
  text = text.replace(SINGLE_CN, '$1');
  return text;
}

function normalisedRust(code) {
  const imports = code.match(USE_STATEMENT) ?? [];
  const shapes = imports.map(shapeOf);
  const kept = shapes.filter((statement) => !CN_IMPORT.test(statement));
  kept.sort();
  const body = code.replace(USE_STATEMENT, '');
  return kept.join('') + shapeOf(body);
}

function translateAll(options, upstream, relatives) {
  const out = path.join(upstream, 'out');
  const icons = path.join(REPO, 'crates/leptos/src/icons/generated.rs');
  const listFile = path.join(upstream, 'files.txt');
  fs.writeFileSync(listFile, relatives.join('\n'));
  const report = path.join(upstream, 'report.json');
  const argumentsList = [options.translate, '--upstream', upstream, '--icons', icons, '--out', out, '--report', report, '--list', listFile];
  execFileSync('node', argumentsList, { encoding: 'utf8', stdio: ['ignore', 'ignore', 'inherit'] });
  const entries = JSON.parse(fs.readFileSync(report, 'utf8'));
  const byFile = new Map(entries.map((entry) => [entry.file, entry]));
  return { out, byFile };
}

function rustOutputOf(out, flavour, relative) {
  const parts = relative.split('/');
  const category = snake(parts[3]);
  const stem = snake(path.basename(parts[4], '.tsx'));
  return path.join(out, flavour, 'components', category, `${stem}.rs`);
}

// A variant's module sits in the gallery's generated folder, so its parts
// are the registry's, through the gallery's `components` module.
function galleryModuleOf(code, category) {
  const partsPath = `crate::components::${snake(category)}::parts::`;
  return code.replaceAll('super::parts::', partsPath);
}

// --- The pages ------------------------------------------------------------

function reactPage(item, variants) {
  const lines = [];
  const pageName = `${pascal(item)}Cases`;
  for (const variant of variants) {
    lines.push(`import ${variant.component} from './${item}/${variant.key}';`);
  }
  lines.push('');
  lines.push(`export function ${pageName}() {`);
  lines.push('  return (');
  lines.push(`    <main className='${MAIN_CLASS}'>`);
  lines.push(`      <h1 className='${TITLE_CLASS}'>${item}, worst cases</h1>`);
  for (const variant of variants) {
    let direction = '';
    if (variant.dir) {
      direction = ` dir='${variant.dir}'`;
    }
    lines.push(`      <section className='${SECTION_CLASS}'${direction} data-case='${variant.key}'>`);
    lines.push(`        <h2 className='${LABEL_CLASS}'>${variant.title}</h2>`);
    lines.push(`        <${variant.component} />`);
    lines.push('      </section>');
  }
  lines.push('    </main>');
  lines.push('  );');
  lines.push('}');
  return { pageName, code: lines.join('\n') };
}

function reactIndex(pages) {
  const lines = ["import type { ComponentType } from 'react';"];
  for (const page of pages) {
    lines.push(`import { ${page.pageName} } from './${page.item}';`);
  }
  lines.push('');
  lines.push('export const GENERATED_PAGES: Record<string, ComponentType> = {');
  for (const page of pages) {
    lines.push(`  '${PAGE_PREFIX}${page.item}': ${page.pageName},`);
  }
  lines.push('};');
  return `${lines.join('\n')}\n`;
}

function leptosPage(item, variants) {
  const pageName = `${pascal(item)}Cases`;
  const lines = [];
  lines.push(`#[component]`);
  lines.push(`pub fn ${pageName}() -> impl IntoView {`);
  lines.push('    view! {');
  lines.push(`        <main class=${rustString(MAIN_CLASS)}>`);
  lines.push(`            <h1 class=${rustString(TITLE_CLASS)}>${rustString(`${item}, worst cases`)}</h1>`);
  for (const variant of variants) {
    let direction = '';
    if (variant.dir) {
      direction = ` dir=${rustString(variant.dir)}`;
    }
    lines.push(`            <section class=${rustString(SECTION_CLASS)}${direction} data-case=${rustString(variant.key)}>`);
    lines.push(`                <h2 class=${rustString(LABEL_CLASS)}>${rustString(variant.title)}</h2>`);
    lines.push(`                <${variant.component} />`);
    lines.push('            </section>');
  }
  lines.push('        </main>');
  lines.push('    }');
  lines.push('}');
  return { pageName, code: lines.join('\n') };
}

function dioxusPage(item, variants) {
  const pageName = `${pascal(item)}Cases`;
  const lines = [];
  lines.push(`#[component]`);
  lines.push(`pub fn ${pageName}() -> Element {`);
  lines.push('    rsx! {');
  lines.push('        main {');
  lines.push(`            class: ${rustString(MAIN_CLASS)},`);
  lines.push(`            h1 { class: ${rustString(TITLE_CLASS)}, ${rustString(`${item}, worst cases`)} }`);
  for (const variant of variants) {
    lines.push('            section {');
    lines.push(`                class: ${rustString(SECTION_CLASS)},`);
    if (variant.dir) {
      lines.push(`                dir: ${rustString(variant.dir)},`);
    }
    lines.push(`                "data-case": ${rustString(variant.key)},`);
    lines.push(`                h2 { class: ${rustString(LABEL_CLASS)}, ${rustString(variant.title)} }`);
    lines.push(`                ${variant.component} {}`);
    lines.push('            }');
  }
  lines.push('        }');
  lines.push('    }');
  lines.push('}');
  return { pageName, code: lines.join('\n') };
}

function rustIndex(flavour, pages) {
  const isLeptos = flavour === 'leptos';
  const lines = [];
  lines.push('//! Written by tools/worst-case/gen.mjs: the worst-case pages made from');
  lines.push('//! ndekoui demos, with their variants as modules. Do not edit.');
  lines.push('#![allow(dead_code, unused_imports, clippy::all)]');
  lines.push('');
  if (isLeptos) {
    lines.push('use leptos::prelude::*;');
  } else {
    lines.push('use dioxus::prelude::*;');
  }
  lines.push('');
  for (const page of pages) {
    for (const module of page.modules) {
      lines.push(`mod ${module};`);
    }
  }
  lines.push('');
  for (const page of pages) {
    for (const variant of page.variants) {
      const module = snake(`${page.item}-${variant.key}`);
      lines.push(`use self::${module}::${variant.component};`);
    }
  }
  lines.push('');
  if (isLeptos) {
    lines.push('/// The generated page called `name`, if there is one.');
    lines.push('/// Each page is built in a function of its own: one match arm per page');
    lines.push('/// inlined in a debug build overflows the wasm stack past about 80 pages.');
    lines.push('pub fn page_at(name: &str) -> Option<AnyView> {');
    lines.push('    let build: fn() -> AnyView = match name {');
    for (const page of pages) {
      lines.push(`        ${rustString(page.item)} => || view! { <${page.pageName} /> }.into_any(),`);
    }
    lines.push('        _ => return None,');
    lines.push('    };');
    lines.push('    Some(build())');
    lines.push('}');
  } else {
    lines.push('/// The generated page called `name`, if there is one.');
    lines.push('/// Each page is built in a function of its own, as in the Leptos gallery.');
    lines.push('pub fn page_at(name: &str) -> Option<Element> {');
    lines.push('    let build: fn() -> Element = match name {');
    for (const page of pages) {
      lines.push(`        ${rustString(page.item)} => || rsx! { ${page.pageName} {} },`);
    }
    lines.push('        _ => return None,');
    lines.push('    };');
    lines.push('    Some(build())');
    lines.push('}');
  }
  for (const page of pages) {
    lines.push('');
    lines.push(page.code[flavour]);
  }
  return `${lines.join('\n')}\n`;
}

// --- The run --------------------------------------------------------------

function main() {
  const options = parseArguments(process.argv.slice(2));
  options.ndekoui ??= DEFAULT_NDEKOUI;
  options.translate ??= DEFAULT_TRANSLATE;
  const parity = JSON.parse(fs.readFileSync(path.join(REPO, 'parity.json'), 'utf8'));
  options.commit ??= parity.upstream.commit;
  const require = createRequire(path.join(options.ndekoui, 'package.json'));
  const ts = require('typescript');
  const table = JSON.parse(fs.readFileSync(path.join(HERE, 'cases.json'), 'utf8'));
  const registry = JSON.parse(gitShow(options.ndekoui, options.commit, 'registry.json'));
  const itemsByName = new Map(registry.items.map((item) => [item.name, item]));

  const upstream = fs.mkdtempSync(path.join(os.tmpdir(), 'worst-case-gen-'));
  const archive = execFileSync('git', ['-C', options.ndekoui, 'archive', options.commit, 'registry/ndeko'], { maxBuffer: 256 * 1024 * 1024 });
  execFileSync('tar', ['-x', '-C', upstream], { input: archive });

  const results = [];
  const fakeItems = [];
  const relatives = [];
  for (const name of options.items) {
    const item = itemsByName.get(name);
    if (!item) {
      results.push({ item: name, status: 'skipped', reason: 'not in the registry' });
      continue;
    }
    const isSingleFile = item.files.length === 1;
    const file = item.files[0].path;
    const isDemo = file.startsWith('registry/ndeko/components/');
    const isUsable = isSingleFile && isDemo;
    if (!isUsable) {
      results.push({ item: name, status: 'skipped', reason: 'not a one-file demo of registry/ndeko/components' });
      continue;
    }
    const source = gitShow(options.ndekoui, options.commit, file);
    const { variants, places, reason } = variantsOf(ts, source, file, table);
    const category = file.split('/')[3];
    const result = { item: name, file, category, variants, places: { texts: places.texts.length, numbers: places.numbers.length, lists: places.lists.length }, reason };
    results.push(result);
    fakeItems.push(item);
    relatives.push(file);
    for (const variant of variants) {
      const relative = file.replace(/\.tsx$/, `-${variant.key}.tsx`);
      variant.relative = relative;
      fs.writeFileSync(path.join(upstream, relative), variant.source);
      fakeItems.push({ ...item, files: [{ ...item.files[0], path: relative }] });
      relatives.push(relative);
    }
  }
  fs.writeFileSync(path.join(upstream, 'registry.json'), JSON.stringify({ items: fakeItems }));
  const { out, byFile } = translateAll(options, upstream, relatives);

  fs.rmSync(REACT_OUT, { recursive: true, force: true });
  fs.mkdirSync(REACT_OUT, { recursive: true });
  const pages = [];
  for (const result of results) {
    const hasVariants = result.variants !== undefined && result.variants.length > 0;
    if (!hasVariants) {
      continue;
    }
    const original = byFile.get(result.file);
    result.sameAsRegistry = {};
    for (const flavour of FLAVOURS) {
      const translated = original?.status === 'translated';
      if (!translated) {
        result.sameAsRegistry[flavour] = `original not translated: ${original?.reason}`;
        continue;
      }
      const freshPath = rustOutputOf(out, flavour, result.file);
      const inRegistry = path.relative(path.join(out, flavour), freshPath);
      const committedPath = path.join(REPO, 'registry', flavour, inRegistry);
      let committed = '';
      const isCommitted = fs.existsSync(committedPath);
      if (isCommitted) {
        committed = fs.readFileSync(committedPath, 'utf8');
      }
      const fresh = fs.readFileSync(freshPath, 'utf8');
      const committedShape = normalisedRust(committed);
      const freshShape = normalisedRust(fresh);
      result.sameAsRegistry[flavour] = committedShape === freshShape;
    }
    result.untranslated = [];
    const translatedVariants = [];
    for (const variant of result.variants) {
      const entry = byFile.get(variant.relative);
      const isTranslated = entry?.status === 'translated';
      if (isTranslated) {
        translatedVariants.push(variant);
        continue;
      }
      result.untranslated.push({ case: variant.key, reason: entry?.reason });
    }
    result.variants = translatedVariants;
    const hasNone = translatedVariants.length === 0;
    if (hasNone) {
      result.status = 'skipped';
      result.reason = 'translator: no case translated';
      continue;
    }
    result.status = 'generated';
    const folder = path.join(REACT_OUT, result.item);
    fs.mkdirSync(folder, { recursive: true });
    for (const variant of result.variants) {
      fs.writeFileSync(path.join(folder, `${variant.key}.tsx`), variant.source);
    }
    const react = reactPage(result.item, result.variants);
    fs.writeFileSync(path.join(REACT_OUT, `${result.item}.tsx`), `${react.code}\n`);
    const leptos = leptosPage(result.item, result.variants);
    const dioxus = dioxusPage(result.item, result.variants);
    const modules = result.variants.map((variant) => snake(`${result.item}-${variant.key}`));
    pages.push({ item: result.item, pageName: react.pageName, modules, variants: result.variants, category: result.category, code: { leptos: leptos.code, dioxus: dioxus.code } });
  }
  fs.writeFileSync(path.join(REACT_OUT, 'pages.tsx'), reactIndex(pages));

  for (const flavour of FLAVOURS) {
    const folder = path.join(REPO, 'gallery', flavour, 'src/worst_case/generated');
    fs.rmSync(folder, { recursive: true, force: true });
    fs.mkdirSync(folder, { recursive: true });
    for (const page of pages) {
      for (const variant of page.variants) {
        const code = fs.readFileSync(rustOutputOf(out, flavour, variant.relative), 'utf8');
        const module = snake(`${page.item}-${variant.key}`);
        fs.writeFileSync(path.join(folder, `${module}.rs`), galleryModuleOf(code, page.category));
      }
    }
    fs.writeFileSync(path.join(folder, 'mod.rs'), rustIndex(flavour, pages));
  }
  fs.rmSync(upstream, { recursive: true, force: true });

  const summary = results.map((result) => {
    const keys = (result.variants ?? []).map((variant) => variant.key);
    return { item: result.item, status: result.status, reason: result.reason, cases: keys, untranslated: result.untranslated, places: result.places, sameAsRegistry: result.sameAsRegistry };
  });
  if (options.report) {
    fs.writeFileSync(options.report, `${JSON.stringify(summary, null, 1)}\n`);
  }
  for (const entry of summary) {
    const same = JSON.stringify(entry.sameAsRegistry ?? {});
    const untranslated = JSON.stringify(entry.untranslated ?? []);
    console.log(`${entry.item}: ${entry.status ?? 'skipped'} [${entry.cases.join(' ')}] ${entry.reason ?? ''} same-as-registry ${same} untranslated ${untranslated}`);
  }
}

main();
