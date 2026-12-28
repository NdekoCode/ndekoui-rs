import { normalized } from './words.js';

// The scores of cli/src/mcp/search.rs. tools/mcp/compare.mjs checks that both
// rank alike.
const SCORES = {
  title: { prefix: 100, wordStart: 80, inside: 40 },
  name: { prefix: 90, wordStart: 70, inside: 30 },
  category: { prefix: 60, wordStart: 50, inside: 20 },
  kind: { prefix: 45, wordStart: 45, inside: 0 },
  description: { prefix: 25, wordStart: 20, inside: 5 },
};
const FIELDS = Object.keys(SCORES);
const EXACT_TITLE_BONUS = 60;
const TITLE_PHRASE_BONUS = 30;
const SHORTEST_INNER_TOKEN = 2;
const LOGIN_WORDS = ['login', 'logon', 'signin', 'signup', 'register'];
const LOGIN_CATEGORY = 'auth';

const KIND_TERMS = {
  primitive: 'primitive primitives',
  lib: 'primitive primitives',
  component: 'component components',
  block: 'block blocks',
  template: 'template templates',
  motion: 'motion animation',
};

export function searchRecordOf(item) {
  return {
    item,
    title: normalized(item.title),
    name: normalized(item.name),
    category: normalized(item.category),
    kind: KIND_TERMS[item.kind],
    description: normalized(item.description),
  };
}

function fieldScore(text, token, scores) {
  if (text.startsWith(token)) {
    return scores.prefix;
  }
  if (text.includes(` ${token}`)) {
    return scores.wordStart;
  }
  const isLongEnough = token.length >= SHORTEST_INNER_TOKEN;
  const isInside = isLongEnough && text.includes(token);
  if (isInside) {
    return scores.inside;
  }
  return 0;
}

function tokenScore(record, token) {
  let best = 0;
  for (const field of FIELDS) {
    const score = fieldScore(record[field], token, SCORES[field]);
    best = Math.max(best, score);
  }
  return best;
}

function phraseBonus(title, query) {
  if (title === query) {
    return EXACT_TITLE_BONUS;
  }
  if (title.startsWith(query)) {
    return TITLE_PHRASE_BONUS;
  }
  return 0;
}

function scoreOf(record, query, tokens) {
  let matched = 0;
  let total = 0;
  for (const [token, count] of tokens) {
    const score = tokenScore(record, token);
    if (score > 0) {
      matched += count;
    }
    total += score * count;
  }
  return { matched, score: total + phraseBonus(record.title, query) };
}

function compareFound(first, second) {
  const byScore = second.score - first.score;
  if (byScore !== 0) {
    return byScore;
  }
  return first.item.title.length - second.item.title.length;
}

function catalogueWord(word) {
  if (LOGIN_WORDS.includes(word)) {
    return LOGIN_CATEGORY;
  }
  return word;
}

// A word asked twice counts twice, and is looked for once.
function tokensOf(words) {
  const tokens = new Map();
  for (const word of words) {
    const token = catalogueWord(word);
    const count = tokens.get(token) ?? 0;
    tokens.set(token, count + 1);
  }
  return tokens;
}

// Keeps the items with the most words of the query, which are the items with
// all of them when there are some.
export function itemsFound(records, asked) {
  const query = normalized(asked);
  const words = query.split(' ').filter(Boolean);
  const tokens = tokensOf(words);
  let mostMatched = 1;
  const ranked = [];
  for (const record of records) {
    const { matched, score } = scoreOf(record, query, tokens);
    mostMatched = Math.max(mostMatched, matched);
    ranked.push({ item: record.item, matched, score });
  }
  const best = ranked.filter(({ matched }) => matched === mostMatched);
  best.sort(compareFound);
  return { found: best.map(({ item }) => item), isPartial: mostMatched < words.length };
}
