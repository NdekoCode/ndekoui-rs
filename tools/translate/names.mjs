// Names, literals and JSX text, shared by the translator's parts.

const RUST_KEYWORDS = new Set([
  'as', 'async', 'await', 'break', 'const', 'continue', 'crate', 'dyn', 'else', 'enum', 'extern',
  'false', 'fn', 'for', 'gen', 'if', 'impl', 'in', 'let', 'loop', 'match', 'mod', 'move', 'mut',
  'pub', 'ref', 'return', 'self', 'Self', 'static', 'struct', 'super', 'trait', 'true', 'try',
  'type', 'unsafe', 'use', 'where', 'while', 'abstract', 'become', 'box', 'do', 'final', 'macro',
  'override', 'priv', 'typeof', 'unsized', 'virtual', 'yield',
]);

/** `isOpen` is `is_open`, `HTMLElement` is `html_element`. */
export function snake(name) {
  const isScreaming = /^[A-Z0-9_]+$/.test(name);
  if (isScreaming) {
    return name.toLowerCase();
  }
  const split = name
    .replace(/([a-z0-9])([A-Z])/g, '$1_$2')
    .replace(/([A-Z]+)([A-Z][a-z])/g, '$1_$2');
  return split.toLowerCase();
}

/** A module constant: `segment` and `SEGMENT` are `SEGMENT`. */
export function screaming(name) {
  return snake(name).toUpperCase();
}

/** `provider` is `Provider`, `team_member` is `TeamMember`. */
export function pascal(name) {
  const words = snake(name).split('_');
  const capitalised = words.map((word) => word.charAt(0).toUpperCase() + word.slice(1));
  return capitalised.join('');
}

/** The variant a text names: `'run.completed'` is `RunCompleted`,
 * `'Earlier this week'` is `EarlierThisWeek`, and a text that starts with
 * a digit takes a `V` first (`'24h'` is `V24h`). The text itself stays in
 * the text function. */
export function variantName(text) {
  const words = text.replace(/[^A-Za-z0-9]+/g, '_');
  const variant = pascal(words);
  const startsWithDigit = /^[0-9]/.test(variant);
  if (startsWithDigit) {
    return `V${variant}`;
  }
  return variant;
}

/** A name Rust can bind: keywords take the raw form. */
export function ident(name) {
  if (RUST_KEYWORDS.has(name)) {
    return `r#${name}`;
  }
  return name;
}

/** A local name: `isOpen` is `is_open`. */
export function localName(name) {
  return ident(snake(name));
}

/** `PROVIDERS` is `Provider`, `TEAM` is `TeamEntry`. */
export function singularPascal(name) {
  const words = snake(name);
  const isPlural = words.endsWith('s') && !words.endsWith('ss');
  if (isPlural) {
    let singular = words.slice(0, -1);
    const endsWithIes = words.endsWith('ies');
    if (endsWithIes) {
      singular = `${words.slice(0, -3)}y`;
    }
    return pascal(singular);
  }
  return `${pascal(words)}Entry`;
}

/** The longest comment line, as the repository wraps them. */
const COMMENT_WIDTH = 80;

/** The lines of a comment holding `text`, each starting with `prefix`
 * (`///` or `//!`), its words wrapped at `COMMENT_WIDTH`. */
export function commentLines(prefix, text) {
  const lines = [];
  let line = prefix;
  for (const word of text.split(/\s+/)) {
    const candidate = `${line} ${word}`;
    const fits = candidate.length <= COMMENT_WIDTH;
    const isFirstWord = line === prefix;
    if (fits || isFirstWord) {
      line = candidate;
      continue;
    }
    lines.push(line);
    line = `${prefix} ${word}`;
  }
  lines.push(line);
  return lines;
}

