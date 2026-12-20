#!/usr/bin/env node
// Turns the documentation of ndekoui into the data both galleries draw.
//
//   node tools/docs/convert.mjs [--verbose]
//
// It reads each `page.mdx` of ndekoui's `app/docs` and its navigation, and
// writes `gallery/docs/pages.rs`. ndekoui's checkout is found as
// `tools/translate/paths.mjs` finds it. Texts come from ndekoui, corrected by
// `overrides.mjs` where Rust differs. The tables of props come from the
// ported components in `registry/<flavour>/core`, so run it again each time
// a component lands or changes its props. The same sources give the same
// file.
//
// It stops on markup it does not know. It then lists what a ported page
// still says that its Rust file does not back; `--verbose` lists the same
// for the pages whose component is not ported yet.
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import process from 'node:process';
import { fileURLToPath, pathToFileURL } from 'node:url';

import { NDEKOUI, REPO } from '../translate/paths.mjs';
import { attributesOf, constantsOf, parseInline, parseMdx, textOf } from './mdx.mjs';
import { EVERY_PAGE, METHOD_SOURCES, OVERRIDES, OWN_PAGES, TABLE_SOURCES } from './overrides.mjs';
import { RustFile, innerTypeOf } from './props.mjs';
import { byFlavour, rustOf } from './rust.mjs';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const DOCS = path.join(NDEKOUI, 'app/docs');
const OUTPUT = path.join(REPO, 'gallery/docs/pages.rs');
const DOCS_ROUTE = '/docs';
const TITLE_SUFFIX = ' - ndekoui';
const MOTION_ITEM_PREFIX = 'motion-';
const COMPONENT_PATH = /^components\/core\/(.+)\.tsx?$/;

