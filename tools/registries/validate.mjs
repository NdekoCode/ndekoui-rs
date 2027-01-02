// Checks the entries of registries.json: node tools/registries/validate.mjs [file]
import fs from 'node:fs';
import path from 'node:path';
import process from 'node:process';

const DIRECTORY = path.join(import.meta.dirname, '../../registries.json');
const FIELDS = ['name', 'homepage', 'registry', 'description'];
const NAME = /^[a-z0-9]+(-[a-z0-9]+)*$/;
const ADDRESS = /^https:\/\/[^\s?#@|]+$/;
const REPOSITORY = /^github:[\w.-]+\/[\w.-]+(#[\w./-]+)?$/;
const LONGEST_DESCRIPTION = 200;
const RESERVED = ['ndekoui', 'shadcn'];

function problemsOf(entry) {
  const problems = [];
  const fields = Object.keys(entry);
  const unknown = fields.filter((field) => !FIELDS.includes(field));
  const missing = FIELDS.filter((field) => typeof entry[field] !== 'string');
  if (unknown.length > 0) {
    problems.push(`has unknown fields: ${unknown.join(', ')}`);
  }
  if (missing.length > 0) {
    problems.push(`needs a text in: ${missing.join(', ')}`);
    return problems;
  }
  const isNameUsable = NAME.test(entry.name) && !RESERVED.includes(entry.name);
  if (!isNameUsable) {
    problems.push('has a name that is reserved, or that holds more than lowercase letters, digits and dashes');
  }
  if (!ADDRESS.test(entry.homepage)) {
    problems.push('needs an https homepage');
  }
  const isReadable = ADDRESS.test(entry.registry) || REPOSITORY.test(entry.registry);
  if (!isReadable) {
    problems.push('needs a registry written https://... or github:owner/repository');
  }
  const { length } = entry.description;
  const isDescriptionUsable = length > 0 && length <= LONGEST_DESCRIPTION && !/[\n|<>]/.test(entry.description);
  if (!isDescriptionUsable) {
    problems.push(`needs a description of one line, up to ${LONGEST_DESCRIPTION} characters, without | < or >`);
  }
  return problems;
}

export function problemsIn(entries) {
  const problems = [];
  const names = new Set();
  for (const entry of entries) {
    for (const problem of problemsOf(entry)) {
      problems.push(`${entry.name}: ${problem}`);
    }
    if (names.has(entry.name)) {
      problems.push(`${entry.name}: is listed twice`);
    }
    names.add(entry.name);
  }
  return problems;
}

export function readDirectory(file = DIRECTORY) {
  return JSON.parse(fs.readFileSync(file, 'utf8'));
}

if (import.meta.filename === process.argv[1]) {
  const entries = readDirectory(process.argv[2]);
  const problems = problemsIn(entries);
  for (const problem of problems) {
    console.error(problem);
  }
  if (problems.length > 0) {
    process.exit(1);
  }
  console.log(`${entries.length} registries listed, no problem found`);
}
