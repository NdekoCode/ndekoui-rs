//! Line diffs of two texts, as the review group's `diff`: the longest
//! common run of lines decides what stays, the rest is removed or added.

use std::collections::HashMap;

/// What happened to a line between the two versions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineKind {
    Same,
    Added,
    Removed,
}

/// One line of a diff, with its number in each version that holds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiffLine {
    pub key: String,
    pub kind: LineKind,
    pub text: String,
    pub old_number: Option<usize>,
    pub new_number: Option<usize>,
}

/// A run of words in a changed line, marked when the other version lacks it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WordPiece {
    pub text: String,
    pub is_changed: bool,
}

/// The words of a changed line in each version.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WordDiff {
    pub before: Vec<WordPiece>,
    pub after: Vec<WordPiece>,
}

/// Whether a block shows its lines or folds them behind a count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockKind {
    Hunk,
    Fold,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiffBlock {
    pub kind: BlockKind,
    pub key: String,
    pub lines: Vec<DiffLine>,
}

/// How many lines a diff adds and removes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChangeCounts {
    pub additions: usize,
    pub deletions: usize,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Same,
    Remove,
    Add,
}

fn empty_table(rows: usize, columns: usize) -> Vec<Vec<usize>> {
    let width = columns + 1;
    let row = vec![0; width];
    vec![row; rows + 1]
}

/// Lengths of the longest common runs from each pair of positions to the end.
fn common_lengths<T: PartialEq>(before: &[T], after: &[T]) -> Vec<Vec<usize>> {
    let mut table = empty_table(before.len(), after.len());
    for (row, old) in before.iter().enumerate().rev() {
        for (column, new) in after.iter().enumerate().rev() {
            let is_same = old == new;
            if is_same {
                let diagonal = table[row + 1][column + 1];
                table[row][column] = diagonal + 1;
                continue;
            }
            let below = table[row + 1][column];
            let right = table[row][column + 1];
            table[row][column] = below.max(right);
        }
    }
    table
}

fn steps_of<T: PartialEq>(before: &[T], after: &[T]) -> Vec<Step> {
    let table = common_lengths(before, after);
    let mut steps = Vec::new();
    let mut row = 0;
    let mut column = 0;
    while row < before.len() && column < after.len() {
        let is_same = before[row] == after[column];
        if is_same {
            steps.push(Step::Same);
            row += 1;
            column += 1;
            continue;
        }
        let kept_by_removing = table[row + 1][column];
        let kept_by_adding = table[row][column + 1];
        let removes_first = kept_by_removing >= kept_by_adding;
        if removes_first {
            steps.push(Step::Remove);
            row += 1;
            continue;
        }
        steps.push(Step::Add);
        column += 1;
    }
    while row < before.len() {
        steps.push(Step::Remove);
        row += 1;
    }
    while column < after.len() {
        steps.push(Step::Add);
        column += 1;
    }
    steps
}

pub fn line_diff_of(before: &[&str], after: &[&str]) -> Vec<DiffLine> {
    let steps = steps_of(before, after);
    let mut lines = Vec::new();
    let mut old_index = 0;
    let mut new_index = 0;
    for step in steps {
        let old_number = old_index + 1;
        let new_number = new_index + 1;
        if step == Step::Same {
            lines.push(DiffLine {
                key: format!("s{old_number}-{new_number}"),
                kind: LineKind::Same,
                text: after[new_index].to_string(),
                old_number: Some(old_number),
                new_number: Some(new_number),
            });
            old_index += 1;
            new_index += 1;
            continue;
        }
        if step == Step::Remove {
            lines.push(DiffLine {
                key: format!("r{old_number}"),
                kind: LineKind::Removed,
                text: before[old_index].to_string(),
                old_number: Some(old_number),
                new_number: None,
            });
            old_index += 1;
            continue;
        }
        lines.push(DiffLine {
            key: format!("a{new_number}"),
            kind: LineKind::Added,
            text: after[new_index].to_string(),
            old_number: None,
            new_number: Some(new_number),
        });
        new_index += 1;
    }
    lines
}

/// The runs of spaces and of other characters of a text, in order.
fn tokens_of(text: &str) -> Vec<&str> {
    let mut tokens = Vec::new();
    let mut start = 0;
    let mut last_is_space = None;
    for (index, character) in text.char_indices() {
        let is_space = character.is_whitespace();
        let is_new_run = last_is_space != Some(is_space);
        let has_run = index > start;
        if is_new_run && has_run {
            tokens.push(&text[start..index]);
            start = index;
        }
        last_is_space = Some(is_space);
    }
    let has_rest = start < text.len();
    if has_rest {
        tokens.push(&text[start..]);
    }
    tokens
}

fn push_piece(pieces: &mut Vec<WordPiece>, text: &str, is_changed: bool) {
    let last = pieces.last_mut();
    let extended = last.filter(|piece| piece.is_changed == is_changed);
    if let Some(piece) = extended {
        piece.text.push_str(text);
        return;
    }
    pieces.push(WordPiece {
        text: text.to_string(),
        is_changed,
    });
}