/** A Rust string literal holding `text`. */
export function rustString(text) {
  let escaped = '';
  for (const character of text) {
    const code = character.codePointAt(0);
    if (character === '\\') {
      escaped += '\\\\';
    } else if (character === '"') {
      escaped += '\\"';
    } else if (character === '\n') {
      escaped += '\\n';
    } else if (character === '\t') {
      escaped += '\\t';
    } else if (code < 0x20) {
      escaped += `\\u{${code.toString(16)}}`;
    } else {
      escaped += character;
    }
  }
  return `"${escaped}"`;
}

/** Text for a Dioxus format string: braces doubled. */
export function formatText(text) {
  const escaped = rustString(text).slice(1, -1);
  return escaped.replaceAll('{', '{{').replaceAll('}', '}}');
}

const ENTITIES = {
  amp: '&', lt: '<', gt: '>', quot: '"', apos: "'", nbsp: ' ', copy: '©', reg: '®',
  hellip: '…', mdash: '—', ndash: '–', middot: '·', times: '×',
  rarr: '→', larr: '←', uarr: '↑', darr: '↓', bull: '•', trade: '™',
  lsquo: '‘', rsquo: '’', ldquo: '“', rdquo: '”', deg: '°', thinsp: ' ',
};

function decodeEntities(text) {
  return text.replace(/&(#x[0-9a-fA-F]+|#[0-9]+|[a-zA-Z]+);/g, (whole, body) => {
    if (body.startsWith('#x')) {
      return String.fromCodePoint(Number.parseInt(body.slice(2), 16));
    }
    if (body.startsWith('#')) {
      return String.fromCodePoint(Number.parseInt(body.slice(1), 10));
    }
    const known = ENTITIES[body];
    if (known === undefined) {
      return whole;
    }
    return known;
  });
}

/** JSX text as React reads it: lines trimmed and joined with a space,
 * blank lines dropped, entities decoded. Empty when nothing is left. */
export function jsxText(raw) {
  const lines = raw.split(/\r\n|\n|\r/);
  let lastNonEmpty = -1;
  for (let index = 0; index < lines.length; index++) {
    const hasText = /[^ \t]/.test(lines[index]);
    if (hasText) {
      lastNonEmpty = index;
    }
  }
  let text = '';
  for (let index = 0; index < lines.length; index++) {
    const isFirst = index === 0;
    const isLast = index === lines.length - 1;
    const isLastNonEmpty = index === lastNonEmpty;
    let line = lines[index].replace(/\t/g, ' ');
    if (!isFirst) {
      line = line.replace(/^[ ]+/, '');
    }
    if (!isLast) {
      line = line.replace(/[ ]+$/, '');
    }
    if (line === '') {
      continue;
    }
    if (!isLastNonEmpty) {
      line += ' ';
    }
    text += line;
  }
  return decodeEntities(text);
}

/** React's names for DOM attributes that differ from HTML's. */
export const REACT_ATTRIBUTES = {
  className: 'class',
  htmlFor: 'for',
  tabIndex: 'tabindex',
  readOnly: 'readonly',
  maxLength: 'maxlength',
  minLength: 'minlength',
  autoComplete: 'autocomplete',
  autoCapitalize: 'autocapitalize',
  spellCheck: 'spellcheck',
  inputMode: 'inputmode',
  enterKeyHint: 'enterkeyhint',
  contentEditable: 'contenteditable',
  crossOrigin: 'crossorigin',
  dateTime: 'datetime',
  colSpan: 'colspan',
  rowSpan: 'rowspan',
  encType: 'enctype',
  srcSet: 'srcset',
  referrerPolicy: 'referrerpolicy',
  fetchPriority: 'fetchpriority',
  accessKey: 'accesskey',
  strokeWidth: 'stroke-width',
  strokeLinecap: 'stroke-linecap',
  strokeLinejoin: 'stroke-linejoin',
  strokeDasharray: 'stroke-dasharray',
  strokeDashoffset: 'stroke-dashoffset',
  strokeMiterlimit: 'stroke-miterlimit',
  strokeOpacity: 'stroke-opacity',
  fillOpacity: 'fill-opacity',
  fillRule: 'fill-rule',
  clipRule: 'clip-rule',
  clipPath: 'clip-path',
  stopColor: 'stop-color',
  stopOpacity: 'stop-opacity',
  textAnchor: 'text-anchor',
  dominantBaseline: 'dominant-baseline',
  vectorEffect: 'vector-effect',
  shapeRendering: 'shape-rendering',
  pointerEvents: 'pointer-events',
  fontSize: 'font-size',
  fontWeight: 'font-weight',
  fontFamily: 'font-family',
  letterSpacing: 'letter-spacing',
  colorInterpolationFilters: 'color-interpolation-filters',
  floodColor: 'flood-color',
  floodOpacity: 'flood-opacity',
  markerEnd: 'marker-end',
  markerStart: 'marker-start',
  transformOrigin: 'transform-origin',
  xlinkHref: 'xlink:href',
  xmlnsXlink: 'xmlns:xlink',
};

