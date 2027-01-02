// Asks the same questions to the Rust program and to the online MCP server, and
// prints every answer that differs.
// Usage: node tools/mcp/compare.mjs <ndekoui program> <address of the server>
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { isDeepStrictEqual } from 'node:util';
import { fileURLToPath } from 'node:url';

import { startProgram } from './program.mjs';

const REGISTRY = fileURLToPath(new URL('../../dist/r/rs', import.meta.url));
const KINDS = ['primitive', 'component', 'block', 'template', 'motion', 'lib'];
const SHOWN_LENGTH = 400;
// One item in so many is read in full.
const ITEM_STEP = 12;
const AT_ONCE = 8;

const [, , programPath, address] = process.argv;
const { items } = JSON.parse(readFileSync(`${REGISTRY}/leptos/index.json`, 'utf8'));

function searches() {
  const queries = ['date range picker', 'login form', 'signin SIGNUP', 'sidebar with user menu', 'no crypto chart', 'Kanban', 'café', 'a', 'x', '  ', '!!', 'no such thing', 'button button', 'card a card', 'ai', 'ÉLÈVE', 'İstanbul', '1'];
  const categories = new Set(items.flatMap((item) => item.categories));
  queries.push(...categories);
  for (const [place, { title, name, description }] of items.entries()) {
    if (place % ITEM_STEP === 0) {
      queries.push(title, name.slice(0, 5), description.split(' ').slice(0, 2).join(' '));
    }
  }
  const asked = [];
  for (const query of queries.filter(Boolean)) {
    asked.push(['search_items', { query, limit: 50 }]);
  }
  for (const kind of KINDS) {
    asked.push(['search_items', { query: 'button', kind }], ['search_items', { query: 'card', kind, limit: 3 }]);
    asked.push(['search_items', { query: 'login form', kind }]);
  }
  return asked;
}

function lists() {
  const asked = [];
  for (const kind of KINDS) {
    asked.push(['list_items', { kind }], ['list_items', { kind, offset: 45, limit: 7 }], ['list_items', { kind, offset: 100_000 }]);
  }
  const categories = ['', 'nothing', 'Data display', 'data-display', 'Forms', 'accordion', 'heroes', 'AI', 'application'];
  for (const category of categories) {
    asked.push(['list_items', { kind: 'component', category }], ['list_items', { kind: 'block', category }]);
    asked.push(['list_items', { kind: 'template', category }]);
  }
  return asked;
}

function reads() {
  const asked = [
    ['get_item', { name: ' Button ' }],
    ['get_item', { name: 'nothing' }],
    ['get_item', { name: 'button', file: 'button.rs' }],
    ['get_item', { name: 'button', file: '' }],
    ['get_item', { name: 'button', file: 'other.rs' }],
    ['get_item', { name: 'application-01' }],
    ['get_item', { name: 'application-14' }],
    ['get_install_command', { names: ['button', 'Accordion-01'] }],
    ['get_install_command', { names: ['button', 'nothing', 'no-more'] }],
    ['get_theme', {}],
    ['list_categories', {}],
  ];
  for (const [place, { name }] of items.entries()) {
    if (place % ITEM_STEP === 0) {
      asked.push(['get_item', { name }]);
    }
  }
  return asked;
}

function guidelines() {
  const sections = [undefined, null, '', 'all', 'ALL', '7', 'motion', 'Type', '12', '13', 'nothing', '!!'];
  return sections.map((section) => ['get_design_guidelines', { section }]);
}

// Both refuse these, each in its own words.
const REFUSED = [
  ['search_items', { framework: 'leptos' }],
  ['search_items', { framework: 'leptos', query: '' }],
  ['search_items', { framework: 'leptos', query: 'a', limit: 51 }],
  ['search_items', { framework: 'leptos', query: 'a', limit: 1.5 }],
  ['search_items', { framework: 'leptos', query: 'a', kind: 'page' }],
  ['search_items', { framework: 'vue', query: 'a' }],
  ['search_items', { query: 'a' }],
  ['list_items', { framework: 'leptos' }],
  ['list_items', { framework: 'leptos', kind: 'lib', offset: -1 }],
  ['get_install_command', { framework: 'leptos', names: [] }],
  ['get_item', { framework: 'leptos', name: 'a'.repeat(121) }],
  ['get_theme', { framework: 7 }],
  ['get_design_guidelines', { section: 'a'.repeat(81) }],
];

const program = await startProgram(resolve(programPath), REGISTRY);

// The server limits the calls of one address, so each question has its own.
function addressOf(id) {
  return `10.0.${Math.floor(id / 256)}.${id % 256}`;
}

let lastId = 0;
async function askOnline(method, params) {
  lastId += 1;
  const response = await fetch(address, {
    method: 'POST',
    headers: {
      'content-type': 'application/json',
      accept: 'application/json, text/event-stream',
      'cf-connecting-ip': addressOf(lastId),
    },
    body: JSON.stringify({ jsonrpc: '2.0', id: lastId, method, params }),
  });
  const body = await response.text();
  const line = body.split('\n').find((one) => one.startsWith('data: {'));
  return JSON.parse(line?.slice('data: '.length) ?? body);
}

function comparable(answer) {
  const text = JSON.stringify(answer.result ?? answer.error);
  return JSON.parse(text.replaceAll(` --registry ${REGISTRY}`, ''));
}

let asked = 0;
let differences = 0;

function report(question, local, online) {
  differences += 1;
  console.log(`\n${JSON.stringify(question)}`);
  console.log(`  program: ${JSON.stringify(local).slice(0, SHOWN_LENGTH)}`);
  console.log(`  online:  ${JSON.stringify(online).slice(0, SHOWN_LENGTH)}`);
}

async function compare(method, params) {
  const local = comparable(await program.ask(method, params));
  const online = comparable(await askOnline(method, params));
  asked += 1;
  if (!isDeepStrictEqual(local, online)) {
    report(params, local, online);
  }
}

const questions = guidelines();
for (const framework of ['leptos', 'dioxus', 'gpui']) {
  for (const [name, args] of [...searches(), ...lists(), ...reads()]) {
    questions.push([name, { ...args, framework }]);
  }
}
while (questions.length > 0) {
  const batch = questions.splice(0, AT_ONCE);
  await Promise.all(batch.map(([name, args]) => compare('tools/call', { name, arguments: args })));
}
await compare('prompts/list', {});
await compare('prompts/get', { name: 'build_page', arguments: { page: 'a $& page' } });
await compare('prompts/get', { name: 'rebuild_screen', arguments: { screen: 'the settings' } });

function isRefusal(answer) {
  return Boolean(answer.error || answer.result.isError);
}

for (const [name, args] of REFUSED) {
  const params = { name, arguments: args };
  const local = await program.ask('tools/call', params);
  const online = await askOnline('tools/call', params);
  asked += 1;
  const areRefused = isRefusal(local) && isRefusal(online);
  if (!areRefused) {
    report(params, local, online);
  }
}

program.stop();
console.log(`${asked} questions, ${differences} different answers`);
process.exitCode = Number(differences > 0);
