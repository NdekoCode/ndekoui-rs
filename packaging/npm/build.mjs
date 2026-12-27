// Makes the npm packages of the command: one per platform, which holds the
// program, and the main one, which lists them. The version is the workspace's.
// Usage: node packaging/npm/build.mjs <programs> <new folder>
// <programs> has one folder per platform, such as linux-x64/ndekoui.
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';

const HERE = import.meta.dirname;
const ROOT = path.join(HERE, '../..');
const TEMPLATE = path.join(HERE, 'ndekoui');
const LICENSE = path.join(ROOT, 'LICENSE');
const SCOPE = '@ndekocode';
const PLATFORMS = [
  ['darwin', 'arm64'],
  ['darwin', 'x64'],
  ['linux', 'arm64'],
  ['linux', 'x64'],
  ['win32', 'x64'],
];

function readVersion() {
  const manifest = fs.readFileSync(path.join(ROOT, 'Cargo.toml'), 'utf8');
  const found = manifest.match(/^version = "([^"]+)"$/m);
  if (found === null) {
    throw new Error('Cargo.toml has no version line');
  }
  return found[1];
}

function writeManifest(folder, manifest) {
  const text = JSON.stringify(manifest, null, 2);
  fs.writeFileSync(path.join(folder, 'package.json'), `${text}\n`);
}

function makePlatformPackage(programs, out, main, [os, cpu]) {
  const platform = `${os}-${cpu}`;
  const name = `${SCOPE}/ndekoui-${platform}`;
  const file = os === 'win32' ? 'ndekoui.exe' : 'ndekoui';
  const folder = path.join(out, platform);
  const program = path.join(folder, 'bin', file);
  fs.mkdirSync(path.dirname(program), { recursive: true });
  // A missing program stops here: the main package must not list its platform.
  fs.copyFileSync(path.join(programs, platform, file), program);
  // The build machines hand the programs over without their exec bit.
  fs.chmodSync(program, 0o755);
  fs.copyFileSync(LICENSE, path.join(folder, 'LICENSE'));
  const readme = `# ${name}\n\nThe ndekoui program for ${os} ${cpu}. Install \`ndekoui\` instead: it picks this package for you.\n`;
  fs.writeFileSync(path.join(folder, 'README.md'), readme);
  writeManifest(folder, {
    name,
    version: main.version,
    description: `The ndekoui program for ${os} ${cpu}`,
    license: main.license,
    homepage: main.homepage,
    repository: main.repository,
    os: [os],
    cpu: [cpu],
    files: ['bin'],
    preferUnplugged: true,
  });
  main.optionalDependencies[name] = main.version;
  return folder;
}

function makeMainPackage(out, main) {
  const folder = path.join(out, 'main');
  fs.cpSync(TEMPLATE, folder, { recursive: true });
  fs.copyFileSync(LICENSE, path.join(folder, 'LICENSE'));
  writeManifest(folder, main);
  return folder;
}

function pack(folder, out) {
  const result = spawnSync('npm', ['pack', '--silent', '--pack-destination', out], {
    cwd: folder,
    encoding: 'utf8',
  });
  if (result.status !== 0) {
    throw new Error(`npm pack failed in ${folder}: ${result.stderr}`);
  }
  console.log(path.join(out, result.stdout.trim()));
}

const [programs, out] = process.argv.slice(2).map((folder) => path.resolve(folder));
if (out === undefined) {
  throw new Error('Usage: node packaging/npm/build.mjs <programs> <new folder>');
}
fs.mkdirSync(out);
const main = JSON.parse(fs.readFileSync(path.join(TEMPLATE, 'package.json'), 'utf8'));
main.version = readVersion();
const folders = PLATFORMS.map((platform) => makePlatformPackage(programs, out, main, platform));
folders.push(makeMainPackage(out, main));
for (const folder of folders) {
  pack(folder, out);
}