pub fn word_diff_of(before: &str, after: &str) -> WordDiff {
    let before_tokens = tokens_of(before);
    let after_tokens = tokens_of(after);
    let steps = steps_of(&before_tokens, &after_tokens);
    let mut before_pieces = Vec::new();
    let mut after_pieces = Vec::new();
    let mut old_index = 0;
    let mut new_index = 0;
    for step in steps {
        if step == Step::Same {
            push_piece(&mut before_pieces, before_tokens[old_index], false);
            push_piece(&mut after_pieces, after_tokens[new_index], false);
            old_index += 1;
            new_index += 1;
            continue;
        }
        if step == Step::Remove {
            push_piece(&mut before_pieces, before_tokens[old_index], true);
            old_index += 1;
            continue;
        }
        push_piece(&mut after_pieces, after_tokens[new_index], true);
        new_index += 1;
    }
    WordDiff {
        before: before_pieces,
        after: after_pieces,
    }
}

/// Pairs the removed and added lines of one change by position, both ways.
fn settle(
    partners: &mut HashMap<String, DiffLine>,
    removed: &mut Vec<DiffLine>,
    added: &mut Vec<DiffLine>,
) {
    let taken_removed = std::mem::take(removed);
    let taken_added = std::mem::take(added);
    for (old, new) in taken_removed.into_iter().zip(taken_added) {
        partners.insert(old.key.clone(), new.clone());
        partners.insert(new.key.clone(), old);
    }
}

/// Pairs each removed line with the added line in the same position of its
/// change, both ways.
pub fn partners_of(lines: &[DiffLine]) -> HashMap<String, DiffLine> {
    let mut partners = HashMap::new();
    let mut removed = Vec::new();
    let mut added = Vec::new();
    for line in lines {
        if line.kind == LineKind::Same {
            settle(&mut partners, &mut removed, &mut added);
            continue;
        }
        if line.kind == LineKind::Removed {
            let is_new_change = !added.is_empty();
            if is_new_change {
                settle(&mut partners, &mut removed, &mut added);
            }
            removed.push(line.clone());
            continue;
        }
        added.push(line.clone());
    }
    settle(&mut partners, &mut removed, &mut added);
    partners
}

fn near_change_of(lines: &[DiffLine], context: usize) -> Vec<bool> {
    let mut is_near = vec![false; lines.len()];
    let last_index = lines.len().saturating_sub(1);
    for (index, line) in lines.iter().enumerate() {
        if line.kind == LineKind::Same {
            continue;
        }
        let first = index.saturating_sub(context);
        let reach = index + context;
        let last = reach.min(last_index);
        is_near[first..=last].fill(true);
    }
    is_near
}

/// Adds a run to the hunk before it, or starts a hunk.
fn append_hunk(blocks: &mut Vec<DiffBlock>, key: String, lines: Vec<DiffLine>) {
    let previous = blocks.last_mut();
    let previous_hunk = previous.filter(|block| block.kind == BlockKind::Hunk);
    if let Some(hunk) = previous_hunk {
        hunk.lines.extend(lines);
        return;
    }
    blocks.push(DiffBlock {
        kind: BlockKind::Hunk,
        key,
        lines,
    });
}

fn close_run(
    blocks: &mut Vec<DiffBlock>,
    run: &mut Vec<DiffLine>,
    run_is_near: bool,
    min_fold: usize,
) {
    let Some(first) = run.first() else {
        return;
    };
    let key = first.key.clone();
    let lines = std::mem::take(run);
    let is_short_run = lines.len() < min_fold;
    let is_hunk = run_is_near || is_short_run;
    if is_hunk {
        append_hunk(blocks, key, lines);
        return;
    }
    blocks.push(DiffBlock {
        kind: BlockKind::Fold,
        key,
        lines,
    });
}

/// Changed lines with `context` lines around them become hunks; the
/// unchanged runs between them fold, unless they are shorter than
/// `min_fold`, which would hide less than the button that replaces them.
pub fn blocks_of(lines: &[DiffLine], context: usize, min_fold: usize) -> Vec<DiffBlock> {
    let is_near = near_change_of(lines, context);
    let mut blocks = Vec::new();
    let mut run = Vec::new();
    let mut run_is_near = true;
    for (line, line_is_near) in lines.iter().zip(is_near) {
        if line_is_near != run_is_near {
            close_run(&mut blocks, &mut run, run_is_near, min_fold);
            run_is_near = line_is_near;
        }
        run.push(line.clone());
    }
    close_run(&mut blocks, &mut run, run_is_near, min_fold);
    blocks
}

fn first_number_of(numbers: impl Iterator<Item = Option<usize>>) -> usize {
    let mut found = numbers.flatten();
    found.next().unwrap_or(0)
}

fn count_of_kind(lines: &[DiffLine], kinds: &[LineKind]) -> usize {
    lines
        .iter()
        .filter(|line| kinds.contains(&line.kind))
        .count()
}

/// "@@ -12,4 +12,6 @@": where the hunk starts in each version and how many
/// lines it covers there.
pub fn hunk_header_of(lines: &[DiffLine]) -> String {
    let old_numbers = lines.iter().map(|line| line.old_number);
    let new_numbers = lines.iter().map(|line| line.new_number);
    let old_start = first_number_of(old_numbers);
    let new_start = first_number_of(new_numbers);
    let old_count = count_of_kind(lines, &[LineKind::Same, LineKind::Removed]);
    let new_count = count_of_kind(lines, &[LineKind::Same, LineKind::Added]);
    format!("@@ -{old_start},{old_count} +{new_start},{new_count} @@")
}

pub fn change_counts_of(lines: &[DiffLine]) -> ChangeCounts {
    let additions = count_of_kind(lines, &[LineKind::Added]);
    let deletions = count_of_kind(lines, &[LineKind::Removed]);
    ChangeCounts {
        additions,
        deletions,
    }
}
