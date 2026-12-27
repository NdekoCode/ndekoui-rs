#!/usr/bin/env node
// Starts ndekoui for the project it runs in. A Rust project gets the ndekoui
// program, which npm installed for this machine: the package lists one package
// per platform in optionalDependencies, and npm keeps the one that fits. A
// React project gets shadcn's CLI, with the item of ndekoui's React edition.
'use strict';

const { spawnSync } = require('node:child_process');
const fs = require('node:fs');
const path = require('node:path');

const MOTION_NAMES = require('./motion-names.json');

const PLATFORMS = ['darwin-arm64', 'darwin-x64', 'linux-arm64', 'linux-x64', 'win32-x64'];
const REACT_COMMANDS = ['add', 'init'];
const REACT_NAMESPACE = '@ndeko';
const REACT_THEME = 'theme';
const ITEM_NAME = /^[a-z0-9-]+$/;
const OPTION = /^--?[a-z-]+$/;
// The terminal sends these to the whole group: node waits for the program to
// handle them instead of handing the terminal back too early.
const TERMINAL_SIGNALS = ['SIGINT', 'SIGQUIT'];

function fail(message) {
  process.stderr.write(`ndekoui: ${message}\n`);
  process.exit(1);
}

function usesReact(manifest) {
  let content;
  try {
    content = JSON.parse(fs.readFileSync(manifest, 'utf8'));
  } catch {
    return false;
  }
  const names = { ...content.dependencies, ...content.devDependencies, ...content.peerDependencies };
  return Object.hasOwn(names, 'react');
}

// The nearest folder that says what it is, from the given one up. A
// package.json without React is often a tool of a Rust project, so the search
// goes on past it.
function isReactProject(folder) {
  const isRust = fs.existsSync(path.join(folder, 'Cargo.toml'));
  if (isRust) {
    return false;
  }
  if (usesReact(path.join(folder, 'package.json'))) {
    return true;
  }
  const parent = path.dirname(folder);
  if (parent === folder) {
    return false;
  }
  return isReactProject(parent);
}

// The docs of the React edition give its motion components without their
// prefix, such as `ndekoui add text-morph` for the item motion-text-morph.
function reactItemOf(name) {
  if (MOTION_NAMES.includes(name)) {
    return `${REACT_NAMESPACE}/motion-${name}`;
  }
  return `${REACT_NAMESPACE}/${name}`;
}

function reactArguments([command, ...words]) {
  const options = words.filter((word) => word.startsWith('-'));
  let names = words.filter((word) => !word.startsWith('-'));
  if (command === 'init') {
    names = [REACT_THEME, ...names];
  }
  if (names.length === 0) {
    fail('name the item to add, such as `ndekoui add button`.');
  }
  const unknown = names.find((name) => !ITEM_NAME.test(name)) ?? options.find((option) => !OPTION.test(option));
  if (unknown !== undefined) {
    fail(`\`${unknown}\` is neither an item name nor an option.`);
  }
  const items = names.map(reactItemOf);
  return ['--yes', 'shadcn@latest', 'add', ...items, ...options];
}

function programPath() {
  const platform = `${process.platform}-${process.arch}`;
  if (!PLATFORMS.includes(platform)) {
    fail(`there is no build for ${platform}. With Rust, \`cargo install ndekoui\` builds it.`);
  }
  const name = `@ndekocode/ndekoui-${platform}`;
  const file = process.platform === 'win32' ? 'ndekoui.exe' : 'ndekoui';
  try {
    return require.resolve(`${name}/bin/${file}`);
  } catch {
    return fail(`the package ${name} is missing. Install again without --omit=optional (npm) or --no-optional (pnpm, yarn).`);
  }
}

// Some package managers unpack files without their exec bit.
function makeExecutable(program) {
  try {
    fs.accessSync(program, fs.constants.X_OK);
  } catch {
    fs.chmodSync(program, 0o755);
  }
}

function run(program, args, options) {
  for (const signal of TERMINAL_SIGNALS) {
    process.on(signal, () => {});
  }
  const result = spawnSync(program, args, { stdio: 'inherit', ...options });
  if (result.error) {
    fail(`could not start ${program}: ${result.error.message}`);
  }
  if (result.signal) {
    process.removeAllListeners(result.signal);
    process.kill(process.pid, result.signal);
  }
  process.exit(result.status ?? 1);
}

function main() {
  const args = process.argv.slice(2);
  const [command] = args;
  const asksForHelp = args.includes('--help') || args.includes('-h');
  const isForReact = REACT_COMMANDS.includes(command) && !asksForHelp && isReactProject(process.cwd());
  if (isForReact) {
    // npx is a .cmd file on Windows, which only a shell starts. Every word was
    // checked, so none can hold a character the shell reads.
    const shell = process.platform === 'win32';
    run('npx', reactArguments(args), { shell });
    return;
  }
  const program = programPath();
  makeExecutable(program);
  run(program, args, { env: { ...process.env, NDEKOUI_FROM_NPM: '1' } });
}

module.exports = { isReactProject, reactArguments };

if (require.main === module) {
  main();
}
