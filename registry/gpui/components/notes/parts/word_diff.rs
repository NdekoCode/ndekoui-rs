use ndekoui_gpui::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    Kept,
    Added,
    Removed,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DiffWord {
    pub text: String,
    pub change: Change,
}

fn common_lengths(old: &[&str], new: &[&str]) -> Vec<Vec<usize>> {
    let empty_row = vec![0; new.len() + 1];
    let mut lengths = vec![empty_row; old.len() + 1];
    for row in (0..old.len()).rev() {
        for column in (0..new.len()).rev() {
            let is_same = old[row] == new[column];
            let below = lengths[row + 1][column];
            let beside = lengths[row][column + 1];
            let diagonal = lengths[row + 1][column + 1] + 1;
            lengths[row][column] = match is_same {
                true => diagonal,
                false => below.max(beside),
            };
        }
    }
    lengths
}

fn diff_word(text: &str, change: Change) -> DiffWord {
    DiffWord {
        text: text.to_string(),
        change,
    }
}

pub fn diff_of(old_text: &str, new_text: &str) -> Vec<DiffWord> {
    let old: Vec<&str> = old_text.split_whitespace().collect();
    let new: Vec<&str> = new_text.split_whitespace().collect();
    let lengths = common_lengths(&old, &new);
    let mut words = Vec::new();
    let mut row = 0;
    let mut column = 0;
    while row < old.len() && column < new.len() {
        if old[row] == new[column] {
            words.push(diff_word(new[column], Change::Kept));
            row += 1;
            column += 1;
            continue;
        }
        let drops_old = lengths[row + 1][column] >= lengths[row][column + 1];
        if drops_old {
            words.push(diff_word(old[row], Change::Removed));
            row += 1;
            continue;
        }
        words.push(diff_word(new[column], Change::Added));
        column += 1;
    }
    let removed = old[row..]
        .iter()
        .map(|word| diff_word(word, Change::Removed));
    words.extend(removed);
    let added = new[column..]
        .iter()
        .map(|word| diff_word(word, Change::Added));
    words.extend(added);
    words
}

pub fn count_of_change(words: &[DiffWord], change: Change) -> usize {
    words.iter().filter(|word| word.change == change).count()
}

impl Change {
    pub fn look(self) -> Look {
        match self {
            Self::Kept => Look::new(),
            Self::Added => Look::new()
                .bg(theme().success.opacity(0.15))
                .text_color(theme().success_foreground)
                .rounded(px(3.0))
                .text_decoration_none(),
            Self::Removed => Look::new()
                .bg(theme().destructive.opacity(0.1))
                .text_color(theme().destructive_ink)
                .rounded(px(3.0))
                .line_through(),
        }
    }
}
