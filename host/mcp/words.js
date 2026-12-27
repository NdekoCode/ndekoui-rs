const MARKS = /[\u0300-\u036f]/g;
const OTHER_CHARACTERS = /[^a-z0-9]+/g;

export function wordsJoined(text, separator) {
  const spaced = text.toLowerCase().replace(OTHER_CHARACTERS, ' ');
  return spaced.trim().replaceAll(' ', separator);
}

export function normalized(text) {
  const withoutMarks = text.normalize('NFD').replace(MARKS, '');
  return wordsJoined(withoutMarks, ' ');
}
