// Runs the translator over ndekoui's components, blocks and templates.
//
//   node run.mjs --upstream <ndekoui checkout> --icons <crates/leptos/src/icons/generated.rs>
//                [--out <folder>] [--report <file.json>] [--list <file>] [file ...]
//
// Without files, it reads every `.tsx` file of `registry/ndeko/components`,
// `registry/ndeko/blocks` and `registry/ndeko/templates`. Each translated
// file lands at `<out>/<flavour>/components/<category>/<name>.rs`. It
// prints, per folder: the files, those whose imports are all in the table
// (portable now), those translated, and the reasons of the others, then how
// many files each missing module would unlock, alone or with others.
import fs from 'node:fs';
import path from 'node:path';

import { ICONS, UPSTREAM } from './paths.mjs';
import { Skip, translateFile } from './translate.mjs';
import { snake } from './names.mjs';
import { MODULES, REACT_EXPORTS } from './table.mjs';

const FOLDERS = ['components', 'blocks', 'templates'];
// A category's shared parts: `registry/ndeko/components/<category>/_parts/`,
// the category's `parts` module in Rust.
const PARTS_FOLDER = '_parts';
const PARTS_MODULE = 'parts';
const PART_EXTENSIONS = ['.tsx', '.ts'];
const FLAVOURS = ['leptos', 'dioxus'];

function parseArguments(argv) {
  const options = { files: [] };
  for (let index = 0; index < argv.length; index++) {
    const argument = argv[index];
    const isOption = argument.startsWith('--');
    if (!isOption) {
      options.files.push(argument);
      continue;
    }
    const key = argument.slice(2);
    index += 1;
    options[key] = argv[index];
  }
  return options;
}

/** Every `.tsx` file under `folder`, relative to the checkout. */
function scripts(root, folder) {
  const found = [];
  const walk = (relative) => {
    const entries = fs.readdirSync(path.join(root, relative), { withFileTypes: true });
    for (const entry of entries) {
      const child = path.join(relative, entry.name);
      if (entry.isDirectory()) {
        walk(child);
        continue;
      }
      const isScript = entry.name.endsWith('.tsx');
      const isPart = relative.split(path.sep).includes(PARTS_FOLDER);
      if (isScript && !isPart) {
        found.push(child);
      }
    }
  };
  walk(folder);
  return found.sort();
}

function iconNames(file) {
  const text = fs.readFileSync(file, 'utf8');
  const names = new Set();
  for (const match of text.matchAll(/^pub fn ([A-Za-z0-9]+)\(props: IconProps\)/gm)) {
    names.add(match[1]);
  }
  return names;
}

/** The registry items of ndekoui, by the path of each of their files. */
function registryItems(root) {
  const registry = JSON.parse(fs.readFileSync(path.join(root, 'registry.json'), 'utf8'));
  const byFile = new Map();
  for (const item of registry.items) {
    for (const file of item.files ?? []) {
      byFile.set(file.path, item);
    }
  }
  return byFile;
}

/** `registry/ndeko/components/badge/badge-01.tsx` is
 * `components/badge/badge_01.rs`, as under `registry/<flavour>/`. */
function outputPath(relative) {
  const parts = relative.split('/').slice(2);
  const fileName = parts.pop();
  const stem = fileName.replace(/\.tsx$/, '');
  const folders = parts.map((part) => snake(part.replaceAll('-', '_')));
  return path.join(...folders, `${snake(stem.replaceAll('-', '_'))}.rs`);
}

function folderOf(relative) {
  return relative.split('/')[2];
}

