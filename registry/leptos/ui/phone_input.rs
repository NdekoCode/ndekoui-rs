#![allow(dead_code, reason = "a project uses only some of the parts")]

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::ChevronDownIcon;

use crate::components::lib::recipes::CONTROL_RECIPE;
use crate::components::ui::command::{
    Command, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList,
};
use crate::components::ui::field::{Field, FieldDescription, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::popover::{
    Align, OpenChangeReason, Popover, PopoverContent, PopoverTrigger,
};
use crate::components::ui::selected_mark::SelectedMark;

const GROUP: &str = "flex h-8 items-stretch focus-within:border-foreground/30 focus-within:ring-ring/25 dark:focus-within:border-foreground/25 focus-within:ring-[3px]";

const GROUP_INVALID: &str = "border-destructive/60 ring-destructive/20 dark:ring-destructive/40";

const TRIGGER: &str = "hover:bg-foreground/[0.03] focus-visible:bg-foreground/[0.06] data-popup-open:bg-foreground/[0.05] flex shrink-0 cursor-pointer items-center gap-1.5 rounded-l-md ps-1.5 pe-2 text-[13px] tabular-nums transition-colors duration-150 outline-none disabled:pointer-events-none disabled:opacity-50";

const CODE_TILE: &str = "bg-foreground/[0.07] text-muted-foreground inline-flex h-5 w-7 shrink-0 items-center justify-center rounded-sm text-[11px] font-medium";

const SEPARATOR: &str = "bg-foreground/12 dark:bg-foreground/15 w-(--hairline) shrink-0";

const FIELD: &str = "h-full flex-1 rounded-l-none border-0 bg-transparent shadow-none ring-0 tabular-nums focus-visible:ring-0 dark:bg-transparent";

const PROBLEM: &str = "text-destructive-ink text-xs transition-[opacity,translate] duration-200 ease-(--ease-out-strong) starting:-translate-y-0.5 starting:opacity-0 motion-reduce:transition-none";

const SAMPLE_DIGITS: &str = "20155501234567";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Country {
    pub iso: &'static str,
    pub name: &'static str,
    pub dial: &'static str,
    pub shortest: usize,
    pub groups: &'static [usize],
}

const fn country(
    iso: &'static str,
    name: &'static str,
    dial: &'static str,
    shortest: usize,
    groups: &'static [usize],
) -> Country {
    Country {
        iso,
        name,
        dial,
        shortest,
        groups,
    }
}

pub const COUNTRIES: [Country; 42] = [
    country("AR", "Argentina", "54", 10, &[2, 4, 4]),
    country("AU", "Australia", "61", 9, &[3, 3, 3]),
    country("AT", "Austria", "43", 9, &[3, 3, 5]),
    country("BE", "Belgium", "32", 8, &[3, 2, 2, 2]),
    country("BR", "Brazil", "55", 10, &[2, 5, 4]),
    country("CM", "Cameroon", "237", 9, &[1, 2, 2, 2, 2]),
    country("CA", "Canada", "1", 10, &[3, 3, 4]),
    country("CL", "Chile", "56", 9, &[1, 4, 4]),
    country("CO", "Colombia", "57", 10, &[3, 3, 4]),
    country("CZ", "Czechia", "420", 9, &[3, 3, 3]),
    country("DK", "Denmark", "45", 8, &[2, 2, 2, 2]),
    country("CD", "DR Congo", "243", 9, &[3, 3, 3]),
    country("EG", "Egypt", "20", 9, &[3, 3, 4]),
    country("FI", "Finland", "358", 7, &[2, 3, 4]),
    country("FR", "France", "33", 9, &[1, 2, 2, 2, 2]),
    country("DE", "Germany", "49", 7, &[3, 4, 4]),
    country("GH", "Ghana", "233", 9, &[2, 3, 4]),
    country("IN", "India", "91", 10, &[5, 5]),
    country("IE", "Ireland", "353", 7, &[2, 3, 4]),
    country("IT", "Italy", "39", 8, &[3, 3, 4]),
    country("CI", "Ivory Coast", "225", 10, &[2, 2, 2, 2, 2]),
    country("JP", "Japan", "81", 9, &[2, 4, 4]),
    country("KE", "Kenya", "254", 9, &[3, 3, 3]),
    country("LU", "Luxembourg", "352", 6, &[3, 3, 3]),
    country("MX", "Mexico", "52", 10, &[2, 4, 4]),
    country("MA", "Morocco", "212", 9, &[1, 2, 2, 2, 2]),
    country("NL", "Netherlands", "31", 9, &[1, 4, 4]),
    country("NZ", "New Zealand", "64", 8, &[2, 3, 5]),
    country("NG", "Nigeria", "234", 8, &[3, 3, 4]),
    country("NO", "Norway", "47", 8, &[3, 2, 3]),
    country("PL", "Poland", "48", 9, &[3, 3, 3]),
    country("PT", "Portugal", "351", 9, &[3, 3, 3]),
    country("RW", "Rwanda", "250", 9, &[3, 3, 3]),
    country("SN", "Senegal", "221", 9, &[2, 3, 2, 2]),
    country("SG", "Singapore", "65", 8, &[4, 4]),
    country("ZA", "South Africa", "27", 9, &[2, 3, 4]),
    country("KR", "South Korea", "82", 9, &[2, 4, 4]),
    country("ES", "Spain", "34", 9, &[3, 3, 3]),
    country("SE", "Sweden", "46", 7, &[2, 3, 4]),
    country("CH", "Switzerland", "41", 9, &[2, 3, 2, 2]),
    country("GB", "United Kingdom", "44", 9, &[4, 6]),
    country("US", "United States", "1", 10, &[3, 3, 4]),
];

const HOME: Country = COUNTRIES[COUNTRIES.len() - 1];

pub fn country_of(iso: &str) -> Country {
    let found = COUNTRIES.iter().find(|country| country.iso == iso);
    found.copied().unwrap_or(HOME)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PhoneNumber {
    pub iso: &'static str,
    pub digits: String,
}

impl PhoneNumber {
    pub fn new(iso: &'static str, digits: impl Into<String>) -> Self {
        Self {
            iso,
            digits: digits.into(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.digits.is_empty()
    }

    pub fn is_complete(&self) -> bool {
        self.digits.len() >= country_of(self.iso).shortest
    }

    pub fn international(&self) -> String {
        let country = country_of(self.iso);
        let national = grouped_of(&self.digits, country.groups);
        format!("+{} {national}", country.dial)
    }
}

fn grouped_of(digits: &str, groups: &[usize]) -> String {
    let mut parts = Vec::new();
    let mut rest = digits;
    for length in groups {
        if rest.is_empty() {
            break;
        }
        let (part, tail) = rest.split_at(rest.len().min(*length));
        parts.push(part);
        rest = tail;
    }
    parts.join(" ")
}

fn longest_of(country: &Country) -> usize {
    country.groups.iter().sum()
}

fn sample_of(country: &Country) -> String {
    grouped_of(SAMPLE_DIGITS, country.groups)
}

fn digits_of(text: &str) -> String {
    text.chars().filter(char::is_ascii_digit).collect()
}

fn dialled_country_of(digits: &str, current: Country) -> Option<Country> {
    if digits.starts_with(current.dial) {
        return Some(current);
    }
    let matching = COUNTRIES
        .iter()
        .filter(|country| digits.starts_with(country.dial));
    matching.max_by_key(|country| country.dial.len()).copied()
}

fn national_of(digits: &str, country: Country) -> PhoneNumber {
    let is_too_long = digits.len() > longest_of(&country);
    let without_trunk = digits.strip_prefix('0').filter(|_| is_too_long);
    let kept = without_trunk.unwrap_or(digits);
    let kept: String = kept.chars().take(longest_of(&country)).collect();
    PhoneNumber::new(country.iso, kept)
}

fn read_phone(text: &str, iso: &str) -> PhoneNumber {
    let current = country_of(iso);
    let digits = digits_of(text);
    let is_international = text.trim_start().starts_with('+');
    if !is_international {
        return national_of(&digits, current);
    }
    let Some(country) = dialled_country_of(&digits, current) else {
        return PhoneNumber::new(current.iso, "");
    };
    let national = &digits[country.dial.len()..];
    national_of(national, country)
}

fn is_typed_at_end(before: &str, after: &str) -> bool {
    let is_longer = after.starts_with(before);
    let is_shorter = before.starts_with(after);
    is_longer || is_shorter
}

fn draft_of(before: &str, text: &str) -> Option<String> {
    let is_unfinished_code = text.starts_with('+') && digits_of(text).len() < 4;
    let is_in_the_middle = !is_typed_at_end(before, text);
    let is_kept = is_unfinished_code || is_in_the_middle;
    is_kept.then(|| text.to_string())
}

fn search_text_of(country: &Country) -> String {
    format!("{} +{} {}", country.name, country.dial, country.iso)
}

fn group_state_of(is_invalid: bool) -> &'static str {
    if is_invalid {
        return GROUP_INVALID;
    }
    ""
}

#[component]
pub fn PhoneInput(
    #[prop(into)] label: String,
    #[prop(into)] value: Signal<PhoneNumber>,
    #[prop(into)] on_value_change: Callback<PhoneNumber>,
    #[prop(into, optional)] description: MaybeProp<String>,
    #[prop(into, optional)] error: MaybeProp<String>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] on_blur: Option<Callback<ev::FocusEvent>>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let is_open = RwSignal::new(false);
    let draft = RwSignal::new(None::<String>);
    let country = Memo::new(move |_| value.with(|value| country_of(value.iso)));
    let shown = Signal::derive(move || {
        let groups = country.get().groups;
        let written = value.with(|value| grouped_of(&value.digits, groups));
        draft.get().unwrap_or(written)
    });
    let type_text = move |text: String| {
        let before = shown.get_untracked();
        let iso = country.get_untracked().iso;
        draft.set(draft_of(&before, &text));
        on_value_change.run(read_phone(&text, iso));
    };
    let leave = move |event: ev::FocusEvent| {
        draft.set(None);
        if let Some(on_blur) = on_blur {
            on_blur.run(event);
        }
    };
    let change_open = move |(next, _reason): (bool, OpenChangeReason)| is_open.set(next);
    let pick = Callback::new(move |picked: Country| {
        let digits = value.with_untracked(|value| value.digits.clone());
        draft.set(None);
        is_open.set(false);
        on_value_change.run(national_of(&digits, picked));
    });
    let is_invalid = Signal::derive(move || error.get().is_some());
    let group_class = move || cn(&[CONTROL_RECIPE, GROUP, group_state_of(is_invalid.get())]);
    let trigger_label = move || {
        let country = country.get();
        format!("Country, {}, +{}", country.name, country.dial)
    };
    let placeholder = move || sample_of(&country.get());
    let countries = move || {
        let rows = COUNTRIES.into_iter().map(move |listed| {
            let is_selected = move || country.get().iso == listed.iso;
            let select = move |_: String| pick.run(listed);
            view! {
                <CommandItem value=search_text_of(&listed) on_select=select>
                    <span class=CODE_TILE>{listed.iso}</span>
                    <span class="min-w-0 flex-1 truncate">{listed.name}</span>
                    <span class="text-muted-foreground tabular-nums">
                        {format!("+{}", listed.dial)}
                    </span>
                    <Show when=is_selected>
                        <SelectedMark label="Selected" />
                    </Show>
                </CommandItem>
            }
        });
        rows.collect_view()
    };
    let description_line = move || {
        let text = description.get()?;
        let line = view! { <FieldDescription>{text}</FieldDescription> };
        Some(line)
    };
    let error_line = move || {
        let text = error.get()?;
        let line = view! {
            <p role="alert" class=PROBLEM>
                {text}
            </p>
        };
        Some(line)
    };
    view! {
        <Field class=class disabled=disabled invalid=is_invalid>
            <FieldLabel>{label}</FieldLabel>
            <div class=group_class>
                <Popover open=is_open on_open_change=change_open>
                    <PopoverTrigger class=TRIGGER disabled=disabled attr:aria-label=trigger_label>
                        <span class=CODE_TILE>{move || country.get().iso}</span>
                        {move || format!("+{}", country.get().dial)}
                        <ChevronDownIcon class="text-muted-foreground size-3.5" />
                    </PopoverTrigger>
                    <PopoverContent align=Align::Start class="w-72 max-w-[calc(100vw-2rem)] p-0">
                        <Command label="Countries">
                            <CommandInput placeholder="Search a country or a code" />
                            <CommandList class="max-h-64">
                                <CommandEmpty>"No country matches your search."</CommandEmpty>
                                <CommandGroup>{countries()}</CommandGroup>
                            </CommandList>
                        </Command>
                    </PopoverContent>
                </Popover>
                <span aria-hidden="true" class=SEPARATOR></span>
                <Input
                    class=FIELD
                    disabled=disabled
                    value=shown
                    on_value_change=type_text
                    attr:r#type="tel"
                    attr:inputmode="tel"
                    attr:autocomplete="tel"
                    attr:placeholder=placeholder
                    on:blur=leave
                />
            </div>
            {description_line}
            {error_line}
        </Field>
    }
}
