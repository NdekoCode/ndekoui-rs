import fs from 'node:fs';
import { createRequire } from 'node:module';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const HERE = path.dirname(fileURLToPath(import.meta.url));

export const REPO = path.resolve(HERE, '..', '..');

export const UPSTREAM = path.join(os.homedir(), '.cache', 'ndekoui-rs-tools', 'upstream-02233b0');

export const ICONS = path.join(REPO, 'crates', 'leptos', 'src', 'icons', 'generated.rs');

function isNdekoui(folder) {
  const manifest = path.join(folder, 'package.json');
  return fs.existsSync(manifest);
}

function ndekouiDirectory() {
  const given = process.env.NDEKOUI_DIR;
  if (given !== undefined) {
    return path.resolve(given);
  }
  let folder = REPO;
  while (path.dirname(folder) !== folder) {
    folder = path.dirname(folder);
    const candidate = path.join(folder, 'ndekoui');
    if (isNdekoui(candidate)) {
      return candidate;
    }
  }
  throw new Error('ndekoui not found next to the repository: set NDEKOUI_DIR to its checkout');
}

export const NDEKOUI = ndekouiDirectory();

export const ndekouiRequire = createRequire(path.join(NDEKOUI, 'package.json'));
