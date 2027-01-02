// Runs every command of ndekoui in every kind of project it supports, then builds
// each project with its own tool: trunk, cargo-leptos, dx or cargo.
// Usage: node tools/blueprints/run.mjs [parts of the names to run] [--no-build] [--keep]
// The program is target/release/ndekoui, or the one NDEKOUI names. Items and crates
// come from this repository, so a version can be tried before its tag exists.
// With CARGO_NET_OFFLINE=true nothing is downloaded: the crates must be on the machine.
import { spawnSync } from 'node:child_process';
import { cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, realpathSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';

import { BLUEPRINTS } from './blueprints.mjs';

const ROOT = path.join(import.meta.dirname, '../..');
const PROGRAM = process.env.NDEKOUI ?? path.join(ROOT, 'target/release/ndekoui');
const REGISTRY = path.join(ROOT, 'dist/r/rs');
const IS_OFFLINE = process.env.CARGO_NET_OFFLINE === 'true';
const TARGET = process.env.BLUEPRINT_TARGET ?? path.join(ROOT, 'target/blueprints');
const CLOSED = 'http://127.0.0.1:9';
// Compiling every item takes minutes: these run with this word only.
const EVERY_ITEM = 'every item';
const LAST_LINES = 25;

const options = process.argv.slice(2);
const isBuilding = !options.includes('--no-build');
const isKept = options.includes('--keep');
const words = options.filter((option) => !option.startsWith('--'));

const work = realpathSync(mkdtempSync(path.join(tmpdir(), 'ndekoui-blueprints-')));

// Where the crates of this repository are. A project names them at the tag of the
// version, which does not exist before the release.
const OWN_CRATES = { 'ndekoui-leptos': 'crates/leptos', 'ndekoui-dioxus': 'crates/dioxus', 'ndekoui-gpui': 'gpui/runtime' };
const OWN_CRATE = /^(ndekoui-\w+) = \{ git = "[^"]+", tag = "v[\d.]+"/gm;

// The command never reads the public registry here: each way out is closed.
const closedEnv = { ...process.env, NO_PROXY: '127.0.0.1', no_proxy: '127.0.0.1' };
for (const name of ['ALL_PROXY', 'HTTPS_PROXY', 'HTTP_PROXY']) {
  closedEnv[name] = CLOSED;
  closedEnv[name.toLowerCase()] = CLOSED;
}

class Blueprint {
  constructor(name) {
    this.folder = path.join(work, name.replaceAll(' ', '-'));
    this.cwd = this.folder;
    mkdirSync(this.folder);
  }

  path(target) {
    return path.join(this.cwd, target);
  }

  enter(folder) {
    this.cwd = path.join(this.cwd, folder);
  }

  write(files) {
    for (const [target, content] of Object.entries(files)) {
      mkdirSync(path.dirname(this.path(target)), { recursive: true });
      writeFileSync(this.path(target), content);
    }
  }

  read(target) {
    return readFileSync(this.path(target), 'utf8');
  }

  has(target) {
    return existsSync(this.path(target));
  }

  // Every file, so that two moments of a project can be compared.
  files() {
    const found = {};
    const names = readdirSync(this.cwd, { recursive: true, withFileTypes: true });
    for (const entry of names) {
      const file = path.join(entry.parentPath, entry.name);
      const isBuilt = /\/(target|dist|node_modules)\//.test(file);
      if (entry.isFile() && !isBuilt) {
        found[path.relative(this.cwd, file)] = readFileSync(file).toString('base64');
      }
    }
    return found;
  }

  ndekoui(args, { fails = false, input = '', env = {} } = {}) {
    const result = spawnSync(PROGRAM, args, { cwd: this.cwd, env: { ...closedEnv, ...env }, input, encoding: 'utf8' });
    const output = `${result.stdout ?? ''}${result.stderr ?? ''}`;
    const hasFailed = result.status !== 0;
    if (hasFailed !== fails) {
      throw new Error(`ndekoui ${args.join(' ')} gave ${result.status}\n${output}`);
    }
    return output;
  }

  // The commands that read items, on the registry of this repository.
  local(args, settings) {
    return this.ndekoui([...args, '--registry', REGISTRY], settings);
  }

  expect(isTrue, message) {
    if (!isTrue) {
      throw new Error(message);
    }
  }

  expectIncludes(text, part, subject) {
    this.expect(text.includes(part), `${subject} does not have \`${part}\`:\n${text.slice(0, 2000)}`);
  }

  expectUnchanged(before, action) {
    const after = this.files();
    const names = new Set([...Object.keys(before), ...Object.keys(after)]);
    const changed = [...names].filter((name) => before[name] !== after[name]);
    this.expect(changed.length === 0, `${action} changed ${changed.join(', ')}`);
  }

  // A project made by hand has no lockfile, and offline cargo needs one that names crates it has.
  lock(starter) {
    if (IS_OFFLINE) {
      cpSync(path.join(ROOT, starter), this.path('Cargo.lock'));
    }
  }

  format() {
    const result = spawnSync('cargo', ['fmt'], { cwd: this.cwd, encoding: 'utf8' });
    this.expect(result.status === 0, `cargo fmt failed\n${result.stderr}`);
  }

  takeLocalCrates() {
    const manifests = readdirSync(this.folder, { recursive: true }).filter((name) => path.basename(name) === 'Cargo.toml');
    for (const name of manifests) {
      const file = path.join(this.folder, name);
      const text = readFileSync(file, 'utf8');
      const local = text.replace(OWN_CRATE, (_, crate) => `${crate} = { path = "${path.join(ROOT, OWN_CRATES[crate])}"`);
      if (local !== text) {
        writeFileSync(file, local);
      }
    }
  }

  build(command, args, env = {}) {
    if (!isBuilding) {
      return;
    }
    this.takeLocalCrates();
    const result = spawnSync(command, args, {
      cwd: this.cwd,
      env: { ...process.env, CARGO_TARGET_DIR: TARGET, ...env },
      encoding: 'utf8',
      maxBuffer: 1 << 28,
    });
    if (result.status !== 0) {
      const output = `${result.stdout ?? ''}${result.stderr ?? ''}${result.error ?? ''}`;
      const errors = output.split('\n').filter((line) => /error/i.test(line)).slice(0, LAST_LINES);
      const last = output.split('\n').slice(-LAST_LINES);
      throw new Error(`${command} ${args.join(' ')} failed\n${[...errors, '...', ...last].join('\n')}`);
    }
  }

  // Each stylesheet a build leaves, as one text.
  styles(folder) {
    if (!isBuilding) {
      return null;
    }
    const names = readdirSync(folder, { recursive: true }).filter((name) => name.endsWith('.css'));
    return names.map((name) => readFileSync(path.join(folder, name), 'utf8')).join('\n');
  }

  expectStyles(folder) {
    const css = this.styles(folder);
    if (css === null) {
      return;
    }
    for (const part of ['--primary', '.bg-primary', '.dark']) {
      this.expect(css.includes(part), `The built stylesheet in ${folder} does not have ${part}`);
    }
  }
}

const isAsked = ({ name, isAskedByName }) => {
  const named = words.filter((word) => name.includes(word));
  if (isAskedByName) {
    return named.some((word) => word.startsWith(EVERY_ITEM));
  }
  return named.length > 0 || words.length === 0;
};
const asked = BLUEPRINTS.filter(isAsked);
const context = { ROOT, REGISTRY, PROGRAM, TARGET, IS_OFFLINE, closedEnv };
const failed = [];
for (const { name, run } of asked) {
  const start = performance.now();
  let outcome = 'ok  ';
  let problem = '';
  try {
    await run(new Blueprint(name), context);
  } catch (error) {
    outcome = 'FAIL';
    problem = error.message;
    failed.push(name);
  }
  const seconds = ((performance.now() - start) / 1000).toFixed(1);
  console.log(`${outcome}  ${name}  ${seconds} s`);
  if (problem !== '') {
    console.log(problem.replaceAll(/^/gm, '      '));
  }
}

const isAllGood = failed.length === 0;
if (isAllGood && !isKept) {
  rmSync(work, { recursive: true });
} else {
  console.log(`The projects are in ${work}`);
}
console.log(`${asked.length - failed.length} of ${asked.length} blueprints pass`);
if (!isAllGood) {
  process.exitCode = 1;
}