/** Attributes React draws as present or absent. */
export const BOOLEAN_ATTRIBUTES = new Set([
  'disabled', 'hidden', 'checked', 'readonly', 'required', 'multiple', 'open', 'selected',
  'autofocus', 'inert', 'novalidate', 'reversed', 'default', 'loop', 'muted', 'playsinline',
  'controls', 'autoplay', 'async', 'defer', 'formnovalidate', 'itemscope', 'nomodule',
]);

/** HTML attributes Dioxus names with an identifier: the rest are written
 * with their HTML name in quotes. */
export const DIOXUS_ATTRIBUTES = new Set([
  'class', 'id', 'for', 'type', 'href', 'role', 'title', 'placeholder', 'name', 'value', 'tabindex',
  'style', 'src', 'alt', 'target', 'rel', 'disabled', 'hidden', 'lang', 'dir', 'width', 'height',
  'autocomplete', 'readonly', 'required', 'min', 'max', 'step', 'rows', 'cols', 'download',
  'datetime', 'colspan', 'rowspan', 'checked', 'multiple', 'selected', 'open', 'inert', 'spellcheck',
  'maxlength', 'minlength', 'inputmode', 'pattern', 'action', 'method', 'loading', 'decoding',
]);

/** The Dioxus name of an HTML attribute on an element: `aria-label` is
 * `aria_label`, `for` is `r#for`, `data-slot` stays `"data-slot"`. */
export function dioxusAttribute(name) {
  const isAria = name.startsWith('aria-');
  if (isAria) {
    return name.replaceAll('-', '_');
  }
  const isKnown = DIOXUS_ATTRIBUTES.has(name);
  if (isKnown) {
    return ident(name);
  }
  return JSON.stringify(name);
}

/** Properties React writes without a unit when given a number. */
const UNITLESS = new Set([
  'opacity', 'zIndex', 'fontWeight', 'lineHeight', 'flex', 'flexGrow', 'flexShrink', 'order',
  'scale', 'zoom', 'gridRow', 'gridColumn', 'columnCount', 'fillOpacity', 'strokeOpacity',
  'animationIterationCount', 'aspectRatio', 'tabSize', 'orphans', 'widows', 'strokeWidth',
]);

/** `transitionDelay` is `transition-delay`; `--chip` stays. */
export function cssProperty(name) {
  const isCustom = name.startsWith('--');
  if (isCustom) {
    return name;
  }
  const kebab = name.replace(/[A-Z]/g, (letter) => `-${letter.toLowerCase()}`);
  const isVendor = /^(webkit|moz|ms)-/.test(kebab);
  if (isVendor) {
    return `-${kebab}`;
  }
  return kebab;
}

/** Whether React adds `px` to a number given for `name`. */
export function takesPixels(name) {
  const isCustom = name.startsWith('--');
  if (isCustom) {
    return false;
  }
  return !UNITLESS.has(name);
}