/** Words that have no place in the Rust docs. */
const LEFTOVER =
  /\bReact\b(?! edition)|Next\.js|shadcn|\bnpx\b|\bnpm\b|\bJSX\b|\bTSX\b|\.tsx?\b|JavaScript|TypeScript|framer|Base UI|Shiki|=\{|='|re-render|\bnull\b|\bundefined\b/;

/** Attributes of the page's own HTML, which no component declares. */
const HTML_ATTRIBUTES = ['role'];

const overridesUsed = new Set();

// --- Names ----------------------------------------------------------------

function snakeOf(name) {
  const dashed = name.replaceAll('-', '_');
  const withClass = dashed.replace(/ClassName$/, 'Class').replace(/^className/, 'class');
  const snake = withClass.replace(/[A-Z]/g, (letter) => `_${letter.toLowerCase()}`);
  return snake;
}

function pascalOf(value) {
  const words = value.split('-');
  const capitalised = words.map((word) => word.charAt(0).toUpperCase() + word.slice(1));
  return capitalised.join('');
}

function comparableOf(name) {
  return name.toLowerCase().replace(/[^a-z0-9]/g, '');
}

/** The anchor ndekoui gives a heading (`lib/heading-id.ts`). */
function headingIdOf(text) {
  const dashed = text.toLowerCase().replace(/\s+/g, '-');
  return dashed.replace(/[^\w-]+/g, '');
}

/** `apple-style-dock` as `Apple style dock` (`lib/sentence-of-slug.ts`). */
function sentenceOf(slug) {
  const sentence = slug.split('-').join(' ');
  return sentence.charAt(0).toUpperCase() + sentence.slice(1);
}

/** The registry name of a motion component (`lib/site.ts`). */
function motionItemOf(slug) {
  if (slug.startsWith(MOTION_ITEM_PREFIX)) {
    return slug;
  }
  return `${MOTION_ITEM_PREFIX}${slug}`;
}

function rustFileOf(name) {
  return `${name.replaceAll('-', '_')}.rs`;
}

/** A text value as Rust writes it: a string, or a variant of the enum. */
function textValueOf(type, value) {
  const isString = type === 'String' || type.endsWith('str');
  if (isString) {
    return `"${value}"`;
  }
  return `${type}::${pascalOf(value)}`;
}

// --- One page in one flavour ----------------------------------------------

class PageConverter {
  constructor(slug, flavour, constants, file) {
    this.slug = slug;
    this.flavour = flavour;
    this.constants = constants;
    /** The page's component, or `null` while it is not ported. */
    this.file = file;
    this.heading = '';
    this.notes = [];
  }

  note(text) {
    this.notes.push(`${this.flavour}: ${text}`);
  }

  // Inline content

  /** `orientation='vertical'` as the flavour writes it, from the type the
   * component gives the prop. */
  attributeSnippet({ text, component, name, value, isText }) {
    const isHtml = HTML_ATTRIBUTES.includes(name);
    if (isHtml) {
      return this.written(name, `"${value}"`);
    }
    let components = [component];
    if (component === undefined) {
      components = this.file?.components() ?? [];
    }
    const rustName = snakeOf(name);
    const props = components.flatMap((candidate) => this.file?.propsOf(candidate) ?? []);
    const prop = props.find((candidate) => candidate.name === rustName);
    if (prop === undefined) {
      // Left as ndekoui writes it, for the report to list.
      return text;
    }
    const type = innerTypeOf(prop.type);
    let written = value;
    const isWholeFloat = /^f(?:32|64)$/.test(type) && !value.includes('.');
    if (isWholeFloat) {
      written = `${value}.0`;
    }
    if (isText) {
      written = textValueOf(type, value);
    }
    const snippet = this.written(rustName, written);
    if (component === undefined) {
      return snippet;
    }
    return `${component} ${snippet}`;
  }

  written(name, value) {
    if (this.flavour === 'leptos') {
      return `${name}=${value}`;
    }
    return `${name}: ${value}`;
  }

  /** A piece of code in a sentence: a prop's or a hook's name in snake case,
   * and an attribute as the flavour writes it. */
  codeOf(text) {
    const isCamelCase = /^[a-z]+(?:[A-Z][a-zA-Z0-9]*)+$/.test(text);
    if (isCamelCase) {
      const name = snakeOf(text);
      const isUnknown = this.file !== null && !this.file.has(name);
      if (isUnknown) {
        this.note(`\`${name}\` is not in the component's file`);
      }
      return name;
    }
    const isComponentName = /^(?:[A-Z][a-z0-9]+){2,}$/.test(text);
    if (isComponentName && this.file !== null && !this.file.has(text)) {
      this.note(`\`${text}\` is not in the component's file`);
    }
    const attribute = /^(?:([A-Z]\w*) )?([a-zA-Z-]+)=(?:'([^']*)'|\{(true|false|-?[\d.]+)\})$/.exec(text);
    if (attribute === null) {
      return text;
    }
    const [, component, name, word, constant] = attribute;
    const isText = word !== undefined;
    return this.attributeSnippet({ text, component, name, value: word ?? constant, isText });
  }

  inlineOf(node) {
    switch (node.type) {
      case 'text':
        return { kind: 'text', text: node.value.replace(/\s*\n\s*/g, ' ') };
      case 'inlineCode':
        return { kind: 'code', text: this.codeOf(node.value) };
      case 'strong':
        return { kind: 'strong', children: this.inlinesOf(node.children) };
      case 'link':
        return { kind: 'link', href: node.url, children: this.inlinesOf(node.children) };
      case 'break':
        return { kind: 'break' };
      case 'mdxJsxTextElement':
        if (node.name === 'br') {
          return { kind: 'break' };
        }
        throw new Error(`unknown element in a sentence: <${node.name}>`);
      default:
        throw new Error(`unknown inline node: ${node.type}`);
    }
  }

  inlinesOf(nodes) {
    return nodes.map((node) => this.inlineOf(node));
  }

  // Headings

  headingOf(node, level) {
    const written = textOf(node).trim();
    const id = headingIdOf(written.replace(/\s*\n\s*/g, ' '));
    const children = this.inlinesOf(node.children);
    for (const inline of children) {
      const isText = inline.kind === 'text';
      if (isText) {
        inline.text = inline.text.replace(/\b(?:use|on)[A-Z]\w*/g, snakeOf);
      }
    }
    const label = children.map((inline) => inline.text ?? '').join('');
    return { level, id, label: label.trim(), children };
  }

  /** A step of an installation: ndekoui draws it as a numbered `h3`. Its
   * text is drawn without the paragraph MDX puts around a text on a line of
   * its own, which would move it away from its number. */
  stepOf(node) {
    const [first] = node.children;
    let source = node;
    if (first?.type === 'paragraph') {
      source = first;
    }
    const { id, label, children } = this.headingOf(source, 3);
    return { kind: 'step', id, label, children };
  }

  // Tables

  descriptionsOf(table) {
    const [head, ...rows] = table.children;
    const titles = head.children.map(textOf);
    const nameAt = titles.findIndex((title) => title !== 'Component');
    const descriptionAt = titles.indexOf('Description');
    const descriptions = new Map();
    for (const row of rows) {
      const name = snakeOf(textOf(row.children[nameAt]).trim());
      descriptions.set(name, row.children[descriptionAt]);
    }
    return { titles, descriptions };
  }

  /** The component or the struct a table is about: the one the heading above
   * it names, or the page's own. */
  subjectsOf(titles, table) {
    const names = this.file.names();
    if (titles[0] === 'Component') {
      const cells = table.children.slice(1).map((row) => textOf(row.children[0]));
      const distinct = [...new Set(cells)];
      return distinct.filter((name) => names.includes(name));
    }
    const given = TABLE_SOURCES[this.slug]?.[this.heading];
    if (given !== undefined) {
      return [given];
    }
    const wanted = [this.heading, this.slug].map(comparableOf);
    for (const candidate of wanted) {
      const name = names.find((known) => comparableOf(known) === candidate);
      if (name !== undefined) {
        return [name];
      }
    }
    return [];
  }

  rowOf(declaration, titles, subject, descriptions) {
    const described = descriptions.get(declaration.name);
    const cells = {
      Component: [{ kind: 'text', text: subject }],
      Type: [{ kind: 'text', text: declaration.type }],
      Default: [{ kind: 'text', text: declaration.value }],
      Description: this.inlinesOf(described?.children ?? parseInline(declaration.docs)),
    };
    const name = [{ kind: 'text', text: declaration.name }];
    return titles.map((title) => cells[title] ?? name);
  }

  declarationsOf(subject) {
    if (METHOD_SOURCES.has(subject)) {
      return this.file.methodsOf(subject) ?? [];
    }
    return this.file.propsOf(subject) ?? this.file.fieldsOf(subject) ?? this.file.variantFieldsOf(subject) ?? [];
  }

  tableOf(node) {
    const { titles, descriptions } = this.descriptionsOf(node);
    if (this.file === null) {
      // Nothing to read yet: the page waits for its component. The texts are
      // still read, so an unknown mark stops the converter today.
      for (const cell of descriptions.values()) {
        this.inlinesOf(cell.children);
      }
      return [];
    }
    const subjects = this.subjectsOf(titles, node);
    const rows = [];
    const found = new Set();
    for (const subject of subjects) {
      const declarations = this.declarationsOf(subject);
      for (const declaration of declarations) {
        found.add(declaration.name);
        rows.push(this.rowOf(declaration, titles, subject, descriptions));
      }
    }
    if (rows.length === 0) {
      this.note(`no Rust source for the table under "${this.heading}", left out`);
      return [];
    }
    for (const name of descriptions.keys()) {
      if (!found.has(name)) {
        this.note(`${subjects.join(', ')} has no \`${name}\`, which ndekoui lists`);
      }
    }
    return [{ kind: 'table', titles, rows }];
  }

  // Blocks

  codeBlockOf(attributes) {
    const { filePath, code, lang = 'tsx', className = '', ...others } = attributes;
    this.refuse('CodeBlock', others);
    if (filePath === undefined) {
      return { kind: 'code', code, language: lang, className };
    }
    const component = COMPONENT_PATH.exec(filePath);
    if (component === null) {
      throw new Error(`<CodeBlock> shows ${filePath}, which is not a core component`);
    }
    return { kind: 'source', file: `core/${rustFileOf(component[1])}` };
  }

  previewOf(attributes) {
    const { filePath, hasReTrigger = false, classNameComponentContainer = '', ...others } = attributes;
    this.refuse('ComponentCodePreview', others);
    const example = path.basename(filePath, '.tsx');
    const folder = this.slug.replaceAll('-', '_');
    return {
      kind: 'preview',
      example,
      title: sentenceOf(example),
      file: `docs/${folder}/${rustFileOf(example)}`,
      className: classNameComponentContainer,
      isReplayable: hasReTrigger,
    };
  }

  refuse(name, attributes) {
    const unknown = Object.keys(attributes);
    if (unknown.length > 0) {
      throw new Error(`<${name}> has unknown attributes: ${unknown.join(', ')}`);
    }
  }

  /** The two ways to install a component, one per tab. */
  installTabsOf(node) {
    const contents = {};
    for (const child of this.elementsIn(node)) {
      if (child.name === 'TabsList') {
        continue;
      }
      const { value } = attributesOf(child, this.constants);
      const isKnown = child.name === 'TabsContent' && ['cli', 'manual'].includes(value);
      if (!isKnown) {
        throw new Error(`unknown part of the installation tabs: <${child.name}>`);
      }
      contents[value] = this.blocksOf(child.children);
    }
    return { kind: 'tabs', cli: contents.cli, manual: contents.manual };
  }

  /** The elements of a node, those on a line of their own included, which
   * the parser puts in a paragraph. */
  elementsIn(node) {
    const nodes = node.children.flatMap((child) => {
      if (child.type === 'paragraph') {
        return child.children;
      }
      return [child];
    });
    return nodes.filter((child) => child.type.startsWith('mdxJsx'));
  }

  elementOf(node) {
    const attributes = attributesOf(node, this.constants);
    switch (node.name) {
      case 'ComponentCodePreview':
        return this.previewOf(attributes);
      case 'CodeBlock':
        return this.codeBlockOf(attributes);
      case 'InstallationCli':
        return { kind: 'install', item: motionItemOf(attributes.value) };
      case 'Steps':
        return { kind: 'steps', children: this.blocksOf(node.children) };
      case 'Step':
        return this.stepOf(node);
      case 'Tabs':
        return this.installTabsOf(node);
      default:
        throw new Error(`unknown element: <${node.name}>`);
    }
  }

  /** The elements of a paragraph that holds nothing else: MDX draws them
   * without the paragraph. */
  loneElementsOf(node) {
    const drawn = node.children.filter((child) => {
      const isBlank = child.type === 'text' && child.value.trim() === '';
      return !isBlank;
    });
    const areElements = drawn.every((child) => child.type === 'mdxJsxTextElement');
    if (!areElements) {
      return [];
    }
    return drawn;
  }

  itemOf(node) {
    const [paragraph, ...others] = node.children;
    const isPlain = paragraph?.type === 'paragraph' && others.length === 0;
    if (!isPlain) {
      throw new Error('a list item holds more than a sentence');
    }
    return this.inlinesOf(paragraph.children);
  }

  blockOf(node) {
    switch (node.type) {
      case 'mdxjsEsm':
        return [];
      case 'heading': {
        this.heading = textOf(node).trim();
        return [{ kind: 'heading', ...this.headingOf(node, node.depth) }];
      }
      case 'paragraph': {
        const elements = this.loneElementsOf(node);
        if (elements.length > 0) {
          return elements.map((element) => this.elementOf(element));
        }
        return [{ kind: 'paragraph', children: this.inlinesOf(node.children) }];
      }
      case 'list': {
        if (node.ordered) {
          throw new Error('an ordered list');
        }
        return [{ kind: 'list', items: node.children.map((item) => this.itemOf(item)) }];
      }
      case 'table':
        return this.tableOf(node);
      case 'mdxJsxFlowElement':
        return [this.elementOf(node)];
      default:
        throw new Error(`unknown node: ${node.type}`);
    }
  }

  blocksOf(nodes) {
    return nodes.flatMap((node) => this.blockOf(node));
  }

  /** Whether a heading names a part the Rust component does not have. */
  isMissingPart(heading) {
    const isPartName = heading.level === 3 && /^[A-Z][a-z0-9]+(?:[A-Z][a-z0-9]*)+$/.test(heading.label);
    if (this.file === null || !isPartName) {
      return false;
    }
    const names = this.file.names().map(comparableOf);
    return !names.includes(comparableOf(heading.label));
  }

  /** The page's blocks, each heading's own under it: a section that shows
   * examples is one block, drawn when the gallery has one of them. */
  pageOf(root) {
    const sections = [];
    for (const block of this.blocksOf(root.children)) {
      const startsSection = block.kind === 'heading' || sections.length === 0;
      if (startsSection) {
        sections.push([]);
      }
      sections.at(-1).push(block);
    }
    return sections.flatMap((section) => {
      const [first] = section;
      const isMissing = first.kind === 'heading' && this.isMissingPart(first);
      if (isMissing) {
        this.note(`${first.label} is not in Rust, its section is left out`);
        return [];
      }
      const isExample = first.level === 3 && section.some((block) => block.kind === 'preview');
      if (isExample) {
        return [{ kind: 'example', children: section }];
      }
      return section;
    });
  }
}

