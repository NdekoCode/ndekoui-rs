// Reads the props of a component, or the fields of a struct, from its Rust
// file, so the docs' tables always say what the code takes.
import fs from 'node:fs';
import path from 'node:path';

import { REPO } from '../translate/paths.mjs';

const OPENERS = '([{<';
const CLOSERS = ')]}>';

/** The wrappers a type adds around the value a caller gives. */
const VALUE_WRAPPER = /^(?:Signal|MaybeProp|Option|ReadSignal|ReadOnlySignal)<(.*)>$/s;

/** The wrappers whose value may be left out, with nothing in its place. */
const OPTIONAL_WRAPPER = /^(?:MaybeProp|Option|Signal<Option)</;

/** What code adds around a default without changing its value. */
const DEFAULT_WRAPPERS = [
  /^Signal::stored\((.*)\)$/s,
  /^String::from\((.*)\)$/s,
  /^Some\((.*)\)$/s,
  /^(.*)\.(?:into|to_string|to_owned)\(\)$/s,
];

const NUMBER_TYPE = /^[iu](?:8|16|32|64|128|size)$/;

function isQuoteAt(text, index) {
  return text[index] === '"';
}

/** The index after the string that starts at `start`. */
function stringEnd(text, start) {
  let index = start + 1;
  while (index < text.length && text[index] !== '"') {
    if (text[index] === '\\') {
      index += 1;
    }
    index += 1;
  }
  return index + 1;
}

/** The index of the bracket that closes the one at `start`. Strings and line
 * comments are skipped, and so is the `>` of an arrow. */
function closingIndex(text, start) {
  let depth = 0;
  let index = start;
  while (index < text.length) {
    if (isQuoteAt(text, index)) {
      index = stringEnd(text, index);
      continue;
    }
    if (text.startsWith('//', index)) {
      index = text.indexOf('\n', index);
      continue;
    }
    const isArrow = text.startsWith('->', index) || text.startsWith('=>', index);
    if (isArrow) {
      index += 2;
      continue;
    }
    if (OPENERS.includes(text[index])) {
      depth += 1;
    }
    if (CLOSERS.includes(text[index])) {
      depth -= 1;
    }
    if (depth === 0) {
      return index;
    }
    index += 1;
  }
  throw new Error('a bracket never closes');
}

/** The parts of a list, cut at the commas outside brackets and strings. */
function partsOf(text) {
  const parts = [];
  let start = 0;
  let index = 0;
  while (index < text.length) {
    if (isQuoteAt(text, index)) {
      index = stringEnd(text, index);
      continue;
    }
    if (text.startsWith('//', index)) {
      const lineEnd = text.indexOf('\n', index);
      index = lineEnd;
      if (lineEnd === -1) {
        index = text.length;
      }
      continue;
    }
    if (OPENERS.includes(text[index])) {
      index = closingIndex(text, index) + 1;
      continue;
    }
    if (text[index] === ',') {
      parts.push(text.slice(start, index));
      start = index + 1;
    }
    index += 1;
  }
  parts.push(text.slice(start));
  const trimmed = parts.map((part) => part.trim());
  return trimmed.filter((part) => part !== '');
}

/** A parameter or a field cut into its doc comment, its attributes, its name
 * and its type. */
