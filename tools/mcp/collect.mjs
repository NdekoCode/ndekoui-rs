// Writes host/mcp/answers.json: what the online MCP server says, as the Rust
// program says it.
// Usage: node tools/mcp/collect.mjs <ndekoui program>
import { readFileSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

import { startProgram } from './program.mjs';

const ROOT = fileURLToPath(new URL('../..', import.meta.url));
const REGISTRY = `${ROOT}dist/r/rs`;
const ANSWERS = `${ROOT}host/mcp/answers.json`;
const PAGES = `${ROOT}gallery/pages.json`;
const MOTION_PAGE = /^\/components\/[^/]+\/(motion-[^/]+)$/;
const FRAMEWORKS = ['leptos', 'dioxus', 'gpui'];
const KINDS = ['primitive', 'component', 'block', 'template', 'motion', 'lib'];
const PAGE_SIZE = 200;

// The program knows the project it runs in. The online server has none.
const LOCAL_DEFAULT = 'Defaults to the framework of the project the server runs in.';
const ONLINE_DEFAULT = 'Needed unless the address of the server ends with ?framework=leptos, ?framework=dioxus or ?framework=gpui.';
const LOCAL_INSTRUCTION = 'Each tool reads the framework of the project the server runs in, unless the call names one.';
const ONLINE_INSTRUCTION =
  'Read the framework of the project in its Cargo.toml and name it in each call, unless the address of the server names it. When the ndekoui command is missing, `cargo install ndekoui` installs it, and `npx ndekoui` runs it without an install.';

function reworded(text, from, to) {
  if (!text.includes(from)) {
    throw new Error(`The program no longer says "${from}"`);
  }
  return text.replaceAll(from, to);
}

const program = await startProgram(resolve(process.argv[2]), REGISTRY);

async function result(method, params) {
  const answer = await program.ask(method, params);
  const isRefused = answer.error || answer.result.isError;
  if (isRefused) {
    throw new Error(`${method} ${JSON.stringify(params)}: ${JSON.stringify(answer)}`);
  }
  return answer.result;
}

async function toolText(name, args) {
  const { content } = await result('tools/call', { name, arguments: args });
  return content[0].text;
}

async function itemsOf(framework) {
  const items = [];
  for (const kind of KINDS) {
    let offset = 0;
    while (offset !== undefined) {
      const text = await toolText('list_items', { framework, kind, offset, limit: PAGE_SIZE });
      const page = JSON.parse(text);
      items.push(...page.items);
      offset = page.nextOffset;
    }
  }
  // Equal search results keep the order of the registry.
  const index = JSON.parse(readFileSync(`${REGISTRY}/${framework}/index.json`, 'utf8'));
  const names = index.items.map((item) => item.name);
  const places = new Map(names.map((name, place) => [name, place]));
  items.sort((first, second) => places.get(first.name) - places.get(second.name));
  if (items.length !== names.length) {
    throw new Error(`${framework}: ${items.length} items listed out of ${names.length}`);
  }
  return { homepage: index.homepage, items };
}

async function frameworkAnswers(framework) {
  const theme = await toolText('get_theme', { framework });
  return {
    ...(await itemsOf(framework)),
    categories: await toolText('list_categories', { framework }),
    theme: reworded(theme, ` --registry ${REGISTRY}`, ''),
  };
}

async function guidelines() {
  const overview = await toolText('get_design_guidelines', {});
  const sections = [];
  for (const [, number, title] of overview.matchAll(/^(\d+)\. (.+)$/gm)) {
    const text = await toolText('get_design_guidelines', { section: number });
    sections.push({ number, title, text });
  }
  return {
    overview,
    all: await toolText('get_design_guidelines', { section: 'all' }),
    sections,
  };
}

// The registry does not name the group of a motion item, and its page does.
function motionPages() {
  const pages = {};
  for (const { path } of JSON.parse(readFileSync(PAGES, 'utf8'))) {
    const found = MOTION_PAGE.exec(path);
    if (found) {
      pages[found[1]] = path;
    }
  }
  return pages;
}

async function promptsWithTexts() {
  const { prompts } = await result('prompts/list');
  for (const prompt of prompts) {
    const [{ name }] = prompt.arguments;
    const answer = await result('prompts/get', { name: prompt.name, arguments: { [name]: '{asked}' } });
    prompt.text = answer.messages[0].content.text;
  }
  return prompts;
}

const { tools } = await result('tools/list');
const frameworks = {};
for (const framework of FRAMEWORKS) {
  frameworks[framework] = await frameworkAnswers(framework);
}
const install = await toolText('get_install_command', { framework: 'leptos', names: ['button'] });
const { serverInfo, instructions } = program.opened;
const answers = {
  serverInfo,
  instructions: reworded(instructions, LOCAL_INSTRUCTION, ONLINE_INSTRUCTION),
  tools: JSON.parse(reworded(JSON.stringify(tools), LOCAL_DEFAULT, ONLINE_DEFAULT)),
  prompts: await promptsWithTexts(),
  installNote: JSON.parse(install).note,
  guidelines: await guidelines(),
  motionPages: motionPages(),
  frameworks,
};
program.stop();
writeFileSync(ANSWERS, JSON.stringify(answers));
const counts = FRAMEWORKS.map((framework) => `${frameworks[framework].items.length} ${framework}`);
console.log(`${ANSWERS}: ${counts.join(' and ')} items`);
