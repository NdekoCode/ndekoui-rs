// Reads an MDX page of ndekoui with the parser its own site uses: remark
// with the MDX and GitHub tables extensions, from ndekoui's node_modules.
import { createRequire } from 'node:module';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

import { NDEKOUI, ndekouiRequire } from '../translate/paths.mjs';

/** pnpm keeps a package's own dependencies out of the project's reach, so
 * each step resolves from the package before it. */
const loaderRequire = createRequire(ndekouiRequire.resolve('@mdx-js/loader'));
const mdxRequire = createRequire(loaderRequire.resolve('@mdx-js/mdx'));

async function defaultOf(require, name) {
  const file = require.resolve(name);
  const module = await import(pathToFileURL(file).href);
  return module.default ?? module;
}

const { unified } = await defaultOf(mdxRequire, 'unified');
const remarkParse = await defaultOf(mdxRequire, 'remark-parse');
const remarkMdx = await defaultOf(mdxRequire, 'remark-mdx');
const remarkGfm = await defaultOf(ndekouiRequire, 'remark-gfm');

const mdxParser = unified().use(remarkParse).use(remarkGfm).use(remarkMdx);
const markdownParser = unified().use(remarkParse).use(remarkGfm);

export function parseMdx(text) {
  return mdxParser.parse(text);
}

/** The nodes of a line of markdown, such as a Rust doc comment. */
export function parseInline(text) {
  const root = markdownParser.parse(text);
  const [paragraph] = root.children;
  if (paragraph === undefined) {
    return [];
  }
  return paragraph.children;
}

/** The text of a constant expression: a string, or a template with nothing
 * to fill in. `undefined` for any other. */
function constantOf(expression) {
  if (expression.type === 'Literal') {
    return expression.value;
  }
  const isPlainTemplate = expression.type === 'TemplateLiteral' && expression.expressions.length === 0;
  if (isPlainTemplate) {
    return expression.quasis[0].value.cooked;
  }
  return undefined;
}

/** The constants a page can name in its JSX: those it exports, and those it
 * imports from a file beside it. */
export async function constantsOf(root, slug) {
  const constants = new Map();
  const modules = root.children.filter((node) => node.type === 'mdxjsEsm');
  for (const statement of modules.flatMap((node) => node.data.estree.body)) {
    if (statement.type === 'ExportNamedDeclaration') {
      for (const declaration of statement.declaration.declarations) {
        constants.set(declaration.id.name, constantOf(declaration.init));
      }
      continue;
    }
    const isCodeImport = statement.type === 'ImportDeclaration' && statement.source.value.endsWith('-code');
    if (!isCodeImport) {
      continue;
    }
    const file = path.join(NDEKOUI, 'app/docs', slug, `${statement.source.value}.ts`);
    const module = await import(pathToFileURL(file).href);
    for (const specifier of statement.specifiers) {
      constants.set(specifier.local.name, module[specifier.imported.name]);
    }
  }
  return constants;
}

/** The attributes of a JSX element, by name. A bare attribute is `true`; one
 * that draws an element, such as `component`, is left out. */
export function attributesOf(node, constants) {
  const attributes = {};
  for (const attribute of node.attributes) {
    if (attribute.type !== 'mdxJsxAttribute') {
      throw new Error(`<${node.name}> spreads its attributes`);
    }
    const { name, value } = attribute;
    if (value === null || value === undefined) {
      attributes[name] = true;
      continue;
    }
    if (typeof value === 'string') {
      attributes[name] = value;
      continue;
    }
    const { expression } = value.data.estree.body[0];
    if (expression.type === 'JSXElement') {
      continue;
    }
    let constant = constantOf(expression);
    if (expression.type === 'Identifier') {
      constant = constants.get(expression.name);
    }
    if (constant === undefined) {
      throw new Error(`<${node.name}> gives ${name} a value that is not constant`);
    }
    attributes[name] = constant;
  }
  return attributes;
}

/** The text a node draws, its marks dropped. */
export function textOf(node) {
  if (typeof node.value === 'string') {
    return node.value;
  }
  const children = node.children ?? [];
  return children.map(textOf).join('');
}
