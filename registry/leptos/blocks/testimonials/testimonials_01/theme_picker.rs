use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::toggle::ToggleSize;
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

use super::data::{QUOTES, THEMES, Theme, ThemeChoice, choice_key_of};

const THUMB: &str = "bg-card shadow-[0_1px_2px_rgb(0_0_0/0.08)] hairline-ring ring-foreground/10 dark:bg-foreground/[0.09] dark:ring-foreground/15";

const ITEM: &str = "h-7 gap-1.5 rounded-md px-2.5 text-xs";

#[derive(Clone, Copy)]
struct Choice {
    id: ThemeChoice,
    label: &'static str,
    count: usize,
}

fn count_of(choice: ThemeChoice) -> usize {
    let ThemeChoice::Theme(theme) = choice else {
        return QUOTES.len();
    };
    let matching = QUOTES.iter().filter(|quote| quote.theme == theme);
    matching.count()
}

fn choice_of_theme(theme: &Theme) -> Choice {
    let id = ThemeChoice::Theme(theme.id);
    Choice {
        id,
        label: theme.label,
        count: count_of(id),
    }
}

fn choices() -> Vec<Choice> {
    let all = Choice {
        id: ThemeChoice::All,
        label: "All quotes",
        count: QUOTES.len(),
    };
    let mut choices = vec![all];
    let theme_choices = THEMES.iter().map(choice_of_theme);
    choices.extend(theme_choices);
    choices
}

fn quotes_word_of(count: usize) -> String {
    if count == 1 {
        return "1 quote".to_string();
    }
    format!("{count} quotes")
}

fn choice_item_of(choice: Choice, pressed: Signal<Option<ThemeChoice>>) -> impl IntoView {
    let class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some(choice.id);
        let pressed_look = pressed_quiet_of(is_pressed);
        cn(&[ITEM, pressed_look])
    });
    view! {
        <ToggleGroupItem value=choice_key_of(choice.id) class=class>
            {choice.label}
            <span class="text-muted-foreground tabular-nums">{choice.count}</span>
        </ToggleGroupItem>
    }
}

/// The themes a visitor can light in the quotes, one at a time, each with its count.
#[component]
pub fn ThemePicker(
    #[prop(into)] value: Signal<ThemeChoice>,
    #[prop(into)] pressed: Signal<Option<ThemeChoice>>,
    on_value_change: Callback<ThemeChoice>,
) -> impl IntoView {
    let pressed_values = Signal::derive(move || {
        let key = choice_key_of(value.get());
        vec![key.to_string()]
    });
    // Pressing the chosen theme again would leave nothing pressed: the choice stays.
    let change = move |next_values: Vec<String>| {
        let Some(next_value) = next_values.first() else {
            return;
        };
        let next_key = next_value.as_str();
        let all_choices = choices();
        let choice = all_choices
            .iter()
            .find(|candidate| choice_key_of(candidate.id) == next_key);
        if let Some(choice) = choice {
            on_value_change.run(choice.id);
        }
    };
    let items = move || {
        let items = choices()
            .into_iter()
            .map(|choice| choice_item_of(choice, pressed));
        items.collect_view()
    };
    view! {
        <ToggleGroup
            attr:aria-label="Show the quotes about"
            value=pressed_values
            on_value_change=change
            travel=true
            size=ToggleSize::Sm
            indicator_class=THUMB
            class="bg-foreground/[0.05] flex-wrap rounded-lg p-0.5"
        >
            {items}
        </ToggleGroup>
    }
}

pub fn spoken_line_of(choice: ThemeChoice) -> String {
    let count = count_of(choice);
    let quotes = quotes_word_of(count);
    let ThemeChoice::Theme(theme_id) = choice else {
        return format!("All {quotes}");
    };
    let theme = THEMES.iter().find(|candidate| candidate.id == theme_id);
    let spoken = theme.map(|theme| theme.spoken);
    let subject = spoken.unwrap_or_default();
    format!("{quotes} about {subject}")
}
