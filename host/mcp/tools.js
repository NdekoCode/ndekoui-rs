import answers from './answers.json' with { type: 'json' };
import { itemsFound, searchRecordOf } from './search.js';
import { wordsJoined } from './words.js';

// The online edition of the tools in cli/src/mcp. tools/mcp/compare.mjs checks
// that both answer alike.
const SOURCE_BUDGET = 60_000;
const LANGUAGES = { rs: 'rust', css: 'css', toml: 'toml', json: 'json', svg: 'svg' };
const TITLES = { leptos: 'Leptos', dioxus: 'Dioxus', gpui: 'GPUI' };

const HELD_HINT = 'Call get_item again with file set to one of filesNotSent to read it.';
const NO_MATCH_HINT = 'No match. Try fewer or broader words, or call list_items to browse.';
const PARTIAL_HINT = 'No item has every word. These have the most of them.';
const CATEGORY_HINT = 'Nothing in that category. Call list_categories for the slugs.';

// Prepared once, when Cloudflare starts the Worker, and not at each call.
const catalogues = {};
for (const [framework, { homepage, items, categories, theme }] of Object.entries(answers.frameworks)) {
  catalogues[framework] = {
    framework,
    homepage,
    items,
    categories,
    theme,
    byName: new Map(items.map((item) => [item.name, item])),
    records: items.map(searchRecordOf),
    familyOf: familiesOf(categories),
  };
}

function familiesOf(categories) {
  const { families } = JSON.parse(categories).components;
  const familyOf = new Map();
  for (const family of families) {
    for (const { slug } of family.categories) {
      familyOf.set(slug, wordsJoined(family.name, '-'));
    }
  }
  return familyOf;
}

export class Refusal extends Error {}

function catalogueOf(framework) {
  const catalogue = catalogues[framework];
  if (!catalogue) {
    throw new Refusal(
      'Pass framework, leptos, dioxus or gpui: the one the Cargo.toml of the project depends on. The address of the server can also name it, as in https://rs.ndekocode.dev/mcp?framework=leptos.',
    );
  }
  return catalogue;
}

function text(value) {
  return { type: 'text', text: value };
}

function json(value) {
  return [text(JSON.stringify(value))];
}

function addCommand(framework, names) {
  return `ndekoui add ${names.join(' ')} --flavour ${framework}`;
}

function searchItems({ framework, query, kind, limit = 10 }) {
  const catalogue = catalogueOf(framework);
  let { records } = catalogue;
  if (kind) {
    records = records.filter(({ item }) => item.kind === kind);
  }
  const { found, isPartial } = itemsFound(records, query);
  const answer = { framework, query, total: found.length, items: found.slice(0, limit) };
  if (found.length === 0) {
    answer.hint = NO_MATCH_HINT;
  } else if (isPartial) {
    answer.hint = PARTIAL_HINT;
  }
  return json(answer);
}

function isInCategory(item, wanted, familyOf) {
  if (item.category === wanted) {
    return true;
  }
  const isComponent = item.kind === 'component';
  return isComponent && familyOf.get(item.category) === wanted;
}

function listItems({ framework, kind, category, offset = 0, limit = 50 }) {
  const { items, familyOf } = catalogueOf(framework);
  let listed = items.filter((item) => item.kind === kind);
  if (category) {
    const wanted = wordsJoined(category, '-');
    listed = listed.filter((item) => isInCategory(item, wanted, familyOf));
  }
  const total = listed.length;
  const answer = { framework, kind, category: category ?? undefined, total };
  if (total === 0) {
    answer.items = [];
    answer.hint = `The ${TITLES[framework]} registry has no item of this kind.`;
    if (category) {
      answer.hint = CATEGORY_HINT;
    }
    return json(answer);
  }
  const end = offset + limit;
  answer.offset = offset;
  if (end < total) {
    answer.nextOffset = end;
  }
  answer.items = listed.slice(offset, end);
  return json(answer);
}

function itemNamed(catalogue, name) {
  const wanted = name.trim().toLowerCase();
  return catalogue.byName.get(wanted);
}

function getInstallCommand({ framework, names }) {
  const catalogue = catalogueOf(framework);
  const unknown = names.filter((name) => !itemNamed(catalogue, name));
  if (unknown.length > 0) {
    throw new Refusal(
      `Unknown items for ${TITLES[framework]}: ${unknown.join(', ')}. Call search_items to find their names.`,
    );
  }
  const found = names.map((name) => itemNamed(catalogue, name).name);
  return json({ framework, command: addCommand(framework, found), note: answers.installNote });
}

