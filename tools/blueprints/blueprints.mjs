// Each blueprint is one situation a person can be in, from the first command to the build.
import { spawn, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { cpSync, readFileSync, renameSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { createInterface } from 'node:readline';

const ITEMS = ['button', 'motion-word-roll', 'dialog-01', 'theme-ocean'];
const LEPTOS_LOCK = 'starters/leptos-csr/Cargo.lock';
const SSR_LOCK = 'starters/leptos-ssr/Cargo.lock';
const DIOXUS_LOCK = 'starters/dioxus/Cargo.lock';
const GPUI_LOCK = 'gpui/Cargo.lock';
const TRUNK_OPTIONS = [];
if (process.env.CARGO_NET_OFFLINE === 'true') {
  TRUNK_OPTIONS.push('--offline');
}
const FLAVOURS = ['leptos', 'dioxus', 'gpui'];

const manifest = (name, edition, rest) => `[package]
name = "${name}"
version = "0.1.0"
edition = "${edition}"

${rest}`;
const HELLO = 'fn main() {\n    println!("Hello, world!");\n}\n';
const LEPTOS_MAIN = `mod components;

use components::ui::button::Button;
use leptos::prelude::*;

fn main() {
    mount_to_body(|| view! { <Button>"Save"</Button> });
}
`;
const DIOXUS_MAIN = `mod components;

use components::ui::button::Button;
use dioxus::prelude::*;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        document::Stylesheet { href: asset!("/assets/tailwind.css") }
        Button { "Save" }
    }
}
`;

const buildTrunk = (b) => {
  b.build('trunk', ['build', ...TRUNK_OPTIONS]);
  b.expectStyles(b.path('dist'));
};
const buildCargoLeptos = (b) => {
  b.build('cargo', ['leptos', 'build']);
  b.expectStyles(b.path('target/site'));
};
// The crates of a Linux window are not on every machine: without a network, the web alone is built.
const keepWebOnly = (b, { IS_OFFLINE }) => {
  if (IS_OFFLINE) {
    const text = b.read('Cargo.toml');
    b.write({ 'Cargo.toml': text.replace(/^(desktop|mobile) = .*\n/gm, '') });
  }
};
const buildDioxus = (b, context, name) => {
  keepWebOnly(b, context);
  b.build('dx', ['build', '--platform', 'web']);
  b.expectStyles(path.join(context.TARGET, `dx/${name}/debug/web/public`));
};
// The crates of Linux are not on every machine: without a network, the build leaves them out.
const keepMacOnly = (b, { IS_OFFLINE }) => {
  if (IS_OFFLINE) {
    b.lock(GPUI_LOCK);
    const text = b.read('Cargo.toml');
    const slim = text.replace('features = ["font-kit", "runtime_shaders", "wayland", "x11"]', 'default-features = false, features = ["font-kit", "runtime_shaders"]');
    b.write({ 'Cargo.toml': slim });
  }
};
const buildGpui = (b, context) => {
  keepMacOnly(b, context);
  b.build('cargo', ['check']);
};

const BUILDS = { leptos: buildTrunk, dioxus: buildDioxus, gpui: buildGpui };

// A second run finds everything in place.
const runTwice = (b, args) => {
  b.local(args);
  const before = b.files();
  b.local(args);
  b.expectUnchanged(before, `A second \`ndekoui ${args.join(' ')}\``);
};

const useButton = (b, file, { mark, use, tag }) => {
  const text = b.read(file);
  b.expectIncludes(text, mark, file);
  b.write({ [file]: `${use}${text.replace(mark, `${tag}${mark}`)}` });
};

const made = (template, name, finish) => ({
  name: `new ${template}`,
  run: (b, context) => {
    b.ndekoui(['init', name, '--template', template]);
    b.enter(name);
    b.expect(!JSON.stringify(Object.keys(b.files())).includes('.stored'), 'A stored name is left');
    const before = b.files();
    b.local(['init']);
    b.expectUnchanged(before, '`ndekoui init` in a new project');
    const items = [...ITEMS];
    if (template !== 'gpui') {
      items.push('typeset');
    }
    runTwice(b, ['add', ...items]);
    finish(b, context, name);
  },
});

const LEPTOS_USE = {
  mark: '</main>',
  use: '',
  tag: '<crate::components::ui::button::Button>"Save"</crate::components::ui::button::Button>\n        ',
};

const NEW_PROJECTS = [
  made('leptos', 'shop-front', (b) => {
    useButton(b, 'src/main.rs', LEPTOS_USE);
    buildTrunk(b);
  }),
  made('leptos-ssr', 'shop_server', (b) => {
    useButton(b, 'src/app.rs', LEPTOS_USE);
    b.expectIncludes(b.read('src/main.rs'), 'shop_server::app', 'src/main.rs');
    buildCargoLeptos(b);
  }),
  made('leptos-tauri', 'shop_desk', (b) => {
    useButton(b, 'src/main.rs', LEPTOS_USE);
    b.expectIncludes(b.read('src-tauri/tauri.conf.json'), '"com.example.shop-desk"', 'tauri.conf.json');
    buildTrunk(b);
    b.build('cargo', ['check', '-p', 'shop_desk']);
  }),
  made('dioxus', 'shop-app', (b, context, name) => {
    useButton(b, 'src/main.rs', { mark: 'p { class: "text-muted', use: '', tag: 'components::ui::button::Button { "Save" }\n            ' });
    buildDioxus(b, context, name);
  }),
  made('gpui', 'shop-native', (b, context) => buildGpui(b, context)),
  {
    name: 'new in a folder that a repository made',
    run: (b) => {
      b.write({ '.git/HEAD': 'ref: refs/heads/main\n', 'README.md': '# Mine\n', LICENSE: 'Mine\n', '.gitignore': '.env' });
      b.ndekoui(['init', '.', '--template', 'leptos']);
      b.expect(b.read('README.md') === '# Mine\n', 'README.md was replaced');
      b.expect(b.read('.gitignore') === '.env\n/target\n/dist\n', `.gitignore is ${b.read('.gitignore')}`);
      b.expectIncludes(b.read('Cargo.toml'), 'name = "new-in-a-folder-that-a-repository-made"', 'Cargo.toml');
    },
  },
  {
    name: 'new under a workspace',
    run: (b) => {
      b.write({ 'Cargo.toml': '[workspace]\nmembers = ["one"]\nresolver = "3"\n', 'one/Cargo.toml': manifest('one', '2024', ''), 'one/src/lib.rs': '' });
      b.ndekoui(['init', 'apps/two', '--template', 'leptos']);
      b.enter('apps/two');
      b.local(['add', 'button']);
      useButton(b, 'src/main.rs', LEPTOS_USE);
      buildTrunk(b);
    },
  },
  {
    name: 'new with the questions',
    run: (b, { PROGRAM, closedEnv }) => {
      const ask = (input) => spawnSync('python3', [path.join(import.meta.dirname, 'terminal.py'), input, PROGRAM, 'init'], { cwd: b.cwd, env: closedEnv, encoding: 'utf8' });
      const first = ask('\n9\n4\n');
      b.expectIncludes(first.stdout, 'Type a number from 1 to 5', 'The question');
      b.expectIncludes(b.read('my-app/Cargo.toml'), 'dioxus', 'The project of the questions');
      ask('fn\nby-hand\ngpui\n');
      b.expectIncludes(b.read('by-hand/Cargo.toml'), 'gpui', 'The project of the second questions');
      b.expect(!b.has('fn'), 'A refused name made a folder');
    },
  },
  {
    name: 'new that is refused',
    run: (b) => {
      const isRefused = (args, part) => {
        const before = b.files();
        b.expectIncludes(b.ndekoui(args, { fails: true }), part, `ndekoui ${args.join(' ')}`);
        b.expectUnchanged(before, `ndekoui ${args.join(' ')}`);
      };
      isRefused(['init'], '--template');
      isRefused(['init', 'app'], '--template');
      isRefused(['init', 'leptos', '--template', 'leptos'], 'already uses');
      isRefused(['init', 'fn', '--template', 'dioxus'], 'already uses');
      isRefused(['init', '12', '--template', 'gpui'], 'starts with a letter');
      isRefused(['init', 'app', '--template', 'svelte'], 'leptos-ssr');
      isRefused(['init', 'app', '--template', 'dioxus', '--overwrite'], 'cannot be used with');
      b.write({ 'taken/src/main.rs': HELLO, 'there/Cargo.toml': manifest('there', '2024', ''), file: '' });
      isRefused(['init', 'taken', '--template', 'dioxus'], 'src/main.rs');
      isRefused(['init', 'there', '--template', 'dioxus'], 'already');
      isRefused(['init', 'file', '--template', 'dioxus'], 'is a file');
      const before = b.files();
      b.ndekoui(['init', 'later', '--template', 'dioxus', '--dry-run']);
      b.expectUnchanged(before, 'A dry run');
    },
  },
];

const existing = (name, files, settings) => ({
  name: `existing ${name}`,
  run: (b, context) => {
    b.write(files);
    b.lock(settings.lock);
    const before = b.files();
    b.local(['init', '--dry-run']);
    b.expectUnchanged(before, 'A dry run');
    const output = b.local(['init']);
    const afterFirst = b.files();
    b.local(['init']);
    b.expectUnchanged(afterFirst, 'A second `ndekoui init`');
    b.local(['add', 'button']);
    settings.finish(b, context, output);
  },
});

const PAGE = `<!DOCTYPE html>
<html>
  <head>
    <title>Mine</title>
  </head>
  <body></body>
</html>
`;
const CSR = 'leptos = { version = "0.8", features = ["csr"] }\n';
const CARGO_LEPTOS = `[lib]
crate-type = ["cdylib", "rlib"]

[dependencies]
axum = { version = "0.8", optional = true }
console_error_panic_hook = { version = "0.1", optional = true }
leptos = "0.8"
leptos_axum = { version = "0.8", optional = true }
tokio = { version = "1", features = ["macros", "net", "rt-multi-thread"], optional = true }
wasm-bindgen = { version = "=0.2.130", optional = true }

[features]
hydrate = ["leptos/hydrate", "dep:console_error_panic_hook", "dep:wasm-bindgen"]
ssr = ["dep:axum", "dep:leptos_axum", "dep:tokio", "leptos/ssr"]

[package.metadata.leptos]
output-name = "mine"
style-file = "style/main.css"
site-root = "target/site"
site-pkg-dir = "pkg"
bin-features = ["ssr"]
bin-default-features = false
lib-features = ["hydrate"]
lib-default-features = false
`;

const starterFile = (root, target, from, to) => readFileSync(path.join(root, target), 'utf8').replaceAll(from, to);
const ROOT = path.join(import.meta.dirname, '../..');
const finishTrunk = (b) => {
  b.write({ 'src/main.rs': LEPTOS_MAIN });
  buildTrunk(b);
};

const EXISTING_PROJECTS = [
  existing('leptos after cargo new', { 'Cargo.toml': manifest('mine', '2024', `[dependencies]\n${CSR}`), 'src/main.rs': HELLO }, { lock: LEPTOS_LOCK, finish: finishTrunk }),
  existing('leptos in the 2021 edition with a page', { 'Cargo.toml': manifest('mine', '2021', `[dependencies]\n${CSR}`), 'src/main.rs': HELLO, 'index.html': PAGE }, {
    lock: LEPTOS_LOCK,
    finish: (b) => {
      b.expectIncludes(b.read('index.html'), '<title>Mine</title>', 'index.html');
      finishTrunk(b);
    },
  }),
  existing('leptos with Windows line ends and its own stylesheet', {
    'Cargo.toml': manifest('mine', '2024', `[dependencies]\n${CSR}`).replaceAll('\n', '\r\n'),
    'src/main.rs': HELLO,
    'index.html': PAGE.replaceAll('\n', '\r\n'),
    'Trunk.toml': '[serve]\r\nport = 9000\r\n',
    'style/main.css': 'p { color: red }\n',
  }, {
    lock: LEPTOS_LOCK,
    finish: (b) => {
      b.expect(b.read('style/main.css') === 'p { color: red }\n', 'The stylesheet of the project changed');
      for (const file of ['Cargo.toml', 'index.html', 'Trunk.toml']) {
        b.expect(!/[^\r]\n/.test(b.read(file)), `${file} mixes line ends`);
      }
      b.expectIncludes(b.read('Trunk.toml'), 'port = 9000', 'Trunk.toml');
      finishTrunk(b);
    },
  }),
  existing('leptos with its page in a folder', { 'Cargo.toml': manifest('mine', '2024', `[dependencies]\n${CSR}`), 'src/main.rs': HELLO, 'web/index.html': PAGE.replace('<title>', '<link data-trunk rel="rust" href="../Cargo.toml" />\n    <title>'), 'Trunk.toml': '[build]\ntarget = "web/index.html"\ndist = "dist"\n' }, {
    lock: LEPTOS_LOCK,
    finish: (b) => {
      b.expect(b.has('web/style/main.css'), 'The stylesheet is not beside the page');
      b.write({ 'src/main.rs': LEPTOS_MAIN });
      b.build('trunk', ['build', ...TRUNK_OPTIONS]);
      b.expectStyles(b.path('dist'));
    },
  }),
  existing('leptos with Tailwind 4 in place', { 'Cargo.toml': manifest('mine', '2024', `[dependencies]\n${CSR}`), 'src/main.rs': HELLO, 'index.html': PAGE.replace('<title>', '<link data-trunk rel="tailwind-css" href="input.css" />\n    <title>'), 'input.css': '@import "tailwindcss";\n\np { color: red }\n' }, {
    lock: LEPTOS_LOCK,
    finish: (b) => {
      b.expectIncludes(b.read('input.css'), 'p { color: red }', 'input.css');
      finishTrunk(b);
    },
  }),
  existing('leptos with cargo-leptos', {
    'Cargo.toml': manifest('mine', '2021', CARGO_LEPTOS),
    'src/main.rs': starterFile(ROOT, 'starters/leptos-ssr/src/main.rs', 'leptos_ssr', 'mine'),
    'src/lib.rs': readFileSync(path.join(ROOT, 'starters/leptos-ssr/src/lib.rs'), 'utf8'),
    'src/app.rs': starterFile(ROOT, 'starters/leptos-ssr/src/app.rs', 'leptos-ssr', 'mine'),
    'style/main.css': 'p { color: red }\n',
  }, {
    lock: SSR_LOCK,
    finish: (b) => {
      b.expectIncludes(b.read('Cargo.toml'), 'tailwind-input-file = "style/tailwind.css"', 'Cargo.toml');
      useButton(b, 'src/app.rs', LEPTOS_USE);
      buildCargoLeptos(b);
      const css = b.styles(b.path('target/site'));
      b.expect(css === null || css.includes('red'), 'The stylesheet of the project is gone');
    },
  }),
  existing('dioxus after cargo new', { 'Cargo.toml': manifest('mine', '2024', '[dependencies]\ndioxus = { version = "0.7", features = ["web"] }\n'), 'src/main.rs': HELLO }, {
    lock: DIOXUS_LOCK,
    finish: (b, context, output) => {
      b.expectIncludes(output, 'asset!("/assets/tailwind.css")', 'ndekoui init');
      b.write({ 'src/main.rs': DIOXUS_MAIN });
      buildDioxus(b, context, 'mine');
    },
  }),
  existing('dioxus in the 2021 edition with Tailwind', {
    'Cargo.toml': manifest('mine-too', '2021', '[dependencies]\ndioxus = { version = "0.7.1", features = ["router"] }\n\n[features]\ndefault = ["web"]\nweb = ["dioxus/web"]\n'),
    'src/main.rs': DIOXUS_MAIN,
    'tailwind.css': '@import "tailwindcss";\n@source "./src/**/*.{rs,html,css}";\n',
    'assets/tailwind.css': '/* built */\n',
    'Dioxus.toml': '[application]\n\n[web.app]\ntitle = "mine"\n',
  }, {
    lock: DIOXUS_LOCK,
    finish: (b, context, output) => {
      b.expect(!output.includes('does not load'), 'The stylesheet is loaded, and init says it is not');
      b.expectIncludes(b.read('tailwind.css'), '@source', 'tailwind.css');
      buildDioxus(b, context, 'mine-too');
    },
  }),
  existing('gpui after cargo new', { 'Cargo.toml': manifest('mine', '2024', '[dependencies]\ngpui = "=0.3.0"\n'), 'src/main.rs': HELLO }, {
    lock: GPUI_LOCK,
    finish: (b, context, output) => {
      b.expectIncludes(output, 'gpui_base::init(cx);', 'ndekoui init');
      b.write({ 'src/main.rs': `mod components;\n\n${readFileSync(path.join(ROOT, 'starters/gpui/src/main.rs'), 'utf8')}` });
      buildGpui(b, context);
    },
  }),
  {
    name: 'existing workspace with a member per framework',
    run: (b) => {
      b.write({
        'Cargo.toml': '[workspace]\nmembers = ["web", "ui"]\nresolver = "3"\n\n[workspace.dependencies]\nleptos = { version = "0.8", features = ["csr"] }\n',
        'web/Cargo.toml': manifest('web', '2024', '[dependencies]\nleptos = { workspace = true, features = ["csr"] }\n'),
        'web/src/main.rs': LEPTOS_MAIN,
        'web/index.html': PAGE,
        'ui/Cargo.toml': manifest('ui', '2024', '[dependencies]\nleptos.workspace = true\n'),
        'ui/src/lib.rs': '',
      });
      b.lock(LEPTOS_LOCK);
      b.expectIncludes(b.local(['init'], { fails: true }), 'depends on none', 'init at the root');
      b.local(['init', '--manifest-path', 'web/Cargo.toml']);
      b.local(['add', 'button', '--manifest-path', 'web/Cargo.toml']);
      b.enter('ui');
      b.expectIncludes(b.local(['init'], { fails: true }), '--tailwind-input', 'init in a library');
      b.local(['init', '--tailwind-input', 'style/main.css']);
      b.local(['add', 'button', '--tailwind-input', 'style/main.css']);
      b.build('cargo', ['check', '-p', 'ui', '--target', 'wasm32-unknown-unknown']);
      b.enter('../web');
      b.build('trunk', ['build', ...TRUNK_OPTIONS]);
      b.expectStyles(b.path('dist'));
    },
  },
  {
    name: 'existing that is refused',
    run: (b) => {
      const isRefused = (files, part) => {
        b.write(files);
        const before = b.files();
        b.expectIncludes(b.local(['init'], { fails: true }), part, 'ndekoui init');
        b.expectUnchanged(before, 'A refused `ndekoui init`');
      };
      const project = (dependencies) => ({ 'Cargo.toml': manifest('mine', '2024', `[dependencies]\n${dependencies}`), 'src/main.rs': HELLO });
      isRefused(project(''), 'none of leptos, dioxus and gpui');
      isRefused(project('gpui = "0.2"\n'), 'gpui 0.3.0');
      isRefused(project('leptos = { version = "0.7", features = ["csr"] }\n'), 'leptos 0.8');
      isRefused(project('leptos = { version = "0.9.0-rc2", features = ["csr"] }\n'), 'leptos 0.8');
      isRefused(project('dioxus = "0.6.3"\n'), 'dioxus 0.7');
      isRefused(project('leptos = { version = "=0.8.10", features = ["csr"] }\n'), `leptos ${oldestOf('leptos')} or later`);
      isRefused(project('dioxus = "=0.7.0"\n'), `dioxus ${oldestOf('dioxus')} or later`);
      const inEdition = (edition) => ({ 'Cargo.toml': manifest('mine', edition, `[dependencies]\n${CSR}`) });
      isRefused(inEdition('2018'), '2021 or 2024');
      isRefused({ 'Cargo.toml': inEdition('2018')['Cargo.toml'].replace(/edition = .*\n/, '') }, '2015 edition');
      isRefused(project('leptos = "0.8"\n'), 'csr');
      isRefused(project('dioxus = "0.7"\nleptos = "0.8"\n'), '--flavour');
      isRefused({ ...project(CSR), 'index.html': '<p>no head</p>' }, '</head>');
      b.expectIncludes(b.local(['add', 'button', '--dry-run'], { fails: true }), 'init', 'add before init');
    },
  },
];

const asked = (b, flavour) => {
  b.local(['list', '--flavour', flavour]);
  b.expectIncludes(b.local(['list', '--flavour', flavour]), 'button', 'list');
  b.expectIncludes(b.local(['search', 'date', 'picker', '--flavour', flavour]), 'calendar', 'search');
  b.expectIncludes(b.local(['view', 'button', '--flavour', flavour]), 'pub fn', 'view');
  b.local(['view', 'not-an-item', '--flavour', flavour], { fails: true });
  b.local(['search', 'zzzzqqq', '--flavour', flavour]);
};

const inTerminal = (b, { PROGRAM, closedEnv }, input, args) => {
  const result = spawnSync('python3', [path.join(import.meta.dirname, 'terminal.py'), input, PROGRAM, ...args], { cwd: b.cwd, env: closedEnv, encoding: 'utf8' });
  b.expect(result.status === 0, `ndekoui ${args.join(' ')} gave ${result.status} in a terminal\n${result.stdout}${result.stderr}`);
  return result.stdout;
};

// The registry of this repository, as a later version could be: some items have one line
// more, or one file more, and what they were is in the list of older files.
const NEWER = '99.0.0';
const NEWER_LINE = '// Newer.';
const newerRegistry = (b, { REGISTRY }, flavour, changes) => {
  const root = `${b.folder}-registry`;
  const folder = path.join(root, flavour);
  cpSync(path.join(REGISTRY, flavour), folder, { recursive: true });
  const readJson = (name) => JSON.parse(readFileSync(path.join(folder, name), 'utf8'));
  const writeJson = (name, value) => writeFileSync(path.join(folder, name), JSON.stringify(value));
  const raise = (item) => {
    const own = item.dependencies.filter((need) => need.name === `ndekoui-${flavour}`);
    for (const need of own) {
      need.version = NEWER;
    }
  };
  const hash = (content) => createHash('sha256').update(content).digest('hex');
  const index = readJson('index.json');
  const history = readJson('index.history.json');
  for (const entry of index.items) {
    raise(entry);
    const item = readJson(`${entry.name}.json`);
    raise(item);
    if (entry.name in changes) {
      const [file] = item.files;
      history[file.target] = [...(history[file.target] ?? []), file.sha256];
      file.content += `${NEWER_LINE}\n`;
      file.sha256 = hash(file.content);
      const extra = changes[entry.name];
      if (extra !== undefined) {
        const content = '// A file that came later.\n';
        item.files.push({ ...file, target: extra, content, sha256: hash(content) });
      }
      entry.files = item.files.map(({ content, ...rest }) => rest);
    }
    writeJson(`${entry.name}.json`, item);
  }
  writeJson('index.json', index);
  writeJson('index.history.json', history);
  return root;
};

const talkToServer = async (b, { PROGRAM, REGISTRY, closedEnv }, flavour) => {
  const server = spawn(PROGRAM, ['mcp', '--registry', REGISTRY], { cwd: b.cwd, env: closedEnv, stdio: ['pipe', 'pipe', 'inherit'] });
  const waiting = new Map();
  createInterface({ input: server.stdout }).on('line', (line) => {
    const message = JSON.parse(line);
    waiting.get(message.id)?.(message);
  });
  let last = 0;
  const call = (method, params) => {
    last += 1;
    const id = last;
    const answer = new Promise((resolve) => waiting.set(id, resolve));
    server.stdin.write(`${JSON.stringify({ jsonrpc: '2.0', id, method, params })}\n`);
    return answer;
  };
  try {
    await call('initialize', { protocolVersion: '2025-06-18', capabilities: {}, clientInfo: { name: 'blueprints', version: '1' } });
    server.stdin.write(`${JSON.stringify({ jsonrpc: '2.0', method: 'notifications/initialized' })}\n`);
    const listed = await call('tools/list', {});
    const names = listed.result.tools.map((tool) => tool.name);
    b.expect(names.length > 0, 'The server has no tool');
    for (const [name, args] of [['search_items', { query: 'button', framework: flavour }], ['get_item', { name: 'button', framework: flavour }], ['get_install_command', { names: ['button'], framework: flavour }]]) {
      b.expect(names.includes(name), `The server has no ${name}, only ${names.join(', ')}`);
      const answer = await call('tools/call', { name, arguments: args });
      const text = JSON.stringify(answer);
      const isGood = answer.error === undefined && answer.result?.isError !== true && text.includes('button');
      b.expect(isGood, `${name} answers ${text.slice(0, 600)}`);
    }
  } finally {
    server.kill();
  }
};

const COMMANDS = [
  ...FLAVOURS.map((flavour) => ({
    name: `commands that read, in ${flavour}`,
    run: async (b, context) => {
      asked(b, flavour);
      await talkToServer(b, context, flavour);
    },
  })),
  {
    name: 'commands that set an editor up',
    run: (b) => {
      b.ndekoui(['init', '.', '--template', 'gpui']);
      for (const client of ['claude', 'cursor', 'vscode', 'codex']) {
        b.ndekoui(['mcp', 'init', '--client', client]);
        const before = b.files();
        b.ndekoui(['mcp', 'init', '--client', client]);
        b.expectUnchanged(before, `A second mcp init for ${client}`);
      }
      const all = JSON.stringify(Object.keys(b.files()));
      for (const file of ['.mcp.json', '.cursor/mcp.json', '.codex/config.toml']) {
        b.expectIncludes(all, file, 'The editors');
      }
    },
  },
  ...FLAVOURS.map((flavour) => ({
    name: `commands for a registry of your own, in ${flavour}`,
    run: (b, context) => {
      cpSync(path.join(context.ROOT, 'starters/registry'), b.path('acme'), { recursive: true });
      b.enter('acme');
      b.ndekoui(['build', '--dry-run']);
      b.expect(!b.has('public'), 'A dry run built the registry');
      b.ndekoui(['build']);
      const built = b.path('public/r');
      b.enter('..');
      const name = `try-${flavour}`;
      b.ndekoui(['init', name, '--template', flavour]);
      b.enter(name);
      b.expectIncludes(b.ndekoui(['list', '--registry', built]), 'price-tag', 'list');
      b.expectIncludes(b.ndekoui(['search', 'price', '--registry', built]), 'price-tag', 'search');
      b.expectIncludes(b.ndekoui(['view', 'price-tag', '--registry', built]), 'PriceTag', 'view');
      // The item needs ndekoui's badge, which is online: here it comes from this repository, before it.
      b.local(['add', 'badge']);
      const file = path.join(built, flavour, 'price-tag.json');
      const item = JSON.parse(readFileSync(file, 'utf8'));
      writeFileSync(file, JSON.stringify({ ...item, registryDependencies: [] }));
      b.ndekoui(['add', 'price-tag', '--registry', built]);
      b.expect(b.has('src/components/price_tag.rs'), 'price_tag.rs is not there');
      // Its registry does not say what it published before: a file that differs may be the person's.
      const tag = b.read('src/components/price_tag.rs');
      b.write({ 'src/components/price_tag.rs': `${tag}// mine\n` });
      b.expectIncludes(b.ndekoui(['update', 'price-tag', '--registry', built]), 'They may hold your changes', 'update');
      b.expectIncludes(b.read('src/components/price_tag.rs'), '// mine', 'price_tag.rs');
      b.expectIncludes(b.ndekoui(['update', 'price-tag', '--overwrite', '--registry', built]), 'Not from ndekoui', 'update');
      b.expect(b.read('src/components/price_tag.rs') === tag, 'price_tag.rs is not the registry\'s');
      BUILDS[flavour](b, context, name);
    },
  })),
  ...FLAVOURS.map((flavour) => ({
    name: `commands that update, in ${flavour}`,
    run: (b, context) => {
      const name = `later-${flavour}`;
      const isWeb = flavour !== 'gpui';
      b.ndekoui(['init', name, '--template', flavour]);
      b.enter(name);
      b.local(['add', ...ITEMS]);
      const installed = b.files();
      b.expectIncludes(b.local(['update']), 'up to date', 'update in a new project');
      b.expectUnchanged(installed, '`ndekoui update` with nothing newer');

      const newer = newerRegistry(b, context, flavour, { button: 'src/components/ui/button_extra.rs', 'dialog-01': undefined });
      const update = (args = [], settings) => b.ndekoui(['update', ...args, '--registry', newer], settings);
      b.expectIncludes(update(['button', '--dry-run']), 'older version: dialog-01.', 'update of one item among two');
      const list = path.join(newer, flavour, 'index.history.json');
      renameSync(list, `${list}.away`);
      b.expectIncludes(update(['--dry-run']), 'does not list its older versions', 'update with no list of older files');
      renameSync(`${list}.away`, list);

      // The person's project: one file untouched, two changed, and a theme they no longer import.
      const [button, dialog, roll] = ['ui/button.rs', 'dialog/dialog_01.rs', 'core/word_roll.rs'].map((file) => `src/components/${file}`);
      const sheet = Object.keys(b.files()).find((file) => file.endsWith('.css') && b.read(file).includes('theme-ocean'));
      b.expect(isWeb === (sheet !== undefined), 'The stylesheet that imports the theme');
      if (isWeb) {
        b.write({ [sheet]: b.read(sheet).replace(/^.*theme-ocean.*\n/m, '') });
      }
      b.write({ [button]: b.read(button).replaceAll('\n', '\r\n'), [dialog]: `${b.read(dialog)}// mine\n`, [roll]: `${b.read(roll)}// mine\n` });
      const before = b.files();

      b.expectIncludes(b.ndekoui(['info', '--registry', newer]), 'newer version', 'info');
      const diff = update(['--diff']);
      for (const part of [`replace  ${button}`, 'create   src/components/ui/button_extra.rs', NEWER_LINE, `tag = "v${NEWER}"`, '-// mine']) {
        b.expectIncludes(diff, part, 'update --diff');
      }
      b.expect(!diff.includes('\u001b'), 'Colours reach a pipe');
      update(['--dry-run']);
      b.expectIncludes(update(['calendar'], { fails: true }), 'ndekoui add calendar', 'update of an item that is not there');
      const ask = (input, args = []) => inTerminal(b, context, input, ['update', ...args, '--registry', newer]);
      b.expectIncludes(ask('n\nn\n'), 'Nothing was written', 'update, refused');
      b.expectUnchanged(before, 'An update that only looks');

      const output = update();
      b.expectIncludes(output, roll, 'The files with nothing newer');
      b.expectIncludes(b.read(button), `${NEWER_LINE}\r\n`, button);
      b.expect(b.read(dialog).endsWith('// mine\n') && !b.read(dialog).includes(NEWER_LINE), `${dialog} lost its change`);
      b.expectIncludes(b.read('Cargo.toml'), `tag = "v${NEWER}"`, 'Cargo.toml');
      b.expectIncludes(b.read('src/components/ui/mod.rs'), 'mod button_extra;', 'mod.rs');
      if (isWeb) {
        b.expect(!b.read(sheet).includes('theme-ocean'), 'A theme that was removed is back');
      }
      const updated = b.files();
      update();
      update(['--yes']);
      b.expectUnchanged(updated, 'A second update');
      BUILDS[flavour](b, context, name);

      // A project that its owner formats, in the older edition: nothing in it is theirs.
      b.local(['add', 'dialog-01', '--overwrite']);
      b.write({ 'Cargo.toml': b.read('Cargo.toml').replace('edition = "2024"', 'edition = "2021"') });
      const ours = b.read(dialog);
      b.format();
      b.expect(b.read(dialog) !== ours, 'cargo fmt changed nothing, so this proves nothing');
      b.expect(!b.local(['update']).includes(dialog), 'A formatted file is taken for a changed one');
      b.expectIncludes(update(['dialog-01', '--dry-run']), `replace  ${dialog}`, 'An old copy that was formatted');
      b.write({ [dialog]: `${ours}// mine\n` });

      // Yes to the changed file, then to the whole.
      const answered = ask('what\ny\n\n');
      b.expectIncludes(answered, 'Type y or n', 'An answer that is neither');
      b.expectIncludes(b.read(dialog), NEWER_LINE, dialog);
      b.expect(!b.read(dialog).includes('// mine'), `${dialog} was not replaced`);
      b.write({ [dialog]: `${b.read(dialog)}// mine\n` });
      update(['dialog-01', '--overwrite']);
      b.expect(!b.read(dialog).includes('// mine'), '--overwrite kept the change');
      BUILDS[flavour](b, context, name);

      // A crate that comes from elsewhere stays, and an older registry lowers nothing.
      b.local(['update']);
      const manifest = b.read('Cargo.toml');
      b.write({ 'Cargo.toml': manifest.replace(/^(ndekoui-\w+) = .*$/m, '$1 = { path = "../mine" }') });
      b.expectIncludes(update(), 'stays as it is', 'update with a crate of their own');
      b.expectIncludes(b.read('Cargo.toml'), '"../mine"', 'Cargo.toml');
    },
  })),
  {
    name: 'commands that guide',
    run: (b, context) => {
      const help = b.ndekoui(['--help']);
      for (const command of ['init', 'add', 'update', 'info', 'search', 'list', 'view', 'docs', 'mcp', 'build', 'check']) {
        b.expectIncludes(help, `  ${command} `, '--help');
        b.expectIncludes(b.ndekoui([command, '--help']), 'Examples:', `${command} --help`);
        b.expectIncludes(b.ndekoui([command, '-h']), 'Examples:', `${command} -h`);
      }
      b.expectIncludes(b.ndekoui(['updat'], { fails: true }), "'update'", 'A command with a letter missing');
      b.expectIncludes(b.ndekoui(['docs']), '/docs', 'docs');
      b.expectIncludes(b.ndekoui(['info'], { fails: true }), 'Cargo.toml', 'info outside a project');
      b.ndekoui(['init', '.', '--template', 'leptos']);
      b.expectIncludes(b.ndekoui(['add'], { fails: true }), 'ndekoui add button', 'add with no item and no terminal');
      b.expectIncludes(b.local(['update']), 'up to date', 'update with the theme alone');
      const output = inTerminal(b, context, 'zzzzz\nbutton\n99\nbutton\n1\n', ['add', '--registry', context.REGISTRY]);
      b.expectIncludes(output, 'Nothing matches', 'add that asks');
      b.expect(b.has('src/components/ui/button.rs'), 'The item that was picked is not there');
      const pages = { button: '/kit#button', 'dialog-01': '/components/dialog#dialog-01', 'motion-word-roll': '/components/text-effect/motion-word-roll', 'theme-ocean': '/themes' };
      for (const [item, page] of Object.entries(pages)) {
        b.expectIncludes(b.local(['docs', item]), page, `docs ${item}`);
      }
      b.expectIncludes(b.local(['docs', 'not-an-item'], { fails: true }), 'ndekoui search', 'docs of no item');
    },
  },
  {
    name: 'commands that change nothing when they fail',
    run: (b) => {
      b.ndekoui(['init', '.', '--template', 'dioxus']);
      const before = b.files();
      b.local(['add', 'button', 'not-an-item'], { fails: true });
      b.ndekoui(['add', 'button'], { fails: true });
      b.ndekoui(['add', '@nobody/button'], { fails: true });
      b.ndekoui(['check', '--registry', './nothing-here'], { fails: true });
      b.local(['add', 'button', '--dry-run']);
      b.expectUnchanged(before, 'A command that fails');
      b.local(['add', 'button']);
      const file = 'src/components/ui/button.rs';
      b.write({ [file]: `${b.read(file)}// mine\n` });
      b.expectIncludes(b.local(['add', 'button']), 'keep', 'add on a changed file');
      b.expectIncludes(b.read(file), '// mine', file);
      b.local(['add', 'button', '--overwrite']);
      b.expect(!b.read(file).includes('// mine'), '--overwrite kept the change');
    },
  },
  {
    name: 'commands that check ndekoui itself',
    run: (b) => {
      b.local(['check']);
    },
  },
];

// Each item of the registry, in the older edition of Rust. One project per share of
// them, so that they compile side by side: a single one takes twenty minutes.
const SHARES = 5;
const LOCKS = { leptos: LEPTOS_LOCK, dioxus: DIOXUS_LOCK, gpui: GPUI_LOCK };
// The project of someone who keeps one exact version of the framework.
const held = (text, flavour, version) => {
  if (version === undefined) {
    return text;
  }
  const line = new RegExp(`^(${flavour} = (?:\\{ version = )?")[^"]+`, 'm');
  return text.replace(line, `$1=${version}`);
};
const everyItem = (flavour, oldest) => ({
  name: ['every item in', flavour, oldest].filter(Boolean).join(' '),
  isAskedByName: true,
  run: (b, context) => {
    const index = JSON.parse(readFileSync(path.join(context.REGISTRY, flavour, 'index.json'), 'utf8'));
    const names = index.items.map((item) => item.name);
    const members = [];
    for (let share = 0; share < SHARES; share += 1) {
      const member = `share-${share}`;
      members.push(member);
      b.ndekoui(['init', member, '--template', flavour]);
      b.enter(member);
      b.local(['add', ...names.filter((_, place) => place % SHARES === share)]);
      const older = b.read('Cargo.toml').replace('edition = "2024"', 'edition = "2021"');
      b.write({ 'Cargo.toml': held(older, flavour, oldest) });
      if (flavour === 'dioxus') {
        keepWebOnly(b, context);
      }
      if (flavour === 'gpui') {
        keepMacOnly(b, context);
      }
      b.enter('..');
    }
    b.write({ 'Cargo.toml': `[workspace]\nmembers = ${JSON.stringify(members)}\nresolver = "3"\n` });
    b.lock(LOCKS[flavour]);
    const args = ['check', '--workspace'];
    if (flavour !== 'gpui') {
      args.push('--target', 'wasm32-unknown-unknown');
    }
    b.build('cargo', args);
  },
});
// The oldest versions that our crates accept. GPUI has one only.
const SUPPORTED = readFileSync(new URL('../../Cargo.toml', import.meta.url), 'utf8');
const oldestOf = (flavour) => SUPPORTED.match(new RegExp(`^${flavour} = \\{ version = "([^"]+)"`, 'm'))[1];
const EVERY_ITEM = [
  ...FLAVOURS.map((flavour) => everyItem(flavour)),
  ...['leptos', 'dioxus'].map((flavour) => everyItem(flavour, oldestOf(flavour))),
];

export const BLUEPRINTS = [...EVERY_ITEM, ...NEW_PROJECTS, ...EXISTING_PROJECTS, ...COMMANDS];
