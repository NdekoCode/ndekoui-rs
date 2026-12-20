use std::collections::HashMap;

const SCORE_CONTINUE_MATCH: f64 = 1.0;
const SCORE_SPACE_WORD_JUMP: f64 = 0.9;
const SCORE_NON_SPACE_WORD_JUMP: f64 = 0.8;
const SCORE_CHARACTER_JUMP: f64 = 0.17;
const SCORE_TRANSPOSITION: f64 = 0.1;
const PENALTY_SKIPPED: f64 = 0.999;
const PENALTY_CASE_MISMATCH: f64 = 0.9999;
const PENALTY_NOT_COMPLETE: f64 = 0.99;

fn is_gap(character: char) -> bool {
    matches!(
        character,
        '\\' | '/' | '_' | '+' | '.' | '#' | '"' | '@' | '[' | '(' | '{' | '&'
    )
}

fn is_space(character: char) -> bool {
    let is_dash = character == '-';
    character.is_whitespace() || is_dash
}

fn formatted(text: &[char]) -> Vec<char> {
    let mut formatted = Vec::with_capacity(text.len());
    for &character in text {
        if is_space(character) {
            formatted.push(' ');
            continue;
        }
        let lower = character.to_lowercase().next();
        formatted.push(lower.unwrap_or(character));
    }
    formatted
}

struct Scoring {
    value: Vec<char>,
    search: Vec<char>,
    lower_value: Vec<char>,
    lower_search: Vec<char>,
    memo: HashMap<(usize, usize), f64>,
}

impl Scoring {
    fn at(text: &[char], index: Option<usize>) -> Option<char> {
        let index = index?;
        text.get(index).copied()
    }

    fn count(&self, from: usize, to: usize, test: fn(char) -> bool) -> usize {
        if to <= from {
            return 0;
        }
        let skipped = &self.value[from..to];
        skipped.iter().filter(|&&character| test(character)).count()
    }

    fn jump_score(&self, score: f64, value_index: usize, index: usize) -> f64 {
        if index == value_index {
            return score * SCORE_CONTINUE_MATCH;
        }
        let before = Self::at(&self.value, index.checked_sub(1));
        let after_gap = before.is_some_and(is_gap);
        let after_space = before.is_some_and(is_space);
        let skips = value_index > 0;
        let skipped_end = index - 1;
        if after_gap {
            let mut score = score * SCORE_NON_SPACE_WORD_JUMP;
            let breaks = self.count(value_index, skipped_end, is_gap);
            let has_breaks = breaks > 0;
            if has_breaks && skips {
                score *= penalty(breaks);
            }
            return score;
        }
        if after_space {
            let mut score = score * SCORE_SPACE_WORD_JUMP;
            let breaks = self.count(value_index, skipped_end, is_space);
            let has_breaks = breaks > 0;
            if has_breaks && skips {
                score *= penalty(breaks);
            }
            return score;
        }
        let mut score = score * SCORE_CHARACTER_JUMP;
        if skips {
            score *= penalty(index - value_index);
        }
        score
    }

    fn score(&mut self, value_index: usize, search_index: usize) -> f64 {
        let is_search_done = search_index == self.search.len();
        if is_search_done {
            let is_value_done = value_index == self.value.len();
            if is_value_done {
                return SCORE_CONTINUE_MATCH;
            }
            return PENALTY_NOT_COMPLETE;
        }
        let key = (value_index, search_index);
        if let Some(&known) = self.memo.get(&key) {
            return known;
        }
        let wanted = self.lower_search[search_index];
        let next_wanted = Self::at(&self.lower_search, Some(search_index + 1));
        let mut high = 0.0;
        let mut found = find(&self.lower_value, wanted, value_index);
        while let Some(index) = found {
            let mut score = self.score(index + 1, search_index + 1);
            if score > high {
                score = self.jump_score(score, value_index, index);
                let original = Self::at(&self.value, Some(index));
                let searched = Self::at(&self.search, Some(search_index));
                let case_differs = original != searched;
                if case_differs {
                    score *= PENALTY_CASE_MISMATCH;
                }
            }
            let before = Self::at(&self.lower_value, index.checked_sub(1));
            let is_weak = score < SCORE_TRANSPOSITION;
            let swaps_next = before.is_some() && before == next_wanted;
            let repeats = next_wanted == Some(wanted);
            let before_differs = before != Some(wanted);
            let is_swapped = is_weak && swaps_next;
            let is_doubled = repeats && before_differs;
            if is_swapped || is_doubled {
                let transposed = self.score(index + 1, search_index + 2);
                let transposed_score = transposed * SCORE_TRANSPOSITION;
                if transposed_score > score {
                    score = transposed_score;
                }
            }
            if score > high {
                high = score;
            }
            found = find(&self.lower_value, wanted, index + 1);
        }
        self.memo.insert(key, high);
        high
    }
}