function previewUrlsOf({ name, kind, category }, homepage) {
  switch (kind) {
    case 'primitive':
      return { previewUrl: `${homepage}/kit#${name}`, fullPageUrl: null };
    case 'component':
      return { previewUrl: `${homepage}/components/${category}#${name}`, fullPageUrl: null };
    case 'block':
    case 'template':
      return {
        previewUrl: `${homepage}/${kind}s/${category}#${name}`,
        fullPageUrl: `${homepage}/view/${kind}s/${category}/${name}`,
      };
    case 'motion':
      return { previewUrl: `${homepage}${answers.motionPages[name]}`, fullPageUrl: null };
    default:
      return { previewUrl: null, fullPageUrl: null };
  }
}

function fileBlock({ target, content }) {
  const extension = target.split('.').at(-1);
  const language = LANGUAGES[extension] ?? '';
  return text(`File: ${target}\n\`\`\`${language}\n${content}\n\`\`\``);
}

function countSent(files) {
  let used = 0;
  let count = 0;
  for (const { content } of files) {
    used += content.length;
    const isFirst = count === 0;
    const fitsBudget = used <= SOURCE_BUDGET;
    const isSent = isFirst || fitsBudget;
    if (!isSent) {
      break;
    }
    count += 1;
  }
  return count;
}

function oneFile({ name, files }, wanted) {
  const isWanted = ({ target, path }) => target === wanted || path === wanted || target.endsWith(`/${wanted}`);
  const file = files.find(isWanted);
  if (!file) {
    const targets = files.map(({ target }) => target);
    throw new Refusal(`${name} has no file "${wanted}". Its files: ${targets.join(', ')}`);
  }
  return [fileBlock(file)];
}

async function getItem({ framework, name, file }, readFile) {
  const { homepage, ...catalogue } = catalogueOf(framework);
  const entry = itemNamed(catalogue, name);
  if (!entry) {
    throw new Refusal(
      `No ndekoui item for ${TITLES[framework]} is named "${name}". Call search_items with what it does, or list_items with a kind, to find its name.`,
    );
  }
  const folder = `/r/rs/${framework}/`;
  const item = await readFile(`${folder}${entry.name}.json`);
  if (file) {
    return oneFile(item, file);
  }
  const sentCount = countSent(item.files);
  const held = item.files.slice(sentCount);
  const prefix = `${homepage}${folder}`;
  const header = {
    framework,
    ...entry,
    type: item.type,
    ...previewUrlsOf(entry, homepage),
    install: addCommand(framework, [entry.name]),
    dependencies: item.dependencies ?? [],
    registryDependencies: item.registryDependencies.map((address) => dependencyName(address, prefix)),
    files: item.files.map(({ target }) => target),
  };
  if (held.length > 0) {
    header.filesNotSent = held.map(({ target, content }) => ({ path: target, characters: content.length }));
    header.hint = HELD_HINT;
  }
  const sent = item.files.slice(0, sentCount);
  return [...json(header), ...sent.map(fileBlock)];
}

function dependencyName(address, prefix) {
  const isOurs = address.startsWith(prefix);
  if (!isOurs) {
    return address;
  }
  return address.slice(prefix.length).replace(/\.json$/, '');
}

function getDesignGuidelines({ section: asked }) {
  const { overview, all, sections } = answers.guidelines;
  if (!asked) {
    return [text(overview)];
  }
  const wanted = wordsJoined(asked, '-');
  if (wanted === 'all') {
    return [text(all)];
  }
  const slugOf = ({ title }) => wordsJoined(title, '-');
  let section = sections.find((one) => one.number === wanted || slugOf(one) === wanted);
  if (!section && wanted) {
    section = sections.find((one) => slugOf(one).startsWith(wanted));
  }
  if (!section) {
    const titles = sections.map(({ number, title }) => `${number}. ${title}`);
    throw new Refusal(`No section matches "${asked}". Sections: ${titles.join(', ')}`);
  }
  return [text(section.text)];
}

export const TOOLS = {
  search_items: searchItems,
  list_items: listItems,
  get_item: getItem,
  get_install_command: getInstallCommand,
  get_theme: ({ framework }) => [text(catalogueOf(framework).theme)],
  get_design_guidelines: getDesignGuidelines,
  list_categories: ({ framework }) => [text(catalogueOf(framework).categories)],
};
