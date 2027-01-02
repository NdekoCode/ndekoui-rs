// Writes gallery/pages.json: the address, the title and the description of each
// page of the site, read from the site itself, which a local server shows.
// `cargo xtask build-site` turns each entry into a page of its own.
// The site must be fresh from build-site, before prerender.mjs fills its pages.
// Usage: node collect.mjs <local site> (PLAYWRIGHT_FROM names a folder that has playwright-core)
import { writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import path from 'node:path';

const require = createRequire(process.env.PLAYWRIGHT_FROM ?? import.meta.url);
const { chromium } = require('playwright-core');

const OUT = path.join(import.meta.dirname, '../../gallery/pages.json');
const PAGES_AT_ONCE = 6;
const READY_WITHIN_MS = 10_000;
const SETTLE_MS = 60;
const LISTED_SETTLE_MS = 800;
const MEDIA = /\.(mp4|m4a|jpg|webp|png)$/;
const FILE = /\.\w{2,5}$/;
const FULL_PAGE = '/view/';
const PRESENTED = '/present';
const GROUP = /^\/(blocks|templates)\/([^/]+)$/;
const DESCRIPTION_LENGTH = 300;
const HOME_DESCRIPTION =
  'Free, open-source Rust components for Leptos, Dioxus and GPUI: components, blocks and templates that animate every change of state, built with Tailwind CSS 4 and installed with cargo.';

const base = process.argv[2];
const pages = new Map();
const queue = ['/'];
const seen = new Set(queue);
let visiting = 0;

function add(address) {
  if (seen.has(address)) {
    return;
  }
  seen.add(address);
  queue.push(address);
}

function follow(href) {
  const isInside = href.startsWith('/') && !href.startsWith('//');
  const [address] = href.split(/[?#]/);
  if (!isInside || FILE.test(address)) {
    return;
  }
  add(address);
  if (address.endsWith(PRESENTED)) {
    add(address.slice(0, -PRESENTED.length));
  }
}

// Runs in the page: the first paragraph after the main heading describes it.
function readPage() {
  const heading = document.querySelector('h1');
  let paragraph = null;
  for (let element = heading; element && !paragraph; element = element.parentElement) {
    let next = element.nextElementSibling;
    while (next && !paragraph) {
      paragraph = next.matches('p') ? next : next.querySelector('p');
      next = next.nextElementSibling;
    }
  }
  const links = [...document.querySelectorAll('a[href]')];
  return {
    title: document.title,
    text: paragraph?.innerText.replace(/\s+/g, ' ').trim() ?? '',
    hrefs: links.map((link) => link.getAttribute('href')),
  };
}

function isReady() {
  const isNamed = document.title !== 'ndekoui';
  const isLoading = document.querySelector('[data-part-loading]') !== null;
  return isNamed && !isLoading;
}

async function visit(tab, address) {
  await tab.goto(base + address, { waitUntil: 'load' });
  try {
    await tab.waitForFunction(isReady, null, { timeout: READY_WITHIN_MS });
  } catch {
    throw new Error(`${address} never showed its page`);
  }
  // The parts of a listed page start to load a moment after its title is set.
  const isListed = !address.startsWith(FULL_PAGE);
  const settleMs = isListed ? LISTED_SETTLE_MS : SETTLE_MS;
  await tab.waitForTimeout(settleMs);
  await tab.waitForFunction(isReady, null, { timeout: READY_WITHIN_MS });
  const { title, text, hrefs } = await tab.evaluate(readPage);
  pages.set(address, { title, text });
  hrefs.forEach(follow);
}

async function work(context) {
  const tab = await context.newPage();
  while (queue.length > 0 || visiting > 0) {
    const address = queue.shift();
    if (address === undefined) {
      await tab.waitForTimeout(100);
      continue;
    }
    visiting += 1;
    await visit(tab, address);
    visiting -= 1;
  }
}

function groupDescription(kind, group) {
  const prefix = `${FULL_PAGE}${kind}/${group}/`;
  const addresses = [...pages.keys()].sort();
  const members = addresses.filter(
    (address) => address.startsWith(prefix) && address.endsWith(PRESENTED)
  );
  const titles = members.map((address) => pages.get(address).title.replace(' - ndekoui', ''));
  return `Free ${kind} for Leptos, Dioxus and GPUI: ${titles.join(', ')}.`;
}

function shortened(text) {
  if (text.length <= DESCRIPTION_LENGTH) {
    return text;
  }
  const cut = text.slice(0, DESCRIPTION_LENGTH);
  const lastWord = cut.lastIndexOf(' ');
  return `${cut.slice(0, lastWord).replace(/[,.:]$/, '')}...`;
}

function descriptionOf(address, text) {
  if (address === '/') {
    return HOME_DESCRIPTION;
  }
  const group = GROUP.exec(address);
  if (group) {
    return shortened(groupDescription(group[1], group[2]));
  }
  return shortened(text);
}

function entryOf(address) {
  const { title, text } = pages.get(address);
  if (address.startsWith(FULL_PAGE)) {
    return { path: address, title };
  }
  return { path: address, title, description: descriptionOf(address, text) };
}

const browser = await chromium.launch();
const context = await browser.newContext({ viewport: { width: 1280, height: 800 } });
await context.route(
  (url) => url.hostname !== '127.0.0.1' || MEDIA.test(url.pathname),
  (route) => route.abort()
);
await Promise.all(Array.from({ length: PAGES_AT_ONCE }, () => work(context)));
await browser.close();
const entries = [...pages.keys()].sort().map(entryOf);
const lines = entries.map((entry) => `  ${JSON.stringify(entry)}`);
writeFileSync(OUT, `[\n${lines.join(',\n')}\n]\n`);
console.log(`${entries.length} pages in ${OUT}`);
