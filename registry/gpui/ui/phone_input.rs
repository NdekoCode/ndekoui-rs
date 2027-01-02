#![allow(dead_code, reason = "a project uses only some of the parts")]

use gpui::Role;
use ndekoui_gpui::icons::ChevronDownIcon;
use ndekoui_gpui::prelude::*;

use crate::components::lib::recipes::control_recipe;
use crate::components::ui::command::{
    Command, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList,
};
use crate::components::ui::field::{Field, FieldDescription, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::popover::{
    Align, OpenChangeReason, Popover, PopoverContent, PopoverTrigger,
};
use crate::components::ui::selected_mark::SelectedMark;

fn group_look(is_invalid: bool) -> Look {
    let foreground = theme().foreground;
    let halo = theme().ring.opacity(0.25);
    let look = control_recipe()
        .flex()
        .h_8()
        .items_stretch()
        .focus_within(move |look| {
            look.border_color(foreground.opacity(0.3))
                .ring(px(3.0), halo)
                .dark(move |look| look.border_color(foreground.opacity(0.25)))
        });
    if !is_invalid {
        return look;
    }
    let destructive = theme().destructive;
    look.border_color(destructive.opacity(0.6))
        .ring_color(destructive.opacity(0.2))
        .dark(move |look| look.ring_color(destructive.opacity(0.4)))
}

fn trigger_look() -> Look {
    let foreground = theme().foreground;
    Look::new()
        .flex()
        .flex_shrink_0()
        .cursor_pointer()
        .items_center()
        .gap(px(6.0))
        .rounded_l(theme().radius_md)
        .pl(px(6.0))
        .pr_2()
        .text_size(px(13.0))
        .tabular()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(move |look| look.bg(foreground.opacity(0.03)))
        .focus_visible(move |look| look.bg(foreground.opacity(0.06)))
        .when_data("popup-open", move |look| look.bg(foreground.opacity(0.05)))
        .disabled(|look| look.pointer_events_none().opacity(0.5))
}

fn code_tile(iso: &'static str) -> impl IntoElement {
    div()
        .flex()
        .h_5()
        .w_7()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_sm)
        .bg(theme().foreground.opacity(0.07))
        .text_size(px(11.0))
        .font_weight(FontWeight::MEDIUM)
        .text_color(theme().foreground.opacity(0.75))
        .child(iso)
}

fn separator_look() -> Look {
    let dark_line = theme().foreground.opacity(0.15);
    Look::new()
        .w(theme().hairline)
        .flex_shrink_0()
        .bg(theme().foreground.opacity(0.12))
        .dark(move |look| look.bg(dark_line))
}

fn field_look() -> Look {
    Look::new()
        .h_full()
        .flex_1()
        .rounded_l(px(0.0))
        .border_0()
        .bg(transparent_black())
        .shadow_css(&[])
        .ring_width(px(0.0))
        .tabular()
        .focus_visible(|look| look.ring_width(px(0.0)))
        .dark(|look| look.bg(transparent_black()))
}

fn problem_look() -> Look {
    Look::new()
        .text_size(px(12.0))
        .line_height(px(16.0))
        .text_color(theme().destructive_ink)
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .starting(|look| look.translate_y(px(-2.0)).opacity(0.0))
        .motion_reduce(|look| look.no_transition())
}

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

fn country_row(listed: Country, is_selected: bool, pick: Callback<Country>) -> impl IntoElement {
    let name = div().min_w_0().flex_1().truncate().child(listed.name);
    let dial = div()
        .look(Look::new().tabular().text_color(theme().muted_foreground))
        .child(format!("+{}", listed.dial));
    let mark = is_selected.then(|| SelectedMark::new().label("Selected"));
    CommandItem::new()
        .key(listed.iso)
        .value(search_text_of(&listed))
        .on_select(move |_: String| pick.call(listed))
        .child(code_tile(listed.iso))
        .child(name)
        .child(dial)
        .children(mark)
}

pub struct PhoneInput {
    key: Key,
    label: SharedString,
    value: PhoneNumber,
    on_value_change: Option<Callback<PhoneNumber>>,
    description: Option<SharedString>,
    error: Option<String>,
    disabled: bool,
    on_blur: Option<Callback<()>>,
    look: Look,
}

