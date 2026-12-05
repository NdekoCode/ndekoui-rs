#!/usr/bin/env node
// Checks the worst-case pages of gen.mjs on React, Leptos and Dioxus.
//
//   node check.mjs --react <dir> --leptos <dir> --dioxus <dir> --out <dir>
//                  [--engines chromium,webkit] <item> ...
//
// Each folder is a build: build.sh's for React, build-galleries.sh's for
// the galleries. They are served through Playwright's routing, so no port
// is opened, and every request to ui.ndekocode.dev is aborted.
//
// Per item, engine, viewport and colour scheme it loads the three pages
// and, per case (a `section[data-case]`), measures:
// - the boxes of its texts, icons and controls, which must match React's
//   within a pixel;
// - the pixels that differ from React's capture;
// - what is broken: content outside the column, text over text, text cut
//   without an ellipsis, a control too small or covered, and the page's
//   horizontal scroll.
// A case where Rust differs from React is a Rust defect; one where both
// match and React is broken is broken on both; else it passed. The
// captures go to <out>/<item>/, one sheet per engine, viewport and scheme
// with React, Leptos and Dioxus side by side, and the results to
// <out>/report.json.
import fs from 'node:fs/promises';
import { existsSync, statSync } from 'node:fs';
import path from 'node:path';
import process from 'node:process';
import { chromium, webkit } from '/Users/ndekocode/.cache/ndekoui-rs-tools/node/node_modules/playwright-core/index.mjs';

const ENGINES = { chromium, webkit };
const FLAVOURS = ['react', 'leptos', 'dioxus'];
const RUST_FLAVOURS = ['leptos', 'dioxus'];
const VIEWPORTS = [[1440, 900], [375, 812]];
const SCHEMES = ['light', 'dark'];
const LIVE_SITE = 'https://ui.ndekocode.dev/**';
const PAGE_PREFIX = '/view/worst-case/';
const SETTLE_MS = 600;
const BOX_TOLERANCE = 1;
const PIXEL_TOLERANCE = 0;
// A sheet shows at most this much of a page across, so its text stays
// readable; the probe measures any overflow past it.
const SHEET_WIDTH_LIMIT = 760;
const CONTENT_TYPES = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'text/javascript',
  '.mjs': 'text/javascript',
  '.wasm': 'application/wasm',
  '.css': 'text/css',
  '.svg': 'image/svg+xml',
  '.json': 'application/json',
  '.png': 'image/png',
  '.woff2': 'font/woff2',
};

