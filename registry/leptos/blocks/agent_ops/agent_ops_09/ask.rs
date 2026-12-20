use super::data::{DIMENSIONS, DimensionId, MEASURES, MeasureId, dimension_values_of};
use super::pivot::{Aggregation, FilterSpec, ValueSpec, Wells};

pub const ASK_EXAMPLE: &str = "average tokens by model per day";

fn measure_words_of(measure: MeasureId) -> &'static [&'static str] {
    match measure {
        MeasureId::Runs => &["runs", "run"],
        MeasureId::Cost => &["cost", "costs", "spend", "spent"],
        MeasureId::Tokens => &["tokens", "token"],
        MeasureId::Duration => &["duration", "time", "long"],
    }
}

fn dimension_words_of(dimension: DimensionId) -> &'static [&'static str] {
    match dimension {
        DimensionId::Agent => &["agent", "agents"],
        DimensionId::Model => &["model", "models"],
        DimensionId::Day => &["day", "days", "daily", "date"],
        DimensionId::Status => &["status", "outcome"],
        DimensionId::Tool => &["tool", "tools"],
    }
}

const AVERAGE_WORDS: [&str; 3] = ["average", "avg", "mean"];

const COUNT_WORDS: [&str; 3] = ["count", "many", "number"];

/// After one of these the next dimensions become rows.
const ROW_WORDS: [&str; 2] = ["by", "and"];

/// After one of these the next dimension becomes the column.
const COLUMN_WORDS: [&str; 4] = ["per", "across", "each", "over"];

const FAILED_WORDS: [&str; 3] = ["failed", "failing", "failures"];

const DONE_WORDS: [&str; 4] = ["done", "finished", "successful", "succeeded"];

const MAX_ROWS: usize = 2;

/// Letters, digits and spaces stay; anything else becomes a space.
fn letter_or_space(character: char) -> char {
    let is_letter = character.is_ascii_lowercase();
    let is_digit = character.is_ascii_digit();
    let is_space = character.is_whitespace();
    if is_letter || is_digit || is_space {
        return character;
    }
    ' '
}

fn words_of(text: &str) -> Vec<String> {
    let lowered = text.to_lowercase();
    let letters: String = lowered.chars().map(letter_or_space).collect();
    let words = letters.split_whitespace().map(str::to_string);
    words.collect()
}

fn has_any(words: &[String], candidates: &[&str]) -> bool {
    words.iter().any(|word| candidates.contains(&word.as_str()))
}

fn measure_of(word: &str) -> Option<MeasureId> {
    MEASURES
        .into_iter()
        .find(|measure| measure_words_of(*measure).contains(&word))
}

fn dimension_of(word: &str) -> Option<DimensionId> {
    DIMENSIONS
        .into_iter()
        .find(|dimension| dimension_words_of(*dimension).contains(&word))
}

fn aggregation_of(words: &[String]) -> Aggregation {
    if has_any(words, &AVERAGE_WORDS) {
        return Aggregation::Avg;
    }
    if has_any(words, &COUNT_WORDS) {
        return Aggregation::Count;
    }
    Aggregation::Sum
}

/// A day is named in full or by its first letters: monday and mon both
/// mean Mon.
fn matches_word(word: &str, value_word: &str, dimension: DimensionId) -> bool {
    if dimension == DimensionId::Day {
        return word.starts_with(value_word);
    }
    word == value_word
}

fn names_word(words: &[String], value_word: &str, dimension: DimensionId) -> bool {
    words
        .iter()
        .any(|word| matches_word(word, value_word, dimension))
}

fn is_named(words: &[String], value: &str, dimension: DimensionId) -> bool {
    let value_words = words_of(value);
    value_words
        .iter()
        .all(|value_word| names_word(words, value_word, dimension))
}

/// "claude sonnet" or "coder" in the question keeps only that value of
/// its dimension.
fn named_filters_of(words: &[String]) -> Vec<FilterSpec> {
    let mut filters = Vec::new();
    for dimension in DIMENSIONS {
        if dimension == DimensionId::Status {
            continue;
        }
        let values = dimension_values_of(dimension);
        let named: Vec<&'static str> = values
            .iter()
            .copied()
            .filter(|value| is_named(words, value, dimension))
            .collect();
        if !named.is_empty() {
            filters.push(FilterSpec {
                field: dimension,
                values: named,
            });
        }
    }
    filters
}

fn status_filter_of(words: &[String]) -> Option<FilterSpec> {
    if has_any(words, &FAILED_WORDS) {
        return Some(FilterSpec {
            field: DimensionId::Status,
            values: vec!["Failed"],
        });
    }
    if has_any(words, &DONE_WORDS) {
        return Some(FilterSpec {
            field: DimensionId::Status,
            values: vec!["Done"],
        });
    }
    None
}

struct Placement {
    rows: Vec<DimensionId>,
    columns: Vec<DimensionId>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Target {
    Rows,
    Columns,
}

/// Walks the words: "by" sends the next dimensions to the rows, "per"
/// sends the next one to the column.
fn placement_of(words: &[String]) -> Placement {
    let mut placement = Placement {
        rows: Vec::new(),
        columns: Vec::new(),
    };
    let mut target = Target::Rows;
    for word in words {
        let word = word.as_str();
        if ROW_WORDS.contains(&word) {
            target = Target::Rows;
            continue;
        }
        if COLUMN_WORDS.contains(&word) {
            target = Target::Columns;
            continue;
        }
        let Some(dimension) = dimension_of(word) else {
            continue;
        };
        let is_row = placement.rows.contains(&dimension);
        let is_column = placement.columns.contains(&dimension);
        if is_row || is_column {
            continue;
        }
        let is_column_target = target == Target::Columns;
        let has_no_column = placement.columns.is_empty();
        let wants_column = is_column_target && has_no_column;
        if wants_column {
            placement.columns.push(dimension);
            continue;
        }
        if placement.rows.len() < MAX_ROWS {
            placement.rows.push(dimension);
        }
    }
    placement
}

/// Reads a plain question into the four wells with a handful of word
/// lists: no model is called. It returns nothing when the question names
/// no field.
pub fn wells_of_question(text: &str) -> Option<Wells> {
    let words = words_of(text);
    let measure = words.iter().find_map(|word| measure_of(word));
    let placement = placement_of(&words);
    let named_filters = named_filters_of(&words);
    let status_filter = status_filter_of(&words);
    let has_measure = measure.is_some();
    let grouped_count = placement.rows.len() + placement.columns.len();
    let has_dimension = grouped_count > 0;
    let has_named_filter = !named_filters.is_empty();
    let has_status_filter = status_filter.is_some();
    let has_filter = has_named_filter || has_status_filter;
    let names_something = has_measure || has_dimension || has_filter;
    if !names_something {
        return None;
    }
    let value = ValueSpec {
        measure: measure.unwrap_or(MeasureId::Runs),
        aggregation: aggregation_of(&words),
    };
    let mut filters = named_filters;
    if let Some(status_filter) = status_filter {
        filters.push(status_filter);
    }
    let mut grouped = placement.rows.clone();
    grouped.extend(&placement.columns);
    let free_filters = filters
        .into_iter()
        .filter(|filter| !grouped.contains(&filter.field));
    Some(Wells {
        filters: free_filters.collect(),
        columns: placement.columns,
        rows: placement.rows,
        values: vec![value],
    })
}