fn penalty(skipped: usize) -> f64 {
    let exponent = i32::try_from(skipped).unwrap_or(i32::MAX);
    PENALTY_SKIPPED.powi(exponent)
}

fn find(text: &[char], wanted: char, from: usize) -> Option<usize> {
    let rest = text.get(from..)?;
    let offset = rest.iter().position(|&character| character == wanted)?;
    Some(from + offset)
}

pub fn command_score(value: &str, search: &str, keywords: &[String]) -> f64 {
    let mut full = value.to_string();
    let has_keywords = !keywords.is_empty();
    if has_keywords {
        full.push(' ');
        let joined = keywords.join(" ");
        full.push_str(&joined);
    }
    let value: Vec<char> = full.chars().collect();
    let search: Vec<char> = search.chars().collect();
    let lower_value = formatted(&value);
    let lower_search = formatted(&search);
    let mut scoring = Scoring {
        value,
        search,
        lower_value,
        lower_search,
        memo: HashMap::new(),
    };
    scoring.score(0, 0)
}

pub fn stepped_index(
    count: usize,
    current: Option<usize>,
    delta: isize,
    loops: bool,
) -> Option<usize> {
    let count = isize::try_from(count).ok()?;
    let from = current.and_then(|index| isize::try_from(index).ok());
    let from = from.unwrap_or(-1);
    let mut target = from + delta;
    if loops {
        let before_first = target < 0;
        let past_last = target == count;
        if before_first {
            target = count - 1;
        }
        if past_last {
            target = 0;
        }
    }
    let in_range = target >= 0 && target < count;
    if !in_range {
        return None;
    }
    usize::try_from(target).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(left: f64, right: f64) -> bool {
        (left - right).abs() < 1e-9
    }

    fn score(value: &str, search: &str) -> f64 {
        command_score(value, search, &[])
    }

    #[test]
    fn scores_as_cmdk() {
        assert!(close(score("Create task", ""), 0.99));
        assert!(close(score("Create task", "create task"), 0.9999));
        assert!(close(score("Create task", "ct"), 0.8909109));
        assert!(close(score("Create task", "task"), 0.9));
        assert!(close(score("Assign to me", "me"), 0.9));
        assert!(close(score("Inbox", "ibx"), 0.02883934467711));
        assert!(close(score("Settings", "stteings"), 0.0));
        assert!(close(score("Projects", "xyz"), 0.0));
        assert!(close(score("Go to Projects", "proj"), 0.8909109));
        assert!(close(score("file_name.rs", "name"), 0.792));
        assert!(close(score("Create task", "Create"), 0.99));
        assert!(close(score("aab", "ab"), 0.17));
    }

    #[test]
    fn scores_keywords() {
        let keywords = vec!["preferences".to_string()];
        let set = command_score("Settings", "set", &keywords);
        let preferences = command_score("Settings", "pref", &keywords);
        assert!(close(set, 0.989901));
        assert!(close(preferences, 0.891));
    }

    #[test]
    fn steps_without_loop() {
        assert_eq!(stepped_index(3, None, 1, false), Some(0));
        assert_eq!(stepped_index(3, None, -1, false), None);
        assert_eq!(stepped_index(3, Some(0), 1, false), Some(1));
        assert_eq!(stepped_index(3, Some(2), 1, false), None);
        assert_eq!(stepped_index(3, Some(0), -1, false), None);
        assert_eq!(stepped_index(0, None, 1, false), None);
    }

    #[test]
    fn steps_with_loop() {
        assert_eq!(stepped_index(3, Some(2), 1, true), Some(0));
        assert_eq!(stepped_index(3, Some(0), -1, true), Some(2));
        assert_eq!(stepped_index(3, None, -1, true), Some(2));
    }
}