function declarationOf(text) {
  const docs = [];
  const attributes = [];
  let rest = text.trim();
  while (rest.startsWith('/') || rest.startsWith('#')) {
    if (rest.startsWith('//')) {
      const [line] = rest.split('\n', 1);
      if (line.startsWith('///')) {
        docs.push(line.slice(3).trim());
      }
      rest = rest.slice(line.length).trim();
      continue;
    }
    const end = closingIndex(rest, 1);
    attributes.push(rest.slice(2, end));
    rest = rest.slice(end + 1).trim();
  }
  const separator = rest.indexOf(':');
  const name = rest.slice(0, separator).replace(/^pub /, '').replace(/^mut /, '').replace(/^r#/, '');
  const type = rest.slice(separator + 1).replace(/\s+/g, ' ').trim();
  return { name: name.trim(), type, docs: docs.join(' '), attributes };
}

/** The options of `#[prop(...)]` or `#[props(...)]`, by name. */
function optionsOf(attributes) {
  const options = new Map();
  for (const attribute of attributes) {
    const match = /^props?\((.*)\)$/s.exec(attribute);
    if (match === null) {
      continue;
    }
    for (const part of partsOf(match[1])) {
      const [name, ...value] = part.split('=');
      options.set(name.trim(), value.join('=').trim());
    }
  }
  return options;
}

function sourceOf(flavour, file) {
  const source = path.join(REPO, 'registry', flavour, 'core', file);
  if (!fs.existsSync(source)) {
    return null;
  }
  return fs.readFileSync(source, 'utf8');
}

/** One ported component file, in one flavour. */
export class RustFile {
  /** The file, or `null` when the component is not ported. */
  static open(flavour, file) {
    const text = sourceOf(flavour, file);
    if (text === null) {
      return null;
    }
    return new RustFile(text);
  }

  constructor(text) {
    this.text = text;
  }

  /** Whether the file writes `word` anywhere. */
  has(word) {
    const pattern = new RegExp(`\\b${word}\\b`);
    return pattern.test(this.text);
  }

  /** The names of the components the file exports. */
  components() {
    const matches = this.text.matchAll(/#\[component\]\s*(?:#\[[^\n]*\]\s*)*pub fn (\w+)/g);
    return [...matches].map((match) => match[1]);
  }

  /** Every component, struct, enum and function the file exports. */
  names() {
    const matches = this.text.matchAll(/^pub (?:fn|struct|enum|type) (\w+)/gm);
    return [...matches].map((match) => match[1]);
  }

  /** The value a default stands for: constants of the file are read, and the
   * calls that only change its type are dropped. */
  valueOf(expression) {
    let value = expression.replace(/\s+/g, ' ').trim();
    let isReduced = true;
    while (isReduced) {
      isReduced = false;
      for (const wrapper of DEFAULT_WRAPPERS) {
        const match = wrapper.exec(value);
        if (match !== null) {
          value = match[1].trim();
          isReduced = true;
        }
      }
      const isConstant = /^[A-Z][A-Z0-9_]*$/.test(value);
      if (!isConstant) {
        continue;
      }
      const declaration = new RegExp(`const ${value}: [^=]+=\\s*([^;]+);`).exec(this.text);
      if (declaration !== null) {
        value = declaration[1].replace(/\s+/g, ' ').trim();
        isReduced = true;
      }
    }
    return value.replace(/, \]$/, ']').replace(/^&\[ /, '&[');
  }

  /** The default of a type: what `Default` gives, blank when that is
   * nothing. */
  defaultOfType(type) {
    if (OPTIONAL_WRAPPER.test(type)) {
      return '';
    }
    const inner = VALUE_WRAPPER.exec(type)?.[1] ?? type;
    if (inner === 'bool') {
      return 'false';
    }
    if (NUMBER_TYPE.test(inner)) {
      return '0';
    }
    if (inner === 'f64' || inner === 'f32') {
      return '0.0';
    }
    const declaration = new RegExp(`enum ${inner} \\{([^}]*)\\}`).exec(this.text);
    const variant = /#\[default\]\s*(\w+)/.exec(declaration?.[1] ?? '');
    if (variant !== null) {
      return `${inner}::${variant[1]}`;
    }
    return '';
  }

  defaultOf(declaration) {
    const options = optionsOf(declaration.attributes);
    const given = options.get('default');
    if (given) {
      return this.valueOf(given);
    }
    const isOptional = options.has('optional') || options.has('default');
    if (isOptional) {
      return this.defaultOfType(declaration.type);
    }
    return '';
  }

  /** The props of the component `name`, or `null` when the file has none. */
  propsOf(name) {
    const match = new RegExp(`pub fn ${name}(?:<[^(]*>)?\\(`).exec(this.text);
    if (match === null) {
      return null;
    }
    const start = match.index + match[0].length - 1;
    const end = closingIndex(this.text, start);
    const declarations = partsOf(this.text.slice(start + 1, end)).map(declarationOf);
    const named = declarations.filter((declaration) => !optionsOf(declaration.attributes).has('extends'));
    return named.map((declaration) => ({ ...declaration, value: this.defaultOf(declaration) }));
  }

  /** The value `Default` gives each field of the struct `name`. */
  structDefaults(name) {
    const values = new Map();
    const start = this.text.indexOf(`impl Default for ${name} {`);
    if (start === -1) {
      return values;
    }
    const body = this.text.indexOf('Self {', this.text.indexOf('{', start) + 1);
    const literal = this.text.indexOf('Self {', body + 6);
    const open = this.text.indexOf('{', literal);
    const end = closingIndex(this.text, open);
    for (const part of partsOf(this.text.slice(open + 1, end))) {
      const separator = part.indexOf(':');
      const value = this.valueOf(part.slice(separator + 1));
      values.set(part.slice(0, separator).trim(), value);
    }
    return values;
  }

  /** The body of the first block `opening` starts, or `null`. */
  blockOf(opening) {
    const match = opening.exec(this.text);
    if (match === null) {
      return null;
    }
    const start = match.index + match[0].length - 1;
    return this.text.slice(start + 1, closingIndex(this.text, start));
  }

  /** The public methods of the type `name`, each with what it takes and
   * gives, or `null` when the file has none. */
  methodsOf(name) {
    const body = this.blockOf(new RegExp(`impl ${name} \\{`));
    if (body === null) {
      return null;
    }
    const matches = body.matchAll(/((?:^ *\/\/\/.*\n)*) *pub fn (\w+)\(&self(?:, )?([^)]*)\)(?: -> ([^{]+?))? \{/gm);
    return [...matches].map(([, comment, method, taken, given]) => {
      const docs = comment.replace(/^ *\/\/\/ ?/gm, '').replace(/\s+/g, ' ').trim();
      const result = given === undefined ? '' : ` -> ${given}`;
      return { name: method, type: `fn(${taken})${result}`, docs, value: '' };
    });
  }

  /** The fields of the variants of the enum `name`, each once, or `null`
   * when the file has no such enum. */
  variantFieldsOf(name) {
    const body = this.blockOf(new RegExp(`pub enum ${name} \\{`));
    if (body === null) {
      return null;
    }
    const fields = new Map();
    for (const [, variant] of body.matchAll(/^    \w+ \{\n([^}]*)\}/gm)) {
      for (const declaration of partsOf(variant).map(declarationOf)) {
        fields.set(declaration.name, { ...declaration, value: '' });
      }
    }
    return [...fields.values()];
  }

  /** The public fields of the struct `name`, or `null` when the file has
   * none. */
  fieldsOf(name) {
    const match = new RegExp(`pub struct ${name}(?:<[^{]*>)? \\{`).exec(this.text);
    if (match === null) {
      return null;
    }
    const start = match.index + match[0].length - 1;
    const end = closingIndex(this.text, start);
    const parts = partsOf(this.text.slice(start + 1, end));
    const defaults = this.structDefaults(name);
    const declarations = parts.map(declarationOf);
    return declarations.map((declaration) => ({
      ...declaration,
      value: defaults.get(declaration.name) ?? '',
    }));
  }
}

/** The type a caller gives, without the wrapper around it. */
export function innerTypeOf(type) {
  let inner = type;
  while (VALUE_WRAPPER.test(inner)) {
    inner = VALUE_WRAPPER.exec(inner)[1];
  }
  return inner;
}
