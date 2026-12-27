// Writes the content of each public page into its file, so that a search engine,
// an assistant or a browser without scripts reads the page, and a visitor sees
// it before the program starts. gallery/shared/framework.js takes it away then.
// Usage: node prerender.mjs <site> (PLAYWRIGHT_FROM names a folder that has
// playwright-core, BROWSER_CHANNEL an installed browser such as chrome)
import { createReadStream, readFileSync, statSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:http';
import { createRequire } from 'node:module';
import path from 'node:path';

const require = createRequire(process.env.PLAYWRIGHT_FROM ?? import.meta.url);
const { chromium } = require('playwright-core');

const PAGES = path.join(import.meta.dirname, '../../gallery/pages.json');
const PAGES_AT_ONCE = 6;
const READY_WITHIN_MS = 30_000;
const SETTLE_MS = 1_200;
const LONGEST_DRAWN_IMAGE = 10_000;
const MEDIA = /\.(mp4|m4a)$/;
const THEME_TOGGLE = 'button[aria-label^="Switch to"]';
const ICON_RULES =
  'html:not(.dark) [data-icon-for="dark"], .dark [data-icon-for="light"] { display: none }';
const PROGRAM_ROOT = '    <div id="main"></div>\n';
const LEPTOS_STYLE = /\/leptos\/\w+\/main\.css/;
const TYPES = {
  '.css': 'text/css',
  '.html': 'text/html',
  '.jpg': 'image/jpeg',
  '.js': 'text/javascript',
  '.png': 'image/png',
  '.svg': 'image/svg+xml',
  '.wasm': 'application/wasm',
  '.webp': 'image/webp',
};

const site = path.resolve(process.argv[2]);

function isFile(file) {
  const stats = statSync(file, { throwIfNoEntry: false });
  return stats?.isFile() ?? false;
}

function pageFile(address) {
  if (address === '/') {
    return path.join(site, 'index.html');
  }
  return path.join(site, `${address}.html`);
}

function answer(request, response) {
  const { pathname } = new URL(request.url, 'http://127.0.0.1');
  const asked = path.join(site, decodeURIComponent(pathname));
  const candidates = [asked, pageFile(pathname)];
  const file = candidates.find(isFile);
  if (file === undefined) {
    response.writeHead(404);
    response.end();
    return;
  }
  const type = TYPES[path.extname(file)] ?? 'application/octet-stream';
  response.writeHead(200, { 'Content-Type': type });
  createReadStream(file).pipe(response);
}

function isReady() {
  const isShown = document.querySelector('h1') !== null;
  const isLoading = document.querySelector('[data-part-loading]') !== null;
  return isShown && !isLoading;
}

// Runs in the page: its content without what only works with the program.
function readContent({ longestDrawnImage, themeToggle, darkIcon }) {
  // A height that the program measured only fits this width of screen. It goes
  // when the element is as tall without it.
  for (const element of document.querySelectorAll('[style*="height"]')) {
    const measured = element.style.height;
    const before = element.offsetHeight;
    element.style.height = '';
    const isNeeded = Math.abs(element.offsetHeight - before) > 1;
    if (isNeeded) {
      element.style.height = measured;
    }
  }
  const content = document.querySelector('body > .isolate, #main > .isolate').cloneNode(true);
  for (const element of content.querySelectorAll('script')) {
    element.remove();
  }
  for (const toggle of content.querySelectorAll(themeToggle)) {
    const lightIcon = toggle.innerHTML;
    toggle.innerHTML = `<span data-icon-for="light">${lightIcon}</span><span data-icon-for="dark">${darkIcon}</span>`;
  }
  // A frame would load a second program, and a clip would load twice.
  for (const frame of content.querySelectorAll('iframe')) {
    const room = document.createElement('div');
    room.className = frame.className;
    room.style.cssText = frame.style.cssText;
    frame.replaceWith(room);
  }
  for (const media of content.querySelectorAll('video, audio, source')) {
    media.removeAttribute('src');
    media.removeAttribute('autoplay');
  }
  // A picture that the page drew itself would weigh megabytes in the file.
  for (const image of content.querySelectorAll('img[src^="data:"]')) {
    if (image.getAttribute('src').length > longestDrawnImage) {
      image.removeAttribute('src');
    }
  }
  // The program looks its own elements up by id. Only the drawings keep theirs.
  const drawn = new Set();
  for (const [, id] of content.innerHTML.matchAll(/url\((?:&quot;|["'])?#([^)"'&]+)/g)) {
    drawn.add(id);
  }
  for (const use of content.querySelectorAll('use[href^="#"]')) {
    drawn.add(use.getAttribute('href').slice(1));
  }
  for (const element of content.querySelectorAll('[id]')) {
    if (!drawn.has(element.id)) {
      element.removeAttribute('id');
    }
  }
  const colours = [...document.querySelectorAll('body > style, #main > style')];
  return [...colours, content].map((element) => element.outerHTML).join('');
}

async function open(tab, base, address) {
  await tab.goto(base + address, { waitUntil: 'load' });
  try {
    await tab.waitForFunction(isReady, null, { timeout: READY_WITHIN_MS });
  } catch {
    throw new Error(`${address} never showed its page`);
  }
  await tab.waitForTimeout(SETTLE_MS);
}

// The pages are read in the light theme: the other icon comes from a dark one.
async function readDarkIcon(browser, base) {
  const tab = await browser.newPage({ colorScheme: 'dark' });
  await open(tab, base, '/components');
  const icon = await tab.locator(THEME_TOGGLE).first().innerHTML();
  await tab.close();
  return icon;
}

async function prerender(tab, base, address, darkIcon) {
  await open(tab, base, address);
  // A preview that starts to load after the first look has its part by now.
  await tab.waitForFunction(isReady, null, { timeout: READY_WITHIN_MS });
  const content = await tab.evaluate(readContent, {
    longestDrawnImage: LONGEST_DRAWN_IMAGE,
    themeToggle: THEME_TOGGLE,
    darkIcon,
  });
  const file = pageFile(address);
  const page = readFileSync(file, 'utf8');
  const [style] = page.match(LEPTOS_STYLE) ?? [];
  const isPlain = page.includes(PROGRAM_ROOT) && style !== undefined;
  if (!isPlain) {
    throw new Error(`${file} is not a page that build-site just wrote`);
  }
  const lines = [
    '<div id="main"></div>',
    `<noscript><link rel="stylesheet" href="${style}" /></noscript>`,
    `<style>${ICON_RULES}</style>`,
    `<div id="prerendered" class="absolute inset-x-0 top-0 z-50 bg-background">${content}</div>`,
  ];
  const block = lines.map((line) => `    ${line}\n`).join('');
  const written = page.replace(PROGRAM_ROOT, () => block);
  writeFileSync(file, written);
  return Buffer.byteLength(block);
}

const pages = JSON.parse(readFileSync(PAGES, 'utf8'));
const queue = pages.filter((page) => page.description !== undefined).map((page) => page.path);
const count = queue.length;
let bytes = 0;

async function work(context, base, darkIcon) {
  const tab = await context.newPage();
  while (queue.length > 0) {
    const address = queue.shift();
    const added = await prerender(tab, base, address, darkIcon);
    bytes += added;
  }
}

const server = createServer(answer);
await new Promise((resolve) => server.listen(0, '127.0.0.1', resolve));
const base = `http://127.0.0.1:${server.address().port}`;
const browser = await chromium.launch({ channel: process.env.BROWSER_CHANNEL });
const darkIcon = await readDarkIcon(browser, base);
const context = await browser.newContext({ viewport: { width: 1440, height: 900 } });
await context.route(
  (url) => url.hostname !== '127.0.0.1' || MEDIA.test(url.pathname),
  (route) => route.abort()
);
await Promise.all(Array.from({ length: PAGES_AT_ONCE }, () => work(context, base, darkIcon)));
await browser.close();
server.close();
const kilobytes = Math.round(bytes / count / 1024);
console.log(`${count} pages hold their content, ${kilobytes} KB each on average`);
