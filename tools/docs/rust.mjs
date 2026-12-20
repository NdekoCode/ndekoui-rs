// Writes the converted pages as Rust data, with the types of
// `gallery/docs/content.rs`.

const HEADER = `//! The pages of ndekoui's documentation.
//! Written by tools/docs/convert.mjs: run it again, never edit it.

use super::content::{Block, ByFlavour, DocsPage, Example, Inline, NavGroup, NavItem};
`;

function isSame(first, second) {
  return JSON.stringify(first) === JSON.stringify(second);
}

function mergedBlock(leptos, dioxus) {
  if (isSame(leptos, dioxus)) {
    return leptos;
  }
  const areContainers = leptos.kind === dioxus.kind && Array.isArray(leptos.children);
  const holdsBlocks = ['example', 'steps'].includes(leptos.kind);
  if (areContainers && holdsBlocks) {
    return { ...leptos, children: byFlavour(leptos.children, dioxus.children) };
  }
  return { kind: 'byFlavour', leptos: [leptos], dioxus: [dioxus] };
}

/** One list of blocks for both flavours, split only where they differ. */
export function byFlavour(leptos, dioxus) {
  if (leptos.length !== dioxus.length) {
    return [{ kind: 'byFlavour', leptos, dioxus }];
  }
  return leptos.map((block, index) => mergedBlock(block, dioxus[index]));
}

function text(value) {
  return JSON.stringify(value);
}

function list(values, write) {
  return `&[${values.map(write).join(', ')}]`;
}

function inline(node) {
  switch (node.kind) {
    case 'text':
      return `Inline::Text(${text(node.text)})`;
    case 'code':
      return `Inline::Code(${text(node.text)})`;
    case 'strong':
      return `Inline::Strong(${inlines(node.children)})`;
    case 'link':
      return `Inline::Link { href: ${text(node.href)}, children: ${inlines(node.children)} }`;
    case 'break':
      return 'Inline::Break';
    default:
      throw new Error(`no Rust form for the inline ${node.kind}`);
  }
}

function inlines(nodes) {
  const drawn = nodes.filter((node) => node.text !== '');
  return list(drawn, inline);
}

function block(node) {
  switch (node.kind) {
    case 'heading':
      return `Block::Heading { level: ${node.level}, id: ${text(node.id)}, label: ${text(node.label)}, children: ${inlines(node.children)} }`;
    case 'step':
      return `Block::Step { id: ${text(node.id)}, label: ${text(node.label)}, children: ${inlines(node.children)} }`;
    case 'paragraph':
      return `Block::Paragraph(${inlines(node.children)})`;
    case 'list':
      return `Block::List(${list(node.items, inlines)})`;
    case 'table':
      return `Block::Table { titles: ${list(node.titles, text)}, rows: ${list(node.rows, (row) => list(row, inlines))} }`;
    case 'code':
      return `Block::Code { code: ${text(node.code)}, language: ${text(node.language)}, class: ${text(node.className)} }`;
    case 'source':
      return `Block::Source { file: ${text(node.file)} }`;
    case 'install':
      return `Block::Install { item: ${text(node.item)} }`;
    case 'tabs':
      return `Block::InstallTabs { cli: ${blocks(node.cli)}, manual: ${blocks(node.manual)} }`;
    case 'steps':
      return `Block::Steps(${blocks(node.children)})`;
    case 'example':
      return `Block::Section(${blocks(node.children)})`;
    case 'preview':
      return `Block::Preview(Example { name: ${text(node.example)}, title: ${text(node.title)}, file: ${text(node.file)}, class: ${text(node.className)}, is_replayable: ${node.isReplayable} })`;
    case 'byFlavour':
      return `Block::ByFlavour(ByFlavour { leptos: ${blocks(node.leptos)}, dioxus: ${blocks(node.dioxus)} })`;
    default:
      throw new Error(`no Rust form for the block ${node.kind}`);
  }
}

function blocks(nodes) {
  return list(nodes, block);
}

function navItem(item) {
  return `NavItem { name: ${text(item.name)}, slug: ${text(item.slug)}, is_new: ${item.isNew}, is_updated: ${item.isUpdated} }`;
}

function navGroup(group) {
  return `NavGroup { name: ${text(group.name)}, items: ${list(group.items, navItem)} }`;
}

function page(entry) {
  const { leptos, dioxus } = entry.isPorted;
  const isPorted = `ByFlavour { leptos: ${leptos}, dioxus: ${dioxus} }`;
  return `DocsPage { slug: ${text(entry.slug)}, title: ${text(entry.title)}, is_ported: ${isPorted}, blocks: ${blocks(entry.blocks)} }`;
}

export function rustOf(groups, pages) {
  return `${HEADER}
/// The groups of the side navigation, in ndekoui's order.
pub static NAVIGATION: &[NavGroup] = ${list(groups, navGroup)};

/// Every page, drawn once its component and its examples are ported.
pub static PAGES: &[DocsPage] = ${list(pages, page)};
`;
}
