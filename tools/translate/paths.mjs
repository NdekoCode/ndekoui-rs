// Where the translator finds what lies outside its own folder. The
// repository is the checkout or worktree this folder belongs to; ndekoui's
// checkout (TypeScript and clsx come from its node_modules) is
// `NDEKOUI_DIR`, else the `ndekoui` folder next to the repository or next
// to one of its parent folders, as `ndekoui-rs-lanes/<lane>` sits two
// folders below it.
import fs from 'node:fs';
import { createRequire } from 'node:module';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const HERE = path.dirname(fileURLToPath(import.meta.url));

/** The ndekoui-rs repository this folder belongs to. */
export const REPO = path.resolve(HERE, '..', '..');

/** ndekoui's export at the pinned commit, the React files translated. */
export const UPSTREAM = path.join(os.homedir(), '.cache', 'ndekoui-rs-tools', 'upstream-02233b0');

/** The Leptos icons, whose names the translator knows. */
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

/** ndekoui's checkout. */
export const NDEKOUI = ndekouiDirectory();

/** `require` from ndekoui's packages: TypeScript, clsx. */
export const ndekouiRequire = createRequire(path.join(NDEKOUI, 'package.json'));