// --- The pages ------------------------------------------------------------

function overriddenText(text, slug, flavour) {
  let corrected = text;
  for (const override of OVERRIDES) {
    const isForPage = override.page === slug || override.page === EVERY_PAGE;
    if (!isForPage || !corrected.includes(override.find)) {
      continue;
    }
    overridesUsed.add(override);
    const replacement = override.replace[flavour] ?? override.replace;
    corrected = corrected.replaceAll(override.find, replacement);
  }
  return corrected;
}

/** The credits are in THIRD_PARTY_NOTICES.md, for the whole library. */
const CREDITS_SECTION = /^## Credits?\n[\s\S]*?(?=^## |(?![\s\S]))/m;

function metadataTitleOf(text, slug) {
  const match = /title: '(.*) - ndekoui'/.exec(text);
  if (match === null) {
    throw new Error(`the page ${slug} has no title ending in "${TITLE_SUFFIX}"`);
  }
  return match[1];
}

async function convertPage(slug) {
  const original = fs.readFileSync(path.join(DOCS, slug, 'page.mdx'), 'utf8');
  const title = metadataTitleOf(original, slug);
  let source = original;
  const ownPage = OWN_PAGES[slug];
  if (ownPage !== undefined) {
    source = fs.readFileSync(path.join(HERE, ownPage), 'utf8');
  }
  const isComponentPage = source.includes('<ComponentCodePreview');
  const sides = {};
  const notes = [];
  for (const flavour of ['leptos', 'dioxus']) {
    let file = null;
    if (isComponentPage) {
      file = RustFile.open(flavour, rustFileOf(slug));
    }
    const text = overriddenText(source, slug, flavour);
    const root = parseMdx(text.replace(CREDITS_SECTION, ''));
    const constants = await constantsOf(root, slug);
    const converter = new PageConverter(slug, flavour, constants, file);
    const blocks = converter.pageOf(root);
    sides[flavour] = { blocks, isPorted: !isComponentPage || file !== null };
    notes.push(...converter.notes, ...leftoversOf(blocks).map((text) => `${flavour}: leftover "${text}"`));
  }
  return { slug, title, notes, leptos: sides.leptos, dioxus: sides.dioxus };
}

