// Translates ndekoui's items of several files: its blocks and templates.
// Each is a folder whose `index.tsx` draws the item, and whose other files
// (its data, its parts) the index or each other import by relative paths.
//
//   node items.mjs --upstream <ndekoui export> --icons <crates/leptos/src/icons/generated.rs>
//                  [--out <folder>] [--report <file.json>] [item ...]
//
// Without items, it reads every block and template of `registry.json`. The
// files of an item are translated together, each after the files it
// imports, so each knows what the others export. They land at
// `<out>/<flavour>/<kind>/<group>/<item>/<module>.rs`, as under
// `registry/<flavour>/`: `index.tsx` is the folder's `mod.rs`, which
// declares the other files, and `brand-mark.tsx` is `brand_mark.rs`. The
// index reaches the others as `self::data`, and they reach each other as
// `super::data`. It prints the items translated and why each other one
// is not.
import fs from 'node:fs';
import path from 'node:path';

import { snake } from './names.mjs';
import { ICONS, UPSTREAM } from './paths.mjs';
import { FloatParam, HashedEnum, OwnedTextProp, ReactiveProp, Skip, translateFile } from './translate.mjs';

const KINDS = ['blocks', 'templates'];
// TRANSLATE_ALL_STOPS=1: an item goes on past a file that stops, so its
// report row lists the stop of every file (`stops`), not only the first.
// A file importing a stopped file is left out: it waits on that one.
const LISTS_EVERY_STOP = process.env.TRANSLATE_ALL_STOPS === '1';
const FLAVOURS = ['leptos', 'dioxus'];
const INDEX = 'index';
const INDEX_MODULE = 'mod';
const SCRIPT_EXTENSIONS = ['.tsx', '.ts'];