function parseArguments(argv) {
  const options = { items: [], engines: 'chromium,webkit' };
  for (let index = 0; index < argv.length; index += 1) {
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

function originOf(flavour) {
  return `https://${flavour}.ndekoui-rs.test`;
}

function isInside(root, candidate) {
  const isRoot = candidate === root;
  const isBelow = candidate.startsWith(root + path.sep);
  return isRoot || isBelow;
}

function isFile(candidate) {
  const exists = existsSync(candidate);
  if (!exists) {
    return false;
  }
  return statSync(candidate).isFile();
}

// Serves a build folder, and its index for any other address.
async function serveFolder(context, origin, root) {
  const resolvedRoot = path.resolve(root);
  const index = path.join(resolvedRoot, 'index.html');
  await context.route(`${origin}/**`, async (route) => {
    const url = new URL(route.request().url());
    const decoded = decodeURIComponent(url.pathname);
    const candidate = path.resolve(resolvedRoot, `.${decoded}`);
    const isBelowRoot = isInside(resolvedRoot, candidate);
    const isServable = isBelowRoot && isFile(candidate);
    let file = index;
    if (isServable) {
      file = candidate;
    }
    const body = await fs.readFile(file);
    const extension = path.extname(file);
    const contentType = CONTENT_TYPES[extension] ?? 'application/octet-stream';
    await route.fulfill({ status: 200, body, contentType });
  });
}

// --- What the page measures -------------------------------------------------

// Runs in the page: the boxes and the faults of each case.
function probe() {
  const viewportWidth = window.innerWidth;
  const main = document.querySelector('main');
  const mainBox = main.getBoundingClientRect();
  const mainStyle = getComputedStyle(main);
  const columnLeft = mainBox.left + parseFloat(mainStyle.paddingLeft);
  const columnRight = mainBox.right - parseFloat(mainStyle.paddingRight);
  const scrollTop = window.scrollY;
  const scrollLeft = window.scrollX;
  const CONTROLS = 'button, a[href], input, select, textarea, [role=button], [role=switch], [role=checkbox], [role=radio], [role=tab], [role=slider], [role=combobox], [role=menuitem]';

  const isHiddenAway = (element) => {
    const box = element.getBoundingClientRect();
    const isTiny = box.width <= 1 && box.height <= 1;
    const style = getComputedStyle(element);
    const isInvisible = style.visibility === 'hidden';
    const isTransparent = Number(style.opacity) === 0;
    // Base UI's visually hidden inputs (slider thumbs, checkboxes) keep
    // their size and are clipped away instead.
    const isClippedAway = style.clipPath === 'inset(50%)';
    const isRectClipped = style.clip === 'rect(0px, 0px, 0px, 0px)';
    return isTiny || isInvisible || isTransparent || isClippedAway || isRectClipped;
  };
  const isUnderHidden = (element) => {
    for (let current = element; current && current !== main; current = current.parentElement) {
      if (isHiddenAway(current)) {
        return true;
      }
    }
    return false;
  };
  // A box cut by every ancestor that clips its overflow. `cutsText` keeps
  // only hidden and clip, since a scroll box lets its content be reached.
  const visibleBox = (box, from, onlyCutting) => {
    const visible = { left: box.left, top: box.top, right: box.right, bottom: box.bottom, ellipsis: false };
    for (let current = from; current && current !== document.body; current = current.parentElement) {
      const style = getComputedStyle(current);
      const hasEllipsis = style.textOverflow === 'ellipsis';
      const clamp = style.webkitLineClamp;
      const hasClamp = clamp !== undefined && clamp !== 'none' && clamp !== '';
      const cutsX = style.overflowX === 'hidden' || style.overflowX === 'clip';
      const cutsY = style.overflowY === 'hidden' || style.overflowY === 'clip';
      const scrollsX = style.overflowX === 'auto' || style.overflowX === 'scroll';
      const scrollsY = style.overflowY === 'auto' || style.overflowY === 'scroll';
      let clipsX = cutsX;
      let clipsY = cutsY;
      if (!onlyCutting) {
        clipsX = cutsX || scrollsX;
        clipsY = cutsY || scrollsY;
      }
      const clips = clipsX || clipsY;
      if (!clips) {
        continue;
      }
      const ownBox = current.getBoundingClientRect();
      if (clipsX) {
        visible.left = Math.max(visible.left, ownBox.left);
        visible.right = Math.min(visible.right, ownBox.right);
      }
      if (clipsY) {
        visible.top = Math.max(visible.top, ownBox.top);
        visible.bottom = Math.min(visible.bottom, ownBox.bottom);
      }
      const marksCut = hasEllipsis || hasClamp;
      if (marksCut) {
        visible.ellipsis = true;
      }
    }
    return visible;
  };
  const isEmptyBox = (box) => {
    const width = box.right - box.left;
    const height = box.bottom - box.top;
    return width <= 0.5 || height <= 0.5;
  };
  const describe = (node) => {
    let element = node;
    const isText = node.nodeType === Node.TEXT_NODE;
    if (isText) {
      element = node.parentElement;
    }
    const text = (node.textContent ?? '').trim().slice(0, 24);
    return `${element.tagName.toLowerCase()} "${text}"`;
  };
  const relative = (box, sectionBox) => {
    const x = Math.round(box.left - sectionBox.left);
    const y = Math.round(box.top - sectionBox.top);
    const width = Math.round(box.right - box.left);
    const height = Math.round(box.bottom - box.top);
    return [x, y, width, height];
  };

  const sections = [];
  for (const section of main.querySelectorAll('section[data-case]')) {
    const sectionBox = section.getBoundingClientRect();
    const label = section.querySelector('h2');
    const issues = [];
    const boxes = [];
    const pieces = [];
    let contentLeft = sectionBox.left;
    let contentRight = sectionBox.right;

    const walker = document.createTreeWalker(section, NodeFilter.SHOW_TEXT);
    for (let node = walker.nextNode(); node; node = walker.nextNode()) {
      const isLabel = label.contains(node);
      const hasText = node.textContent.trim().length > 0;
      const isMeasured = !isLabel && hasText;
      if (!isMeasured) {
        continue;
      }
      const parent = node.parentElement;
      if (isUnderHidden(parent)) {
        continue;
      }
      const range = document.createRange();
      range.selectNodeContents(node);
      const rects = [...range.getClientRects()];
      for (const rect of rects) {
        const visible = visibleBox(rect, parent, false);
        if (isEmptyBox(visible)) {
          continue;
        }
        boxes.push(['text', ...relative(visible, sectionBox)]);
        pieces.push({ node, box: visible });
        contentLeft = Math.min(contentLeft, visible.left);
        contentRight = Math.max(contentRight, visible.right);
        const cut = visibleBox(rect, parent, true);
        const cutWidth = rect.width - (cut.right - cut.left);
        const cutHeight = rect.height - (cut.bottom - cut.top);
        const isCutAcross = cutWidth > 1;
        const isCutDown = cutHeight > rect.height * 0.25;
        const isCut = isCutAcross || isCutDown;
        const isFullyHidden = isEmptyBox(cut);
        const isClippedText = isCut && !isFullyHidden && !cut.ellipsis;
        if (isClippedText) {
          issues.push({ kind: 'text cut without an ellipsis', at: describe(node), by: Math.round(Math.max(cutWidth, cutHeight)) });
        }
      }
    }
    for (const icon of section.querySelectorAll('svg, img')) {
      if (isUnderHidden(icon)) {
        continue;
      }
      const visible = visibleBox(icon.getBoundingClientRect(), icon.parentElement, false);
      if (isEmptyBox(visible)) {
        continue;
      }
      boxes.push([icon.tagName.toLowerCase(), ...relative(visible, sectionBox)]);
      pieces.push({ node: icon, box: visible });
      contentLeft = Math.min(contentLeft, visible.left);
      contentRight = Math.max(contentRight, visible.right);
    }
    const controls = [...section.querySelectorAll(CONTROLS)];
    for (const control of controls) {
      if (isUnderHidden(control)) {
        continue;
      }
      const visible = visibleBox(control.getBoundingClientRect(), control.parentElement, false);
      boxes.push(['control', ...relative(visible, sectionBox)]);
      if (isEmptyBox(visible)) {
        continue;
      }
      contentLeft = Math.min(contentLeft, visible.left);
      contentRight = Math.max(contentRight, visible.right);
    }

    // Every drawn element sets how far the case reaches, as a gradient
    // avatar has no text, icon or control to measure.
    for (const element of section.querySelectorAll('*')) {
      const isInLabel = label.contains(element);
      if (isInLabel) {
        continue;
      }
      if (isUnderHidden(element)) {
        continue;
      }
      const visible = visibleBox(element.getBoundingClientRect(), element.parentElement, false);
      if (isEmptyBox(visible)) {
        continue;
      }
      contentLeft = Math.min(contentLeft, visible.left);
      contentRight = Math.max(contentRight, visible.right);
    }

    const outsideRight = contentRight - columnRight;
    const outsideLeft = columnLeft - contentLeft;
    const isOutsideRight = outsideRight > 1;
    const isOutsideLeft = outsideLeft > 1;
    if (isOutsideRight) {
      issues.push({ kind: 'content outside the column', at: 'right', by: Math.round(outsideRight) });
    }
    if (isOutsideLeft) {
      issues.push({ kind: 'content outside the column', at: 'left', by: Math.round(outsideLeft) });
    }
    const isPastViewport = contentRight > viewportWidth + 1;
    const isBeforeViewport = contentLeft < -1;
    const scrollsPage = isPastViewport || isBeforeViewport;
    if (scrollsPage) {
      issues.push({ kind: 'horizontal page scroll', at: `${Math.round(contentLeft)}..${Math.round(contentRight)}`, by: Math.round(contentRight - viewportWidth) });
    }

    let overlaps = 0;
    let firstOverlap = null;
    for (let first = 0; first < pieces.length; first += 1) {
      for (let second = first + 1; second < pieces.length; second += 1) {
        const one = pieces[first];
        const other = pieces[second];
        const isSameNode = one.node === other.node;
        const isNested = one.node.contains(other.node) || other.node.contains(one.node);
        const isIconPair = one.node.nodeType !== Node.TEXT_NODE && other.node.nodeType !== Node.TEXT_NODE;
        const isSkipped = isSameNode || isNested || isIconPair;
        if (isSkipped) {
          continue;
        }
        const width = Math.min(one.box.right, other.box.right) - Math.max(one.box.left, other.box.left);
        const height = Math.min(one.box.bottom, other.box.bottom) - Math.max(one.box.top, other.box.top);
        const isAcross = width > 2;
        const isDown = height > 2;
        const isOverlap = isAcross && isDown;
        if (!isOverlap) {
          continue;
        }
        overlaps += 1;
        if (!firstOverlap) {
          firstOverlap = `${describe(one.node)} over ${describe(other.node)}`;
        }
      }
    }
    const hasOverlaps = overlaps > 0;
    if (hasOverlaps) {
      issues.push({ kind: 'overlap', at: firstOverlap, by: overlaps });
    }

    for (const control of controls) {
      if (isUnderHidden(control)) {
        continue;
      }
      const isDisabled = control.matches(':disabled, [aria-disabled=true]');
      if (isDisabled) {
        continue;
      }
      control.scrollIntoView({ block: 'center', inline: 'center' });
      const box = control.getBoundingClientRect();
      const visible = visibleBox(box, control.parentElement, false);
      const width = visible.right - visible.left;
      const height = visible.bottom - visible.top;
      const isTooSmall = width < 8 || height < 8;
      if (isTooSmall) {
        issues.push({ kind: 'control cannot be used', at: describe(control), by: `${Math.round(width)}x${Math.round(height)}` });
        continue;
      }
      const centreX = (visible.left + visible.right) / 2;
      const centreY = (visible.top + visible.bottom) / 2;
      const hit = document.elementFromPoint(centreX, centreY);
      const isHit = hit !== null;
      const isOwnHit = isHit && control.contains(hit);
      if (!isOwnHit) {
        let hitName = 'nothing';
        if (isHit) {
          hitName = describe(hit);
        }
        issues.push({ kind: 'control cannot be used', at: describe(control), by: `covered by ${hitName}` });
      }
    }
    window.scrollTo(scrollLeft, scrollTop);

    const top = Math.round(sectionBox.top + scrollTop);
    const bottom = Math.round(sectionBox.bottom + scrollTop);
    const left = Math.round(contentLeft + scrollLeft);
    const right = Math.round(contentRight + scrollLeft);
    sections.push({ case: section.dataset.case, top, bottom, left, right, boxes, issues });
  }
  const scrollWidth = document.documentElement.scrollWidth;
  const column = { left: Math.round(columnLeft), right: Math.round(columnRight) };
  return { viewportWidth, scrollWidth, column, sections };
}

// --- Comparing ------------------------------------------------------------

function sameBoxes(first, second) {
  const isSameCount = first.length === second.length;
  if (!isSameCount) {
    return { same: false, why: `${second.length} boxes for React's ${first.length}` };
  }
  for (let index = 0; index < first.length; index += 1) {
    const one = first[index];
    const other = second[index];
    const isSameKind = one[0] === other[0];
    if (!isSameKind) {
      return { same: false, why: `box ${index} is ${other[0]} for React's ${one[0]}` };
    }
    for (let field = 1; field < one.length; field += 1) {
      const gap = Math.abs(one[field] - other[field]);
      const isOff = gap > BOX_TOLERANCE;
      if (isOff) {
        return { same: false, why: `${one[0]} box ${index} at [${other.slice(1)}] for React's [${one.slice(1)}]` };
      }
    }
  }
  return { same: true, why: '' };
}

// Counts, per band of the page, the pixels whose colour differs from
// React's by more than 40 on a channel, in a Chromium page.
async function differingPixels(diffPage, react, other, bands) {
  return diffPage.evaluate(async ({ first, second, regions }) => {
    const load = async (base64) => {
      const response = await fetch(`data:image/png;base64,${base64}`);
      const blob = await response.blob();
      return createImageBitmap(blob);
    };
    const imageA = await load(first);
    const imageB = await load(second);
    const width = Math.max(imageA.width, imageB.width);
    const height = Math.max(imageA.height, imageB.height);
    const pixelsOf = (image) => {
      const canvas = new OffscreenCanvas(width, height);
      const context = canvas.getContext('2d');
      context.drawImage(image, 0, 0);
      return context.getImageData(0, 0, width, height).data;
    };
    const dataA = pixelsOf(imageA);
    const dataB = pixelsOf(imageB);
    const counts = [];
    for (const region of regions) {
      let loose = 0;
      const bottom = Math.min(height, region.bottom);
      for (let y = Math.max(0, region.top); y < bottom; y += 1) {
        for (let x = 0; x < width; x += 1) {
          const offset = (y * width + x) * 4;
          const red = Math.abs(dataA[offset] - dataB[offset]);
          const green = Math.abs(dataA[offset + 1] - dataB[offset + 1]);
          const blue = Math.abs(dataA[offset + 2] - dataB[offset + 2]);
          const largest = Math.max(red, green, blue);
          const isLoose = largest > 40;
          if (isLoose) {
            loose += 1;
          }
        }
      }
      counts.push(loose);
    }
    return counts;
  }, { first: react.toString('base64'), second: other.toString('base64'), regions: bands });
}

// React, Leptos and Dioxus side by side, cut to the columns the content
// reaches, scaled to at most 1800 pixels across.
async function sheetOf(diffPage, captures, crop) {
  return diffPage.evaluate(async ({ images, cut }) => {
    const bitmaps = [];
    for (const base64 of images) {
      const response = await fetch(`data:image/png;base64,${base64}`);
      const blob = await response.blob();
      bitmaps.push(await createImageBitmap(blob));
    }
    const cropWidth = cut.right - cut.left;
    const heights = bitmaps.map((bitmap) => bitmap.height);
    const tallest = Math.max(...heights);
    const scale = Math.min(1, 1800 / (cropWidth * 3 + 40));
    const panelWidth = Math.round(cropWidth * scale);
    const panelHeight = Math.round(tallest * scale);
    const canvas = new OffscreenCanvas(panelWidth * 3 + 40, panelHeight + 24);
    const context = canvas.getContext('2d');
    context.fillStyle = '#888';
    context.fillRect(0, 0, canvas.width, canvas.height);
    const names = ['react', 'leptos', 'dioxus'];
    for (let index = 0; index < bitmaps.length; index += 1) {
      const bitmap = bitmaps[index];
      const x = index * (panelWidth + 20);
      const drawnHeight = Math.round(bitmap.height * scale);
      context.drawImage(bitmap, cut.left, 0, cropWidth, bitmap.height, x, 24, panelWidth, drawnHeight);
      context.fillStyle = '#fff';
      context.font = '14px sans-serif';
      context.fillText(names[index], x + 4, 17);
    }
    const blob = await canvas.convertToBlob({ type: 'image/png' });
    const buffer = await blob.arrayBuffer();
    let binary = '';
    const bytes = new Uint8Array(buffer);
    for (let index = 0; index < bytes.length; index += 1) {
      binary += String.fromCharCode(bytes[index]);
    }
    return btoa(binary);
  }, { images: captures.map((capture) => capture.toString('base64')), cut: crop });
}

// Stops each endless animation, such as a spinner's, at its start, so the
// three sides are measured and captured at the same angle.
function holdEndlessAnimations() {
  for (const animation of document.getAnimations()) {
    const timing = animation.effect?.getComputedTiming();
    const isEndless = timing?.iterations === Infinity;
    if (!isEndless) {
      continue;
    }
    animation.pause();
    animation.currentTime = 0;
  }
}

// React's cases that the probe cannot judge, such as text order right to
// left, saved one by one at phone width for a person to read.
const CLOSE_UP_WIDTH = 375;
const CLOSE_UP_CASES = ['arabic', 'number', 'list-500'];
const CLOSE_UP_HEIGHT = 320;

async function saveCloseUps(page, measure, prefix) {
  for (const section of measure.sections) {
    const isCloseUp = CLOSE_UP_CASES.includes(section.case);
    if (!isCloseUp) {
      continue;
    }
    const tall = section.bottom - section.top;
    const height = Math.min(tall, CLOSE_UP_HEIGHT);
    const clip = { x: 0, y: section.top, width: CLOSE_UP_WIDTH, height };
    await fs.mkdir(path.dirname(prefix), { recursive: true });
    await page.screenshot({ path: `${prefix}-react-${section.case}.png`, clip, fullPage: true });
  }
}

async function openPage(browser, options, flavour, item, width, height, scheme) {
  const context = await browser.newContext({ viewport: { width, height }, colorScheme: scheme, deviceScaleFactor: 1 });
  await context.route(LIVE_SITE, (route) => route.abort());
  for (const name of FLAVOURS) {
    await serveFolder(context, originOf(name), options[name]);
  }
  const page = await context.newPage();
  const errors = [];
  page.on('pageerror', (error) => {
    errors.push(error.message);
  });
  await page.goto(`${originOf(flavour)}${PAGE_PREFIX}${item}`);
  try {
    await page.waitForSelector('main section[data-case]', { timeout: 30000 });
  } catch (error) {
    const pageErrors = errors.join(' / ');
    await context.close();
    throw new Error(`${flavour} ${width} ${scheme}: no case on the page; page errors: ${pageErrors}`);
  }
  await page.waitForLoadState('networkidle');
  await page.evaluate(() => document.fonts.ready);
  const isStill = () => {
    const animations = document.getAnimations();
    const running = animations.filter((animation) => {
      const isRunning = animation.playState === 'running';
      const timing = animation.effect?.getComputedTiming();
      const isEndless = timing?.iterations === Infinity;
      return isRunning && !isEndless;
    });
    return running.length === 0;
  };
  await page.waitForFunction(isStill, null, { timeout: 5000 }).catch(() => {});
  await page.waitForTimeout(SETTLE_MS);
  await page.evaluate(holdEndlessAnimations);
  return { context, page, errors };
}

function classify(caseKey, measures) {
  const react = measures.react;
  const reactSection = react.sections.find((section) => section.case === caseKey);
  const result = { case: caseKey, react: reactSection.issues, rust: {}, boxes: reactSection.boxes, reach: [reactSection.left, reactSection.right] };
  const differences = [];
  for (const flavour of RUST_FLAVOURS) {
    const section = measures[flavour].sections.find((entry) => entry.case === caseKey);
    if (!section) {
      differences.push(`${flavour}: case missing`);
      continue;
    }
    const boxes = sameBoxes(reactSection.boxes, section.boxes);
    if (!boxes.same) {
      differences.push(`${flavour}: ${boxes.why}`);
    }
    const loose = measures[flavour].pixels[caseKey];
    const isPixelOff = loose > PIXEL_TOLERANCE;
    if (isPixelOff) {
      differences.push(`${flavour}: ${loose} pixels differ`);
    }
    result.rust[flavour] = section.issues;
  }
  result.differences = differences;
  const isRustDefect = differences.length > 0;
  const isReactBroken = reactSection.issues.length > 0;
  result.result = 'passed';
  if (isRustDefect) {
    result.result = 'rust defect';
  } else if (isReactBroken) {
    result.result = 'broken on both';
  }
  return result;
}

async function checkItem(browser, diffPage, options, engineName, item) {
  const runs = [];
  for (const [width, height] of VIEWPORTS) {
    for (const scheme of SCHEMES) {
      const measures = {};
      const captures = {};
      for (const flavour of FLAVOURS) {
        const { context, page, errors } = await openPage(browser, options, flavour, item, width, height, scheme);
        measures[flavour] = await page.evaluate(probe);
        const isReact = flavour === 'react';
        const isCloseUpRun = isReact && width === CLOSE_UP_WIDTH && scheme === 'light';
        if (isCloseUpRun) {
          await saveCloseUps(page, measures.react, path.join(options.out, item, engineName));
        }
        measures[flavour].errors = errors;
        captures[flavour] = await page.screenshot({ fullPage: true });
        await context.close();
      }
      const bands = measures.react.sections.map((section) => ({ top: section.top, bottom: section.bottom }));
      for (const flavour of RUST_FLAVOURS) {
        const counts = await differingPixels(diffPage, captures.react, captures[flavour], bands);
        measures[flavour].pixels = {};
        measures.react.sections.forEach((section, index) => {
          measures[flavour].pixels[section.case] = counts[index];
        });
      }
      const lefts = measures.react.sections.map((section) => section.left);
      const rights = measures.react.sections.map((section) => section.right);
      const left = Math.max(0, Math.min(measures.react.column.left - 16, ...lefts) - 8);
      const contentRight = Math.max(measures.react.column.right + 16, ...rights) + 8;
      const readableRight = left + SHEET_WIDTH_LIMIT;
      const right = Math.min(measures.react.scrollWidth, contentRight, readableRight);
      const sheet = await sheetOf(diffPage, [captures.react, captures.leptos, captures.dioxus], { left, right });
      const sheetPath = path.join(options.out, item, `${engineName}-${width}-${scheme}.png`);
      await fs.mkdir(path.dirname(sheetPath), { recursive: true });
      await fs.writeFile(sheetPath, Buffer.from(sheet, 'base64'));
      const cases = measures.react.sections.map((section) => classify(section.case, measures));
      const errors = {};
      for (const flavour of FLAVOURS) {
        errors[flavour] = measures[flavour].errors;
      }
      runs.push({ engine: engineName, width, scheme, sheet: sheetPath, errors, cases });
    }
  }
  return runs;
}

function summaryOf(item, runs) {
  const byCase = new Map();
  for (const run of runs) {
    for (const entry of run.cases) {
      const known = byCase.get(entry.case) ?? { case: entry.case, results: new Set(), notes: [] };
      known.results.add(entry.result);
      const isPassed = entry.result === 'passed';
      if (!isPassed) {
        const where = `${run.engine} ${run.width} ${run.scheme}`;
        const issues = entry.react.map((issue) => `${issue.kind} (${issue.at}, ${issue.by})`);
        known.notes.push(`${where}: ${entry.result}; ${[...entry.differences, ...issues].join('; ')}`);
      }
      byCase.set(entry.case, known);
    }
  }
  const cases = [...byCase.values()].map((entry) => {
    let result = 'passed';
    const hasBroken = entry.results.has('broken on both');
    const hasDefect = entry.results.has('rust defect');
    if (hasBroken) {
      result = 'broken on both';
    }
    if (hasDefect) {
      result = 'rust defect';
    }
    return { case: entry.case, result, notes: entry.notes };
  });
  return { item, cases };
}

async function main() {
  const options = parseArguments(process.argv.slice(2));
  const engines = options.engines.split(',');
  const report = [];
  const failures = [];
  const diffBrowser = await chromium.launch();
  const diffContext = await diffBrowser.newContext();
  await diffContext.route(LIVE_SITE, (route) => route.abort());
  const diffPage = await diffContext.newPage();
  await diffPage.goto('about:blank');
  for (const engineName of engines) {
    const browser = await ENGINES[engineName].launch();
    for (const item of options.items) {
      let runs = [];
      try {
        runs = await checkItem(browser, diffPage, options, engineName, item);
      } catch (error) {
        const firstLine = error.message.split('\n')[0];
        failures.push({ engine: engineName, item, error: firstLine });
        console.log(`${engineName} ${item}: FAILED ${firstLine}`);
        continue;
      }
      const known = report.find((entry) => entry.item === item);
      if (known) {
        known.runs.push(...runs);
      } else {
        report.push({ item, runs });
      }
      console.log(`${engineName} ${item}: ${runs.length} runs`);
    }
    await browser.close();
  }
  await diffBrowser.close();
  const summaries = report.map((entry) => summaryOf(entry.item, entry.runs));
  await fs.mkdir(options.out, { recursive: true });
  await fs.writeFile(path.join(options.out, 'report.json'), `${JSON.stringify({ report, summaries, failures }, null, 1)}\n`);
  for (const summary of summaries) {
    const parts = summary.cases.map((entry) => `${entry.case}=${entry.result}`);
    console.log(`${summary.item}: ${parts.join(' ')}`);
  }
}

await main();