/** The texts of the blocks that still speak of React. A code block is Rust
 * or a command, and is read too. */
function leftoversOf(value) {
  if (typeof value === 'string') {
    return [value].filter((text) => LEFTOVER.test(text));
  }
  if (typeof value !== 'object' || value === null) {
    return [];
  }
  return Object.values(value).flatMap(leftoversOf);
}

function pageSlugs() {
  const entries = fs.readdirSync(DOCS, { withFileTypes: true });
  const folders = entries.filter((entry) => entry.isDirectory());
  const names = folders.map((entry) => entry.name).sort();
  const pages = names.filter((name) => fs.existsSync(path.join(DOCS, name, 'page.mdx')));
  return ['', ...pages];
}

function slugOf(href) {
  return href.slice(DOCS_ROUTE.length).replace(/^\//, '');
}

async function navigation() {
  const file = path.join(DOCS, 'navigation.ts');
  const { NAVIGATION } = await import(pathToFileURL(file).href);
  return NAVIGATION.map((group) => ({
    name: group.name,
    items: group.children.map((item) => ({
      name: item.name,
      slug: slugOf(item.href),
      isNew: item.isNew === true,
      isUpdated: item.isUpdated === true,
    })),
  }));
}

function checkOverrides() {
  const unused = OVERRIDES.filter((override) => !overridesUsed.has(override));
  if (unused.length > 0) {
    const texts = unused.map((override) => `  ${override.page}: ${override.find}`);
    throw new Error(`ndekoui no longer says:\n${texts.join('\n')}`);
  }
}

function report(pages) {
  const isVerbose = process.argv.includes('--verbose');
  for (const page of pages) {
    const isPorted = page.leptos.isPorted && page.dioxus.isPorted;
    const isListed = isPorted || isVerbose;
    if (isListed && page.notes.length > 0) {
      console.log(`${page.slug || 'index'}\n  ${page.notes.join('\n  ')}`);
    }
  }
  const ported = pages.filter((page) => page.leptos.isPorted && page.dioxus.isPorted);
  console.log(`${pages.length} pages, ${ported.length} ready`);
}

const pages = [];
for (const slug of pageSlugs()) {
  try {
    pages.push(await convertPage(slug));
  } catch (error) {
    throw new Error(`app/docs/${slug}/page.mdx: ${error.message}`, { cause: error });
  }
}
checkOverrides();
const groups = await navigation();
fs.writeFileSync(OUTPUT, rustOf(groups, pages.map((page) => ({
  slug: page.slug,
  title: `${page.title}${TITLE_SUFFIX}`,
  isPorted: { leptos: page.leptos.isPorted, dioxus: page.dioxus.isPorted },
  blocks: byFlavour(page.leptos.blocks, page.dioxus.blocks),
}))));
execFileSync('rustfmt', ['--edition', '2024', OUTPUT]);
report(pages);