component!(PhoneInput);
ndekoui_gpui::default_new!(PhoneInput);

impl PhoneInput {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: SharedString::default(),
            value: PhoneNumber::new(HOME.iso, ""),
            on_value_change: None,
            description: None,
            error: None,
            disabled: false,
            on_blur: None,
            look: Look::new(),
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub fn value(mut self, value: PhoneNumber) -> Self {
        self.value = value;
        self
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(PhoneNumber) + 'static) -> Self {
        self.on_value_change = Some(Callback::new(on_value_change));
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn error(mut self, error: impl Into<Option<String>>) -> Self {
        self.error = error.into();
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_blur(mut self, on_blur: impl Fn(()) + 'static) -> Self {
        self.on_blur = Some(Callback::new(on_blur));
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for PhoneInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_open = use_signal(window, cx, || false);
        let draft = use_signal(window, cx, || None::<String>);
        let value = self.value;
        let disabled = self.disabled;
        let country = country_of(value.iso);
        let iso = country.iso;
        let written = grouped_of(&value.digits, country.groups);
        let shown = draft.get().unwrap_or(written);
        let before = shown.clone();
        let on_value_change = self.on_value_change;
        let change = Callback::new(move |next: PhoneNumber| {
            if let Some(on_value_change) = &on_value_change {
                on_value_change.call(next);
            }
        });
        let change_typed = change.clone();
        let type_text = move |text: String| {
            draft.set(draft_of(&before, &text));
            change_typed.call(read_phone(&text, iso));
        };
        let on_blur = self.on_blur;
        let leave = move |_| {
            draft.set(None);
            if let Some(on_blur) = &on_blur {
                on_blur.call(());
            }
        };
        let digits = value.digits;
        let pick = Callback::new(move |picked: Country| {
            draft.set(None);
            is_open.set(false);
            change.call(national_of(&digits, picked));
        });
        let is_invalid = self.error.is_some();
        let chevron = Look::new()
            .size(px(14.0))
            .text_color(theme().muted_foreground);
        let trigger = PopoverTrigger::new()
            .look(trigger_look())
            .disabled(disabled)
            .aria_label(format!("Country, {}, +{}", country.name, country.dial))
            .child(code_tile(iso))
            .child(format!("+{}", country.dial))
            .child(ChevronDownIcon::new().look(chevron));
        let rows = COUNTRIES
            .iter()
            .copied()
            .map(|listed| country_row(listed, listed.iso == iso, pick.clone()));
        let list = CommandList::new()
            .look(Look::new().max_h_64())
            .child(CommandEmpty::new().child("No country matches your search."))
            .child(CommandGroup::new().children(rows));
        let search = CommandInput::new().placeholder("Search a country or a code");
        let countries = Command::new().label("Countries").child(search).child(list);
        let content = PopoverContent::new()
            .align(Align::Start)
            .look(Look::new().w_72().max_w(vw(100.0) - px(32.0)).p_0())
            .child(countries);
        let picker = Popover::new()
            .open(is_open.get())
            .on_open_change(move |(next, _reason): (bool, OpenChangeReason)| is_open.set(next))
            .child(trigger)
            .child(content);
        let field = Input::new()
            .look(field_look())
            .r#type("tel")
            .disabled(disabled)
            .aria_label(self.label.clone())
            .value(shown)
            .placeholder(sample_of(&country))
            .on_value_change(type_text)
            .on_blur(leave);
        let line = div()
            .look(group_look(is_invalid))
            .child(picker)
            .child(div().look(separator_look()))
            .child(field);
        let description = self
            .description
            .map(|description| FieldDescription::new().child(description));
        let problem = self.error.map(|error| {
            div()
                .id("problem")
                .role(Role::Alert)
                .look(problem_look())
                .child(error)
        });
        Field::new()
            .look(self.look)
            .disabled(disabled)
            .invalid(is_invalid)
            .child(FieldLabel::new().child(self.label))
            .child(line)
            .children(description)
            .children(problem)
    }
}