function parseArguments(argv) {
  const options = { items: [] };
  for (let index = 0; index < argv.length; index++) {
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

function iconNames(file) {
  const text = fs.readFileSync(file, 'utf8');
  const names = new Set();
  for (const match of text.matchAll(/^pub fn ([A-Za-z0-9]+)\(props: IconProps\)/gm)) {
    names.add(match[1]);
  }
  return names;
}

/** `registry/ndeko/blocks/features/features-02/index.tsx`: the kind, the
 * group, the item's folder and the file's name. */
function placeOf(upstreamPath) {
  const parts = upstreamPath.split('/');
  const [, , kind, group, folder, fileName] = parts;
  const hasPlace = parts.length === 6 && KINDS.includes(kind);
  if (!hasPlace) {
    return null;
  }
  return { kind, group, folder, fileName };
}

/** `brand-mark` for `brand-mark.tsx`. */
function stemOf(fileName) {
  for (const extension of SCRIPT_EXTENSIONS) {
    const isScript = fileName.endsWith(extension);
    if (isScript) {
      return fileName.slice(0, -extension.length);
    }
  }
  return null;
}

/** The Rust module of a file: `mod` for the index, else its name in
 * snake_case. */
function moduleOf(stem) {
  if (stem === INDEX) {
    return INDEX_MODULE;
  }
  const words = stem.replaceAll('-', '_');
  return snake(words);
}

/** The blocks and templates of ndekoui's registry, by name. */
function bundleItems(root) {
  const registry = JSON.parse(fs.readFileSync(path.join(root, 'registry.json'), 'utf8'));
  const items = new Map();
  for (const item of registry.items) {
    const isBlock = item.type === 'registry:block';
    if (!isBlock) {
      continue;
    }
    const files = item.files ?? [];
    const [first] = files;
    if (first === undefined) {
      continue;
    }
    const place = placeOf(first.path);
    if (place === null) {
      continue;
    }
    items.set(item.name, item);
  }
  return items;
}

/** The relative modules a file imports, as written: `./data`. With
 * `typesOnly`, those it imports only types from. */
function relativeImports(source, typesOnly = false) {
  const specifiers = [];
  // `[^;]` keeps each match inside one statement: a lazy match across
  // lines would run from `import type … from 'react'` to a later relative
  // import and take it for a type-only one.
  for (const match of source.matchAll(/^import\s+(type\s+)?[^;]*?\s+from\s+'([^']*)';/gm)) {
    const isTypeOnly = match[1] !== undefined;
    const isRelative = match[2].startsWith('.');
    const isOtherKind = isTypeOnly !== typesOnly;
    if (isOtherKind || !isRelative) {
      continue;
    }
    specifiers.push(match[2]);
  }
  return specifiers;
}

/** The item's files, read, with their places and modules. */
function itemFiles(root, item) {
  const files = [];
  for (const file of item.files) {
    const place = placeOf(file.path);
    if (place === null) {
      throw new Skip(`its file ${file.path} lies outside a block or template folder`);
    }
    const stem = stemOf(place.fileName);
    if (stem === null) {
      throw new Skip(`its file ${place.fileName} is no script`);
    }
    const source = fs.readFileSync(path.join(root, file.path), 'utf8');
    const module = moduleOf(stem);
    const isIndex = stem === INDEX;
    files.push({ upstream: file.path, place, stem, module, isIndex, source });
  }
  return files;
}

/** The file of the item a relative specifier names, or null. */
function importedFile(files, specifier) {
  const isSameFolder = specifier.startsWith('./') && !specifier.slice(2).includes('/');
  if (!isSameFolder) {
    return null;
  }
  const stem = specifier.slice(2);
  const found = files.find((file) => file.stem === stem);
  return found ?? null;
}

/** The files in an order where each comes after those it imports. */
function inImportOrder(files) {
  const ordered = [];
  const state = new Map();
  const visit = (file) => {
    const seen = state.get(file);
    if (seen === 'done') {
      return;
    }
    if (seen === 'visiting') {
      throw new Skip(`its files import each other in a cycle through ${file.stem}`);
    }
    state.set(file, 'visiting');
    for (const specifier of relativeImports(file.source)) {
      const imported = importedFile(files, specifier);
      if (imported === null) {
        throw new Skip(`needs ${specifier}`, [specifier]);
      }
      visit(imported);
    }
    // A file that only takes types from another comes after it when it can,
    // so it knows its enums and structs; a cycle through types is let be.
    for (const specifier of relativeImports(file.source, true)) {
      const imported = importedFile(files, specifier);
      const isVisiting = state.get(imported) === 'visiting';
      if (imported === null || isVisiting) {
        continue;
      }
      visit(imported);
    }
    state.set(file, 'done');
    ordered.push(file);
  };
  for (const file of files) {
    visit(file);
  }
  return ordered;
}

/** How a file reaches another of its item: the index as `self::data`,
 * the others as `super::data`. */
/** The first file of the item that `file` imports and that stopped, or
 * null. */
function stoppedImport(files, file, stopped) {
  const typeImports = relativeImports(file.source, true);
  const valueImports = relativeImports(file.source);
  const specifiers = [...typeImports, ...valueImports];
  for (const specifier of specifiers) {
    const imported = importedFile(files, specifier);
    if (stopped.has(imported)) {
      return imported;
    }
  }
  return null;
}

function pathFrom(importer, imported) {
  if (importer.isIndex) {
    return `self::${imported.module}`;
  }
  return `super::${imported.module}`;
}

/** The rows of the files a file imports, by the specifiers it writes. */
function siblingRows(item, files, file, exportsOf) {
  const rows = {};
  // The files it takes types from, when they come before it.
  for (const specifier of relativeImports(file.source, true)) {
    const imported = importedFile(files, specifier);
    const translated = exportsOf.get(imported);
    if (translated === undefined) {
      continue;
    }
    rows[specifier] = {
      item: item.name,
      path: pathFrom(file, imported),
      exports: translated.exports,
      structs: translated.structs,
      enums: translated.enums,
      unions: translated.unions,
      records: translated.records,
      actions: translated.actions,
      enumOrigins: translated.enumOrigins,
      ownEnums: translated.ownEnums,
      ownActions: translated.ownActions,
    };
  }
  for (const specifier of relativeImports(file.source)) {
    const imported = importedFile(files, specifier);
    const translated = exportsOf.get(imported);
    rows[specifier] = {
      item: item.name,
      path: pathFrom(file, imported),
      exports: translated.exports,
      structs: translated.structs,
      enums: translated.enums,
      unions: translated.unions,
      records: translated.records,
      actions: translated.actions,
      enumOrigins: translated.enumOrigins,
      ownEnums: translated.ownEnums,
      ownActions: translated.ownActions,
    };
  }
  return rows;
}

/** The output path of a file, as under `registry/<flavour>/`: the group
 * and the folder in snake_case, `logo_clouds/logo_clouds_02`. */
function outputPath(file) {
  const { kind, group, folder } = file.place;
  const groupModule = moduleOf(group);
  const folderModule = moduleOf(folder);
  return path.join(kind, groupModule, folderModule, `${file.module}.rs`);
}

/** What the attributes of `markUnread` say. */
const UNBUILT_REASON = "listed by React's type, never built here";
const UNREAD_REASON = "React reads it, this flavour does not";
const WRITTEN_OUT_REASON = "React reads it, this item writes its value out instead";

function deadCodeAttribute(indent, reason) {
  return `${indent}#[allow(dead_code, reason = "${reason}")]`;
}

/** The text of the item's files without the methods no file calls, whose
 * reads of fields do not count. */
function withoutUncalledMethods(text, uncalled) {
  let kept = text;
  for (const name of uncalled) {
    const method = new RegExp(`\\n    pub fn ${name}\\(&self\\)[\\s\\S]*?\\n    \\}`, 'g');
    kept = kept.replace(method, '');
  }
  return kept;
}

/** The public items of an item's files that no file of the item uses, as
 * rustc reports them once the item's module is private: a method no file
 * calls, a field no file reads, a variant no file builds, a constant no
 * file names. Each gets an
 * `allow(dead_code)` saying why it is there. */
function markUnread(codes) {
  const all = codes.map((entry) => entry.code).join('\n');
  const uncalled = new Set();
  for (const entry of codes) {
    for (const match of entry.code.matchAll(/^    pub fn ([a-z_0-9]+)\(&self\)/gm)) {
      const isCalled = new RegExp(`\\.${match[1]}\\(`).test(all);
      if (!isCalled) {
        uncalled.add(match[1]);
      }
    }
  }
  const read = withoutUncalledMethods(all, uncalled);
  for (const entry of codes) {
    const lines = entry.code.split('\n');
    const marked = [];
    let owner = null;
    for (const line of lines) {
      const opens = /^pub (struct|enum) ([A-Za-z0-9]+) \{$/.exec(line);
      if (opens !== null) {
        owner = { kind: opens[1], name: opens[2] };
      }
      if (line === '}') {
        owner = null;
      }
      // A constant whose value another file wrote out, as `COLUMNS` in a
      // style text: no file names it any more.
      const constant = /^pub const ([A-Z_0-9]+): /.exec(line);
      if (constant !== null) {
        const mentions = all.match(new RegExp(`\\b${constant[1]}\\b`, 'g')) ?? [];
        const isNamedElsewhere = mentions.length > 1;
        if (!isNamedElsewhere) {
          marked.push(deadCodeAttribute('', WRITTEN_OUT_REASON));
        }
      }
      const method = /^    pub fn ([a-z_0-9]+)\(&self\)/.exec(line);
      const isUncalled = method !== null && uncalled.has(method[1]);
      if (isUncalled) {
        marked.push(deadCodeAttribute('    ', UNREAD_REASON));
      }
      const field = /^    pub ([a-z_0-9]+): /.exec(line);
      const isStructField = field !== null && owner !== null && owner.kind === 'struct';
      if (isStructField) {
        const isRead = new RegExp(`\\.${field[1]}\\b(?!\\()`).test(read);
        if (!isRead) {
          marked.push(deadCodeAttribute('    ', UNREAD_REASON));
        }
      }
      const variant = /^    ([A-Z][A-Za-z0-9]*),$/.exec(line);
      const isEnumVariant = variant !== null && owner !== null && owner.kind === 'enum';
      if (isEnumVariant) {
        const built = new RegExp(`\\b${owner.name}::${variant[1]}\\b(?!\\s*(=>|\\|))`);
        const isBuilt = built.test(all);
        if (!isBuilt) {
          marked.push(deadCodeAttribute('    ', UNBUILT_REASON));
        }
      }
      marked.push(line);
    }
    entry.code = marked.join('\n');
  }
}

/** The types an item's files hold in a state, as `Change` for
 * `useState<Change>(…)`: a struct among them is copied, in every file. */
function stateTypesOf(files) {
  const names = new Set();
  for (const file of files) {
    for (const match of file.source.matchAll(/useState<([A-Z][A-Za-z0-9]*)>/g)) {
      names.add(match[1]);
    }
  }
  return names;
}

/** The name of the component the index exports by default. */
function componentOf(code) {
  const match = code.match(/^#\[component\]\npub fn ([A-Za-z0-9_]+)\(/m);
  return match?.[1] ?? null;
}

function translateItem(root, item, icons) {
  const files = itemFiles(root, item);
  const indexes = files.filter((file) => file.isIndex);
  if (indexes.length !== 1) {
    throw new Skip('it has no index file, or several');
  }
  const ordered = inImportOrder(files);
  const stateTypes = stateTypesOf(files);
  const others = files.filter((file) => !file.isIndex);
  const modules = others.map((file) => file.module);
  const outputs = {};
  for (const flavour of FLAVOURS) {
    const exportsOf = new Map();
    const codes = [];
    const reactiveProps = new Set();
    const ownedTextProps = new Set();
    const hashedEnums = new Set();
    const floatParams = new Set();
    // The structs whose comparison by address a file already wrote: one
    // `impl PartialEq` for the whole item.
    const comparedStructs = new Set();
    const stopped = new Set();
    const stops = [];
    for (let position = 0; position < ordered.length; position++) {
      const file = ordered[position];
      if (position === 0) {
        stopped.clear();
        stops.length = 0;
      }
      if (LISTS_EVERY_STOP) {
        const waitsOn = stoppedImport(files, file, stopped);
        if (waitsOn !== null) {
          stopped.add(file);
          continue;
        }
      }
      const siblings = siblingRows(item, files, file, exportsOf);
      let kind = 'module';
      let description;
      let childModules = [];
      if (file.isIndex) {
        kind = 'index';
        description = item.description;
        childModules = modules;
      }
      const input = { source: file.source, file: file.upstream, description, icons, kind, siblings, modules: childModules, reactiveProps, ownedTextProps, floatParams, stateTypes, comparedStructs, hashedEnums };
      let translated = null;
      try {
        translated = translateFile(input, flavour);
      } catch (error) {
        // A component of the item must take a prop as a Signal: the files
        // are translated again from the first, the component told so.
        const isNewReactiveProp = error instanceof ReactiveProp && !reactiveProps.has(error.reactiveProp);
        if (isNewReactiveProp) {
          reactiveProps.add(error.reactiveProp);
          exportsOf.clear();
          comparedStructs.clear();
          codes.length = 0;
          position = -1;
          continue;
        }
        // A text prop given an owned `String`: the same, the prop told so.
        const isNewOwnedTextProp = error instanceof OwnedTextProp && !ownedTextProps.has(error.ownedTextProp);
        if (isNewOwnedTextProp) {
          ownedTextProps.add(error.ownedTextProp);
          exportsOf.clear();
          comparedStructs.clear();
          codes.length = 0;
          position = -1;
          continue;
        }
        // A module function's parameter handed a float: the same, the
        // parameter told so.
        const isNewFloatParam = error instanceof FloatParam && !floatParams.has(error.floatParam);
        if (isNewFloatParam) {
          floatParams.add(error.floatParam);
          exportsOf.clear();
          comparedStructs.clear();
          codes.length = 0;
          position = -1;
          continue;
        }
        // A sibling's enum keys rows: the same, the enum told so.
        const isNewHashedEnum = error instanceof HashedEnum && !hashedEnums.has(error.hashedEnum);
        if (isNewHashedEnum) {
          hashedEnums.add(error.hashedEnum);
          exportsOf.clear();
          comparedStructs.clear();
          codes.length = 0;
          position = -1;
          continue;
        }
        if (error instanceof Skip) {
          const stop = new Skip(`${file.place.fileName}: ${error.reason}`, error.missing);
          if (!LISTS_EVERY_STOP) {
            throw stop;
          }
          stops.push(stop);
          stopped.add(file);
          continue;
        }
        throw error;
      }
      exportsOf.set(file, translated.exports);
      codes.push({ file, code: translated.code });
    }
    if (stops.length > 0) {
      const [first] = stops;
      first.stops = stops.map((stop) => stop.reason);
      first.waiting = stopped.size - stops.length;
      throw first;
    }
    markUnread(codes);
    outputs[flavour] = codes;
  }
  const [index] = indexes;
  const indexCode = outputs.leptos.find((entry) => entry.file === index).code;
  const component = componentOf(indexCode);
  return { outputs, files, index, component };
}

/** One item's result, translated or why not. */
function resultOf(root, item, icons) {
  const [first] = item.files;
  const place = placeOf(first.path);
  const base = { item: item.name, kind: place.kind, group: place.group };
  try {
    const translated = translateItem(root, item, icons);
    return { ...base, status: 'translated', ...translated };
  } catch (error) {
    if (error instanceof Skip) {
      return { ...base, status: 'skipped', reason: error.reason, missing: error.missing, stops: error.stops, waiting: error.waiting };
    }
    return { ...base, status: 'failed', reason: `translator error: ${error.message}`, missing: [], stack: error.stack };
  }
}

function writeOutputs(out, result) {
  for (const flavour of FLAVOURS) {
    for (const { file, code } of result.outputs[flavour]) {
      const target = path.join(out, flavour, outputPath(file));
      fs.mkdirSync(path.dirname(target), { recursive: true });
      fs.writeFileSync(target, code);
    }
  }
}

/** A result as the report writes it: the index stands for the item, as
 * check.py and commit.py read a file of its own. */
function reportEntry(result) {
  const entry = {
    item: result.item,
    kind: result.kind,
    group: result.group,
    status: result.status,
    reason: result.reason,
    missing: result.missing,
    stops: result.stops,
    waiting: result.waiting,
  };
  const isTranslated = result.status === 'translated';
  if (!isTranslated) {
    return entry;
  }
  entry.file = result.index.upstream;
  entry.folder = result.kind;
  entry.output = outputPath(result.index);
  entry.outputs = result.files.map(outputPath);
  entry.component = result.component;
  entry.namesCrate = {};
  for (const flavour of FLAVOURS) {
    const codes = result.outputs[flavour].map((entryCode) => entryCode.code);
    const crateName = `ndekoui_${flavour}::`;
    entry.namesCrate[flavour] = codes.some((code) => code.includes(crateName));
  }
  return entry;
}

function printSummary(results) {
  for (const kind of KINDS) {
    const inKind = results.filter((result) => result.kind === kind);
    if (inKind.length === 0) {
      continue;
    }
    const translated = inKind.filter((result) => result.status === 'translated');
    console.log(`${kind}: ${inKind.length} items, ${translated.length} translated`);
    for (const result of translated) {
      console.log(`  ${result.item} translated`);
    }
    const others = inKind.filter((result) => result.status !== 'translated');
    const reasons = new Map();
    for (const result of others) {
      const reason = result.reason.replace(/^[^:]+: /, '');
      const isNeeds = reason.startsWith('needs ');
      let kindOfReason = reason;
      if (isNeeds) {
        kindOfReason = 'needs parts not ported yet';
      }
      const list = reasons.get(kindOfReason) ?? [];
      list.push(result);
      reasons.set(kindOfReason, list);
    }
    const sorted = [...reasons.entries()].sort((first, second) => second[1].length - first[1].length);
    for (const [reason, list] of sorted) {
      const example = list[0];
      console.log(`  ${list.length} ${reason}  (${example.item}: ${example.reason})`);
    }
  }
}

function main() {
  const options = parseArguments(process.argv.slice(2));
  options.upstream ??= UPSTREAM;
  options.icons ??= ICONS;
  const root = options.upstream;
  const icons = iconNames(options.icons);
  const items = bundleItems(root);
  let names = options.items;
  if (names.length === 0) {
    names = [...items.keys()];
  }
  const results = [];
  for (const name of names) {
    const item = items.get(name);
    if (item === undefined) {
      throw new Error(`${name} is no block or template of the registry`);
    }
    const result = resultOf(root, item, icons);
    results.push(result);
    const isTranslated = result.status === 'translated';
    const hasOut = options.out !== undefined;
    if (isTranslated && hasOut) {
      writeOutputs(options.out, result);
    }
  }
  printSummary(results);
  if (options.report !== undefined) {
    const report = results.map(reportEntry);
    fs.writeFileSync(options.report, `${JSON.stringify(report, null, 1)}\n`);
  }
}

main();
