// Gathers the open pull requests that add a registry into registries.json, so that one merge puts them all online.
//
//   node tools/registries/collect.mjs [--ndekoui <command>]
//
// It reads GitHub with `gh`, and keeps the pull requests that only change registries.json. It checks each new
// entry, then its items with `ndekoui check`. It writes registries.json and the text of the pull request, in
// registries-pull-request.md. It commits, pushes and closes nothing.
import { execFileSync, spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import process from 'node:process';

import { problemsIn, readDirectory } from './validate.mjs';

const REPO = path.join(import.meta.dirname, '../..');
const REPOSITORY = 'NdekoCode/ndekoui-rs';
const FILE = 'registries.json';
const TEXT = path.join(REPO, 'registries-pull-request.md');
const OWN_NAME = 'ndeko';

function gh(...args) {
  return execFileSync('gh', args, { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] });
}

function commandOf(args) {
  const position = args.indexOf('--ndekoui');
  if (position === -1) {
    return 'ndekoui';
  }
  return args[position + 1];
}

function openRequests() {
  const fields = 'number,author,files,headRefOid';
  const listed = gh('pr', 'list', '-R', REPOSITORY, '--state', 'open', '--limit', '200', '--json', fields);
  const requests = JSON.parse(listed);
  return requests.filter(({ files }) => files.length === 1 && files[0].path === FILE).reverse();
}

// The branch of a fork is read through the repository it was opened on.
function entriesAt(commit) {
  const address = `repos/${REPOSITORY}/contents/${FILE}?ref=${commit}`;
  return JSON.parse(gh('api', '-H', 'Accept: application/vnd.github.raw+json', address));
}

function installProblem(command, registry) {
  const result = spawnSync(command, ['check', '--registry', registry], { encoding: 'utf8' });
  if (result.error) {
    throw result.error;
  }
  if (result.status === 0) {
    return '';
  }
  return result.stderr.trim();
}

function additionOf(request, listed, command) {
  let proposed;
  try {
    proposed = entriesAt(request.headRefOid);
  } catch (error) {
    return { problem: `${FILE} cannot be read: ${error.message}` };
  }
  const names = new Set(listed.map(({ name }) => name));
  const added = proposed.filter(({ name }) => !names.has(name));
  if (added.length !== 1) {
    return { problem: `adds ${added.length} new names, and one is expected` };
  }
  const [entry] = added;
  const problems = problemsIn([...listed, entry]);
  if (problems.length > 0) {
    return { problem: problems.join('; ') };
  }
  const problem = installProblem(command, entry.registry);
  return { entry, problem };
}

function byName(first, second) {
  if (first.name === OWN_NAME) {
    return -1;
  }
  if (second.name === OWN_NAME) {
    return 1;
  }
  return first.name.localeCompare(second.name);
}

function textOf(additions) {
  const rows = additions.map(
    ({ number, author, entry }) => `| #${number} | ${author} | @${entry.name} | ${entry.registry} | ${entry.description} |`,
  );
  const closes = additions.map(({ number }) => `Closes #${number}`);
  return [
    '# Add community registries',
    '',
    'Adds these registries to the directory. `ndekoui check` passes for each of them.',
    '',
    '| Pull request | From | Name | Registry | Description |',
    '| --- | --- | --- | --- | --- |',
    ...rows,
    '',
    ...closes,
    '',
  ].join('\n');
}

const command = commandOf(process.argv.slice(2));
const listed = readDirectory();
const additions = [];
for (const request of openRequests()) {
  const { number, author } = request;
  const { entry, problem } = additionOf(request, listed, command);
  if (problem) {
    console.log(`#${number} left out: ${problem}`);
    continue;
  }
  listed.push(entry);
  additions.push({ number, author: author.login, entry });
  console.log(`#${number} @${entry.name}`);
}
if (additions.length === 0) {
  console.log('Nothing to add');
  process.exit(0);
}
listed.sort(byName);
fs.writeFileSync(path.join(REPO, FILE), `${JSON.stringify(listed, null, 2)}\n`);
fs.writeFileSync(TEXT, textOf(additions));
console.log(`${additions.length} registries added to ${FILE}. The text of the pull request is in ${path.basename(TEXT)}.`);
console.log('Read the code of each one: once listed, its name installs in every project.');
console.log('Then run: node tools/docs/convert.mjs && cargo xtask build-registry');