/** A reason without its names, to count alike reasons together. */
function reasonKind(reason) {
  const isNeeds = reason.startsWith('needs ');
  if (isNeeds) {
    return 'needs parts or hooks not ported yet';
  }
  const withoutCode = reason.replace(/`[^`]*`/g, 'X');
  const withoutNames = withoutCode.replace(/\b[a-z_]*[A-Z][A-Za-z0-9_]*\b/g, 'X');
  return withoutNames.replace(/'[^']*'/g, 'X');
}

/** The modules a file imports, with the names it takes from each. */
function importsOf(source) {
  const imports = [];
  for (const match of source.matchAll(/^import\s+(type\s+)?([\s\S]*?)\s+from\s+'([^']+)';/gm)) {
    const isTypeOnly = match[1] !== undefined;
    const clause = match[2].replace(/[{}]/g, ' ');
    const words = clause.split(/[\s,]+/);
    const names = words.filter(Boolean);
    imports.push({ module: match[3], names, isTypeOnly });
  }
  for (const match of source.matchAll(/^import\s+'([^']+)';/gm)) {
    imports.push({ module: match[1], names: [], isTypeOnly: false });
  }
  return imports;
}

/** A hook or a function React exports, such as `useState` or `memo`: not
 * a type, nor the `type` keyword of `import { type ReactNode }`. */
function isReactValue(name) {
  const isLowerCase = /^use[A-Z]|^[a-z]/.test(name);
  return isLowerCase && name !== 'type';
}

/** The survey's class of one import. */
function importClass(entry) {
  const { module, names } = entry;
  if (MODULES[module] !== undefined) {
    return 'ported parts';
  }
  if (module === 'react') {
    const values = names.filter(isReactValue);
    const isStateOnly = values.every((name) => REACT_EXPORTS.has(name));
    if (isStateOnly) {
      return 'react useState/useId';
    }
    return 'react, other hooks';
  }
  if (module.startsWith('@/registry/ndeko/ui/')) {
    return 'ui parts not ported';
  }
  if (module.startsWith('@base-ui/')) {
    return 'base-ui directly';
  }
  const isMotion = module === 'motion' || module.startsWith('motion/');
  if (isMotion) {
    return 'motion';
  }
  const isNdekoui = /^@\/(registry\/ndeko\/(lib|hooks)\/|components\/|lib\/|hooks\/)/.test(module);
  if (isNdekoui) {
    return 'ndekoui lib, hooks, core not ported';
  }
  const isLocal = /^\.|^@\/registry\/ndeko\/(components|blocks|templates)\//.test(module);
  if (isLocal) {
    return 'local parts of the item';
  }
  return 'other packages';
}

/** The classes of a file's imports, type-only imports left out. */
function classesOf(source) {
  const classes = new Set();
  for (const entry of importsOf(source)) {
    if (entry.isTypeOnly) {
      continue;
    }
    classes.add(importClass(entry));
  }
  return classes;
}

const PORTABLE_CLASSES = new Set(['ported parts', 'react useState/useId']);

/** Whether a file's imports are all ported parts, or React's state. */
function isPortable(classes) {
  for (const name of classes) {
    if (!PORTABLE_CLASSES.has(name)) {
      return false;
    }
  }
  return true;
}

function translateOne(root, relative, items, icons) {
  const source = fs.readFileSync(path.join(root, relative), 'utf8');
  const item = items.get(relative);
  const description = item?.description;
  const classes = classesOf(source);
  const portable = isPortable(classes);
  const isSingleFileItem = item !== undefined && item.files.length === 1;
  const facts = { classes, portable, isSingleFileItem };
  let parts = [];
  try {
    parts = partFiles(root, relative, source);
  } catch (error) {
    if (error instanceof Skip) {
      return { status: 'skipped', reason: error.reason, missing: error.missing, ...facts };
    }
    throw error;
  }
  const result = translateFlavours(source, relative, item, description, icons, parts);
  return { ...result, ...facts, parts };
}

/** The category folder of a component file: `registry/ndeko/components/notification`. */
function categoryFolderOf(relative) {
  const parts = relative.split('/');
  const isComponent = parts.length === 5 && parts[2] === 'components';
  if (!isComponent) {
    return null;
  }
  return parts.slice(0, 4).join('/');
}

/** The stem of the part a specifier names from a file of the category, or
 * null: `collapse` for `./_parts/collapse`, or for
 * `@/registry/ndeko/components/<category>/_parts/collapse`. */
function partStemOf(categoryFolder, specifier) {
  const prefixes = [`./${PARTS_FOLDER}/`, `@/${categoryFolder}/${PARTS_FOLDER}/`];
  for (const prefix of prefixes) {
    const isPart = specifier.startsWith(prefix);
    if (!isPart) {
      continue;
    }
    const stem = specifier.slice(prefix.length);
    const isFlat = /^[a-z0-9-]+$/.test(stem);
    if (isFlat) {
      return stem;
    }
  }
  return null;
}

/** The stem a part names another part by: `swap` for `./swap`. */
function siblingStemOf(specifier) {
  const match = specifier.match(/^\.\/([a-z0-9-]+)$/);
  return match?.[1] ?? null;
}

/** A part of the category, read: its file, stem, module and source. */
function readPart(root, categoryFolder, stem) {
  for (const extension of PART_EXTENSIONS) {
    const file = `${categoryFolder}/${PARTS_FOLDER}/${stem}${extension}`;
    const full = path.join(root, file);
    const exists = fs.existsSync(full);
    if (!exists) {
      continue;
    }
    const source = fs.readFileSync(full, 'utf8');
    const module = snake(stem.replaceAll('-', '_'));
    return { file, stem, module, source };
  }
  throw new Skip(`needs ${PARTS_FOLDER}/${stem}, which has no file`, [`${PARTS_FOLDER}/${stem}`]);
}

/** The specifiers by which a file of the category names the part `stem`:
 * `./_parts/collapse` from a component, `./collapse` from another part. */
function specifiersOfPart(categoryFolder, source, stem, isPart) {
  const specifiers = [];
  for (const entry of importsOf(source)) {
    let named = partStemOf(categoryFolder, entry.module);
    const sibling = siblingStemOf(entry.module);
    const namesSibling = isPart && sibling !== null;
    if (namesSibling) {
      named = sibling;
    }
    const namesPart = named === stem;
    if (namesPart) {
      specifiers.push(entry.module);
    }
  }
  return specifiers;
}

/** Every file of the category that imports the part `stem`, components and
 * parts alike, each with its source and the specifiers naming the part. A
 * part that holds only looks takes their labels from these files, so it
 * reads the same from whichever item it is translated with. */
function partImporters(root, categoryFolder, stem) {
  const folder = path.join(root, categoryFolder);
  const componentFiles = fs.readdirSync(folder).filter((name) => name.endsWith('.tsx'));
  const partsFolder = path.join(folder, PARTS_FOLDER);
  let partNames = [];
  const hasParts = fs.existsSync(partsFolder);
  if (hasParts) {
    partNames = fs.readdirSync(partsFolder);
  }
  const isScriptName = (name) => PART_EXTENSIONS.some((extension) => name.endsWith(extension));
  const partFileNames = partNames.filter(isScriptName);
  const candidates = [];
  for (const name of componentFiles.sort()) {
    candidates.push({ file: `${categoryFolder}/${name}`, isPart: false });
  }
  for (const name of partFileNames.sort()) {
    candidates.push({ file: `${categoryFolder}/${PARTS_FOLDER}/${name}`, isPart: true });
  }
  const importers = [];
  for (const candidate of candidates) {
    const source = fs.readFileSync(path.join(root, candidate.file), 'utf8');
    const specifiers = specifiersOfPart(categoryFolder, source, stem, candidate.isPart);
    const importsPart = specifiers.length > 0;
    if (importsPart) {
      importers.push({ file: candidate.file, source, specifiers });
    }
  }
  return importers;
}

/** The parts a component file imports, with those they import in turn,
 * each after the parts it imports. Each part holds its specifiers. */
function partFiles(root, relative, source) {
  const categoryFolder = categoryFolderOf(relative);
  if (categoryFolder === null) {
    return [];
  }
  const ordered = [];
  const state = new Map();
  const visit = (stem) => {
    const seen = state.get(stem);
    if (seen === 'done') {
      return;
    }
    if (seen === 'visiting') {
      throw new Skip(`its parts import each other in a cycle through ${stem}`);
    }
    state.set(stem, 'visiting');
    const part = readPart(root, categoryFolder, stem);
    part.imports = new Map();
    for (const entry of importsOf(part.source)) {
      // `./nav-links`, or `@/registry/ndeko/components/navbar/_parts/nav-links`.
      let siblingStem = siblingStemOf(entry.module);
      if (siblingStem === null) {
        siblingStem = partStemOf(categoryFolder, entry.module);
      }
      if (siblingStem === null) {
        continue;
      }
      visit(siblingStem);
      part.imports.set(entry.module, siblingStem);
    }
    part.importers = partImporters(root, categoryFolder, stem);
    state.set(stem, 'done');
    ordered.push(part);
  };
  for (const entry of importsOf(source)) {
    const stem = partStemOf(categoryFolder, entry.module);
    if (stem !== null) {
      visit(stem);
    }
  }
  return ordered;
}

/** The rows of the parts a file imports, by the specifiers it writes. */
function partRows(item, specifiers, partsByStem, exportsOf, pathPrefix) {
  const rows = {};
  for (const [specifier, stem] of specifiers) {
    const part = partsByStem.get(stem);
    const translated = exportsOf.get(stem);
    rows[specifier] = {
      item: item?.name,
      path: `${pathPrefix}${part.module}`,
      exports: translated.exports,
      structs: translated.structs,
      enums: translated.enums,
    };
  }
  return rows;
}

/** The component file's specifiers of parts, with the stem each names. */
function componentPartSpecifiers(relative, source) {
  const categoryFolder = categoryFolderOf(relative);
  const specifiers = new Map();
  if (categoryFolder === null) {
    return specifiers;
  }
  for (const entry of importsOf(source)) {
    const stem = partStemOf(categoryFolder, entry.module);
    if (stem !== null) {
      specifiers.set(entry.module, stem);
    }
  }
  return specifiers;
}

/** One flavour of a component and its parts: the parts first, as modules
 * of the category's `parts` module, reaching each other as `super::swap`,
 * then the component, which reaches them as `super::parts::collapse`. */
function translateWithParts(source, relative, item, description, icons, parts, flavour) {
  const partsByStem = new Map(parts.map((part) => [part.stem, part]));
  const exportsOf = new Map();
  const partOutputs = [];
  for (const part of parts) {
    const siblings = partRows(item, part.imports, partsByStem, exportsOf, 'super::');
    const importers = part.importers;
    const input = { source: part.source, file: part.file, icons, kind: 'module', siblings, importers };
    let translated = null;
    try {
      translated = translateFile(input, flavour);
    } catch (error) {
      if (error instanceof Skip) {
        throw new Skip(`${PARTS_FOLDER}/${part.stem}: ${error.reason}`, error.missing);
      }
      throw error;
    }
    exportsOf.set(part.stem, translated.exports);
    partOutputs.push({ part, code: translated.code });
  }
  const specifiers = componentPartSpecifiers(relative, source);
  const siblings = partRows(item, specifiers, partsByStem, exportsOf, `super::${PARTS_MODULE}::`);
  const output = translateFile({ source, file: relative, description, icons, siblings }, flavour);
  output.parts = partOutputs;
  return output;
}

function translateFlavours(source, relative, item, description, icons, parts) {
  const outputs = {};
  for (const flavour of FLAVOURS) {
    try {
      outputs[flavour] = translateWithParts(source, relative, item, description, icons, parts, flavour);
    } catch (error) {
      if (error instanceof Skip) {
        return { status: 'skipped', reason: error.reason, missing: error.missing, flavour };
      }
      return { status: 'failed', reason: `translator error: ${error.message}`, missing: [], flavour, stack: error.stack };
    }
  }
  const leptosNamesCrate = namesCrateWithParts(outputs.leptos, 'leptos');
  const dioxusNamesCrate = namesCrateWithParts(outputs.dioxus, 'dioxus');
  const namesCrate = { leptos: leptosNamesCrate, dioxus: dioxusNamesCrate };
  return { status: 'translated', outputs, item: item?.name, namesCrate };
}

/** Whether the component or one of its parts names the flavour's crate. */
function namesCrateWithParts(output, flavour) {
  const crateName = `ndekoui_${flavour}::`;
  const partNames = output.parts.some((entry) => entry.code.includes(crateName));
  return output.namesCrate || partNames;
}

/** `components/notification/parts/collapse.rs` for a part of
 * `registry/ndeko/components/notification/`. */
function partOutputPath(part) {
  const parts = part.file.split('/').slice(2, 4);
  const folders = parts.map((name) => snake(name.replaceAll('-', '_')));
  return path.join(...folders, PARTS_MODULE, `${part.module}.rs`);
}

function main() {
  const options = parseArguments(process.argv.slice(2));
  options.upstream ??= UPSTREAM;
  options.icons ??= ICONS;
  const root = options.upstream;
  const icons = iconNames(options.icons);
  const items = registryItems(root);
  let files = options.files;
  const hasList = options.list !== undefined;
  if (hasList) {
    const listed = fs.readFileSync(options.list, 'utf8').match(/registry\/ndeko\/[^\s]+\.tsx/g) ?? [];
    files = [...files, ...listed];
  }
  if (files.length === 0) {
    files = FOLDERS.flatMap((folder) => scripts(root, path.join('registry/ndeko', folder)));
  }
  const results = [];
  for (const relative of files) {
    const result = translateOne(root, relative, items, icons);
    result.file = relative;
    result.folder = folderOf(relative);
    results.push(result);
    const isTranslated = result.status === 'translated';
    const hasOut = options.out !== undefined;
    if (isTranslated && hasOut) {
      for (const flavour of FLAVOURS) {
        const target = path.join(options.out, flavour, outputPath(relative));
        fs.mkdirSync(path.dirname(target), { recursive: true });
        fs.writeFileSync(target, result.outputs[flavour].code);
        for (const { part, code } of result.outputs[flavour].parts) {
          const partTarget = path.join(options.out, flavour, partOutputPath(part));
          fs.mkdirSync(path.dirname(partTarget), { recursive: true });
          fs.writeFileSync(partTarget, code);
        }
      }
    }
  }
  printSummary(results);
  if (options.report !== undefined) {
    const report = results.map(reportEntry);
    fs.writeFileSync(options.report, `${JSON.stringify(report, null, 1)}\n`);
  }
}

/** A result as the report writes it, with its Rust path once translated. */
function reportEntry(result) {
  const entry = {
    file: result.file,
    folder: result.folder,
    status: result.status,
    reason: result.reason,
    missing: result.missing,
    item: result.item,
    namesCrate: result.namesCrate,
    stack: result.stack,
  };
  const isTranslated = result.status === 'translated';
  if (isTranslated) {
    entry.output = outputPath(result.file);
    const hasParts = result.parts.length > 0;
    if (hasParts) {
      const partOutputs = result.parts.map(partOutputPath);
      entry.outputs = [entry.output, ...partOutputs];
    }
  }
  return entry;
}

function countOf(results, test) {
  const matching = results.filter(test);
  return matching.length;
}

/** Adds one to the count of `key`. */
function countIn(counts, key) {
  const count = counts.get(key) ?? 0;
  counts.set(key, count + 1);
}

/** Orders `[key, count]` pairs from the largest count. */
function byCountDown(first, second) {
  return second[1] - first[1];
}

function printClasses(inFolder) {
  const counts = new Map();
  for (const result of inFolder) {
    for (const name of result.classes) {
      countIn(counts, name);
    }
  }
  const entries = [...counts.entries()];
  const sorted = entries.sort(byCountDown);
  const shown = sorted.map(([name, count]) => `${name} ${count}`);
  console.log(`  imports: ${shown.join(', ')}`);
}

function printSummary(results) {
  for (const folder of FOLDERS) {
    const inFolder = results.filter((result) => result.folder === folder);
    if (inFolder.length === 0) {
      continue;
    }
    const portable = countOf(inFolder, (result) => result.portable);
    const translated = countOf(inFolder, (result) => result.status === 'translated');
    const items = inFolder.filter((result) => result.isSingleFileItem);
    const portableItems = countOf(items, (result) => result.portable);
    const translatedItems = countOf(items, (result) => result.status === 'translated');
    console.log(`${folder}: ${inFolder.length} files, ${portable} portable now, ${translated} translated`);
    console.log(`  single-file items: ${items.length}, ${portableItems} portable now, ${translatedItems} translated`);
    printClasses(inFolder);
    const reasons = new Map();
    for (const result of inFolder) {
      if (result.status === 'translated') {
        continue;
      }
      const kind = reasonKind(result.reason);
      const list = reasons.get(kind) ?? [];
      list.push(result);
      reasons.set(kind, list);
    }
    const sorted = [...reasons.entries()].sort((first, second) => second[1].length - first[1].length);
    for (const [kind, list] of sorted) {
      const example = list[0];
      const name = path.basename(example.file);
      console.log(`  ${list.length} ${kind}  (${name}: ${example.reason})`);
    }
  }
  printUnlocks(results);
}

function printUnlocks(results) {
  printUnlocksOf(results, 'unlocks, every file (module: alone / with others):');
  const items = results.filter((result) => result.isSingleFileItem);
  printUnlocksOf(items, 'unlocks, single-file items (module: alone / with others):');
}

function printUnlocksOf(results, title) {
  const alone = new Map();
  const shared = new Map();
  for (const result of results) {
    const missing = result.missing ?? [];
    const modules = [...new Set(missing)];
    for (const module of modules) {
      shared.set(module, (shared.get(module) ?? 0) + 1);
    }
    if (modules.length === 1) {
      alone.set(modules[0], (alone.get(modules[0]) ?? 0) + 1);
    }
  }
  const sorted = [...shared.entries()].sort((first, second) => second[1] - first[1]);
  console.log(title);
  for (const [module, count] of sorted.slice(0, 60)) {
    console.log(`  ${module}: ${alone.get(module) ?? 0} / ${count}`);
  }
}

main();
