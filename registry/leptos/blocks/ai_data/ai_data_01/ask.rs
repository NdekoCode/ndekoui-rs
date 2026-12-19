use super::data::{Account, PLANS, PlanId, REGIONS, RegionId, renews_this_quarter};

pub const ASK_EXAMPLE: &str = "enterprise in europe over 100 seats";

pub const ASK_FAILED_LINE: &str = "Nothing to filter in that. Name a plan, a region, seats over or under a number, or what renews this quarter.";

#[derive(Clone, Debug, PartialEq)]
pub enum Filter {
    Plan(Vec<PlanId>),
    Region(Vec<RegionId>),
    SeatsOver(f64),
    SeatsUnder(f64),
    Renewal,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FilterKind {
    Plan,
    Region,
    SeatsOver,
    SeatsUnder,
    Renewal,
}

impl FilterKind {
    /// The name React gives the kind, read by the attributes and the
    /// demonstration's presses.
    pub fn name(self) -> &'static str {
        match self {
            Self::Plan => "plan",
            Self::Region => "region",
            Self::SeatsOver => "seatsOver",
            Self::SeatsUnder => "seatsUnder",
            Self::Renewal => "renewal",
        }
    }
}

impl Filter {
    pub fn kind(&self) -> FilterKind {
        match self {
            Self::Plan(_) => FilterKind::Plan,
            Self::Region(_) => FilterKind::Region,
            Self::SeatsOver(_) => FilterKind::SeatsOver,
            Self::SeatsUnder(_) => FilterKind::SeatsUnder,
            Self::Renewal => FilterKind::Renewal,
        }
    }
}

fn plan_phrases_of(plan: PlanId) -> &'static [&'static str] {
    match plan {
        PlanId::Starter => &["starter"],
        PlanId::Team => &["team", "teams"],
        PlanId::Business => &["business"],
        PlanId::Enterprise => &["enterprise", "enterprises"],
    }
}

fn region_phrases_of(region: RegionId) -> &'static [&'static str] {
    match region {
        RegionId::Europe => &["europe", "european", "eu"],
        RegionId::NorthAmerica => &["north america", "north american", "usa", "canada"],
        RegionId::AsiaPacific => &["asia pacific", "asia", "asian", "apac"],
        RegionId::LatinAmerica => &["latin america", "latin american", "latam"],
    }
}

const RENEWAL_PHRASES: [&str; 7] = [
    "renew", "renews", "renewing", "renewal", "renewals", "expires", "expiring",
];

const OVER_PHRASES: [&str; 5] = ["over", "above", "more than", "bigger than", "larger than"];

const UNDER_PHRASES: [&str; 5] = ["under", "below", "fewer than", "less than", "smaller than"];

/// Lower case words between single spaces, with a space at both ends so a
/// phrase is matched whole.
fn sentence_of(text: &str) -> String {
    let lowered = text.to_lowercase();
    let spaced: String = lowered.chars().map(spaced_character_of).collect();
    let words: Vec<&str> = spaced.split_whitespace().collect();
    let joined = words.join(" ");
    format!(" {joined} ")
}

/// A letter or a digit stays, anything else becomes a space.
fn spaced_character_of(character: char) -> char {
    let is_letter = character.is_ascii_lowercase();
    let is_digit = character.is_ascii_digit();
    let is_kept = is_letter || is_digit;
    if is_kept {
        return character;
    }
    ' '
}

fn names(sentence: &str, phrases: &[&str]) -> bool {
    phrases.iter().any(|phrase| {
        let whole = format!(" {phrase} ");
        sentence.contains(&whole)
    })
}

fn is_number_word(word: &str) -> bool {
    let has_digits = !word.is_empty();
    let is_all_digits = word.chars().all(|character| character.is_ascii_digit());
    has_digits && is_all_digits
}

/// The number after the first of `bounds` the sentence names, when the next
/// word is all digits: `over 100`.
fn count_after(sentence: &str, bounds: &[&str]) -> Option<f64> {
    let words: Vec<&str> = sentence.split_whitespace().collect();
    let mut starts = 0..words.len();
    starts.find_map(|start| number_after_any(&words[start..], bounds))
}

