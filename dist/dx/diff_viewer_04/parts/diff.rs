#![allow(dead_code, reason = "an item uses only some of the helpers")]

pub const OLD_FILE: &str = r#"use crate::basket::{Basket, Line};

const FREE_FROM: u32 = 5000;

pub fn delivery_price(basket: &Basket) -> u32 {
    let total = basket.total();
    if total > FREE_FROM {
        return 0;
    }
    450
}

pub fn line_price(line: &Line) -> u32 {
    line.price * line.count
}

pub fn receipt(basket: &Basket) -> String {
    let mut text = String::new();
    for line in &basket.lines {
        text.push_str(&line.name);
        text.push('\n');
    }
    text
}

pub fn count(basket: &Basket) -> usize {
    basket.lines.len()
}"#;

pub const NEW_FILE: &str = r#"use crate::basket::{Basket, Line};
use crate::plan::Plan;

const FREE_FROM: u32 = 4000;

const PRICE: u32 = 450;

pub fn delivery_price(basket: &Basket, plan: Plan) -> u32 {
    let total = basket.total();
    if total >= FREE_FROM || plan.is_weekly() {
        return 0;
    }
    PRICE
}

pub fn line_price(line: &Line) -> u32 {
    line.price * line.count
}

pub fn receipt(basket: &Basket) -> String {
    let mut text = String::new();
    for line in &basket.lines {
        text.push_str(&line.name);
        text.push_str(&format!(" x{}", line.count));
        text.push('\n');
    }
    text
}

pub fn count(basket: &Basket) -> usize {
    basket.lines.len()
}"#;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Same,
    Removed,
    Added,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    pub kind: Kind,
    pub text: String,
}

fn piece(kind: Kind, text: &str) -> Piece {
    Piece {
        kind,
        text: text.to_string(),
    }
}

fn common_lengths(old: &[&str], new: &[&str]) -> Vec<Vec<usize>> {
    let mut lengths = vec![vec![0; new.len() + 1]; old.len() + 1];
    for old_index in (0..old.len()).rev() {
        for new_index in (0..new.len()).rev() {
            let is_same = old[old_index] == new[new_index];
            let after_old = lengths[old_index + 1][new_index];
            let after_new = lengths[old_index][new_index + 1];
            let mut length = after_old.max(after_new);
            if is_same {
                length = lengths[old_index + 1][new_index + 1] + 1;
            }
            lengths[old_index][new_index] = length;
        }
    }
    lengths
}

pub fn pieces_between(old: &[&str], new: &[&str]) -> Vec<Piece> {
    let lengths = common_lengths(old, new);
    let mut pieces = Vec::new();
    let mut old_index = 0;
    let mut new_index = 0;
    while old_index < old.len() && new_index < new.len() {
        if old[old_index] == new[new_index] {
            pieces.push(piece(Kind::Same, old[old_index]));
            old_index += 1;
            new_index += 1;
            continue;
        }
        let after_old = lengths[old_index + 1][new_index];
        let after_new = lengths[old_index][new_index + 1];
        if after_old >= after_new {
            pieces.push(piece(Kind::Removed, old[old_index]));
            old_index += 1;
        } else {
            pieces.push(piece(Kind::Added, new[new_index]));
            new_index += 1;
        }
    }
    let removed = old[old_index..].iter();
    pieces.extend(removed.map(|text| piece(Kind::Removed, text)));
    let added = new[new_index..].iter();
    pieces.extend(added.map(|text| piece(Kind::Added, text)));
    pieces
}

pub fn words_of(text: &str) -> Vec<&str> {
    let mut words = Vec::new();
    let mut start = 0;
    let mut was_word = false;
    for (index, letter) in text.char_indices() {
        let is_word = letter.is_alphanumeric() || letter == '_';
        let continues = is_word && was_word;
        if index > start && !continues {
            words.push(&text[start..index]);
            start = index;
        }
        was_word = is_word;
    }
    if start < text.len() {
        words.push(&text[start..]);
    }
    words
}

pub fn word_pieces(old: &str, new: &str) -> Vec<Piece> {
    pieces_between(&words_of(old), &words_of(new))
}

#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub index: usize,
    pub kind: Kind,
    pub old_number: Option<usize>,
    pub new_number: Option<usize>,
    pub text: String,
}

pub fn lines_between(old: &str, new: &str) -> Vec<Line> {
    let old_lines: Vec<&str> = old.lines().collect();
    let new_lines: Vec<&str> = new.lines().collect();
    let mut old_number = 0;
    let mut new_number = 0;
    let mut lines = Vec::new();
    for (index, piece) in pieces_between(&old_lines, &new_lines)
        .into_iter()
        .enumerate()
    {
        let is_in_old = piece.kind != Kind::Added;
        let is_in_new = piece.kind != Kind::Removed;
        old_number += usize::from(is_in_old);
        new_number += usize::from(is_in_new);
        lines.push(Line {
            index,
            kind: piece.kind,
            old_number: is_in_old.then_some(old_number),
            new_number: is_in_new.then_some(new_number),
            text: piece.text,
        });
    }
    lines
}

#[derive(Clone, Debug, PartialEq)]
pub struct Pair {
    pub index: usize,
    pub old: Option<Line>,
    pub new: Option<Line>,
}

impl Pair {
    pub fn is_change(&self) -> bool {
        let is_same = self
            .old
            .as_ref()
            .is_some_and(|line| line.kind == Kind::Same);
        !is_same
    }

    pub fn pieces(&self) -> Vec<Piece> {
        let old = self.old.as_ref().map(|line| line.text.as_str());
        let new = self.new.as_ref().map(|line| line.text.as_str());
        word_pieces(old.unwrap_or_default(), new.unwrap_or_default())
    }
}

fn flush(pairs: &mut Vec<Pair>, removed: &mut Vec<Line>, added: &mut Vec<Line>) {
    let count = removed.len().max(added.len());
    let mut old = removed.drain(..);
    let mut new = added.drain(..);
    for _ in 0..count {
        pairs.push(Pair {
            index: pairs.len(),
            old: old.next(),
            new: new.next(),
        });
    }
}

pub fn pairs_of(lines: Vec<Line>) -> Vec<Pair> {
    let mut pairs = Vec::new();
    let mut removed = Vec::new();
    let mut added = Vec::new();
    for line in lines {
        match line.kind {
            Kind::Removed => removed.push(line),
            Kind::Added => added.push(line),
            Kind::Same => {
                flush(&mut pairs, &mut removed, &mut added);
                pairs.push(Pair {
                    index: pairs.len(),
                    old: Some(line.clone()),
                    new: Some(line),
                });
            }
        }
    }
    flush(&mut pairs, &mut removed, &mut added);
    pairs
}

pub fn count_of_kind(lines: &[Line], kind: Kind) -> usize {
    lines.iter().filter(|line| line.kind == kind).count()
}