/// The number that follows the first of `bounds` found at the start of
/// `words`.
fn number_after_any(words: &[&str], bounds: &[&str]) -> Option<f64> {
    bounds
        .iter()
        .find_map(|bound| number_after_bound(words, bound))
}

/// The number that follows `bound` at the start of `words`.
fn number_after_bound(words: &[&str], bound: &str) -> Option<f64> {
    let bound_words: Vec<&str> = bound.split(' ').collect();
    let length = bound_words.len();
    let head = words.get(..length)?;
    if head != bound_words.as_slice() {
        return None;
    }
    let number = words.get(length)?;
    if !is_number_word(number) {
        return None;
    }
    number.parse::<f64>().ok()
}

/// Reads a plain question into filters with a handful of word lists: no
/// model is called. It returns nothing when the question names nothing the
/// table can filter on.
pub fn filters_of_question(text: &str) -> Option<Vec<Filter>> {
    let sentence = sentence_of(text);
    let mut filters = Vec::new();
    let plans: Vec<PlanId> = PLANS
        .into_iter()
        .filter(|plan| names(&sentence, plan_phrases_of(*plan)))
        .collect();
    if !plans.is_empty() {
        filters.push(Filter::Plan(plans));
    }
    let regions: Vec<RegionId> = REGIONS
        .into_iter()
        .filter(|region| names(&sentence, region_phrases_of(*region)))
        .collect();
    if !regions.is_empty() {
        filters.push(Filter::Region(regions));
    }
    if let Some(over) = count_after(&sentence, &OVER_PHRASES) {
        filters.push(Filter::SeatsOver(over));
    }
    if let Some(under) = count_after(&sentence, &UNDER_PHRASES) {
        filters.push(Filter::SeatsUnder(under));
    }
    if names(&sentence, &RENEWAL_PHRASES) {
        filters.push(Filter::Renewal);
    }
    if filters.is_empty() {
        return None;
    }
    Some(filters)
}

/// A new question adds to what is already asked: it replaces a filter of
/// the same kind and keeps the others in place.
pub fn merged_filters(current: &[Filter], asked: &[Filter]) -> Vec<Filter> {
    let mut merged: Vec<Filter> = current
        .iter()
        .map(|filter| replaced_filter_of(filter, asked))
        .collect();
    let added = asked
        .iter()
        .filter(|filter| !has_kind(current, filter.kind()));
    merged.extend(added.cloned());
    merged
}

fn replaced_filter_of(filter: &Filter, asked: &[Filter]) -> Filter {
    let kind = filter.kind();
    let replacement = asked.iter().find(|candidate| candidate.kind() == kind);
    replacement.unwrap_or(filter).clone()
}

fn has_kind(filters: &[Filter], kind: FilterKind) -> bool {
    filters.iter().any(|filter| filter.kind() == kind)
}

pub fn filter_label_of(filter: &Filter) -> String {
    match filter {
        Filter::Plan(plans) => {
            let labels: Vec<&str> = plans.iter().map(|plan| plan.label()).collect();
            let list = labels.join(" or ");
            format!("Plan: {list}")
        }
        Filter::Region(regions) => {
            let labels: Vec<&str> = regions.iter().map(|region| region.label()).collect();
            let list = labels.join(" or ");
            format!("Region: {list}")
        }
        Filter::SeatsOver(count) => format!("Seats over {count}"),
        Filter::SeatsUnder(count) => format!("Seats under {count}"),
        Filter::Renewal => String::from("Renews this quarter"),
    }
}

pub fn matches_filter(account: &Account, filter: &Filter) -> bool {
    let seats = f64::from(account.seats);
    match filter {
        Filter::Plan(plans) => plans.contains(&account.plan),
        Filter::Region(regions) => regions.contains(&account.region),
        Filter::SeatsOver(count) => seats > *count,
        Filter::SeatsUnder(count) => seats < *count,
        Filter::Renewal => renews_this_quarter(account),
    }
}
