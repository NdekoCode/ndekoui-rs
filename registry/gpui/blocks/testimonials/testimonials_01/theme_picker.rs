use ndekoui_gpui::prelude::*;

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::toggle::ToggleSize;
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

use super::data::{QUOTES, THEMES, Theme, ThemeChoice, choice_key_of};

fn thumb_look() -> Look {
    Look::new()
        .bg(theme().card)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.08)).blur_radius(px(2.0))])
        .ring(theme().hairline, theme().foreground.opacity(0.1))
        .dark(|look| {
            look.bg(theme().foreground.opacity(0.09))
                .ring_color(theme().foreground.opacity(0.15))
        })
}

fn item_look() -> Look {
    Look::new()
        .h_7()
        .gap_1p5()
        .rounded(theme().radius_md)
        .px_2p5()
        .text_xs()
        .line_height(rems(1.0))
}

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

fn choice_look_of(choice: Choice, pressed: Option<ThemeChoice>) -> Look {
    let is_pressed = pressed == Some(choice.id);
    let pressed_look = pressed_quiet_of(is_pressed);
    cn([item_look(), pressed_look])
}

pub struct ThemePicker {
    key: Key,
    value: ThemeChoice,
    pressed: Option<ThemeChoice>,
    on_value_change: EventHandler<ThemeChoice>,
}

component!(ThemePicker);

#[allow(dead_code)]
impl ThemePicker {
    #[track_caller]
    pub fn new(value: ThemeChoice) -> Self {
        Self {
            key: Key::here(),
            value,
            pressed: None,
            on_value_change: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: ThemeChoice) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(ThemeChoice) + 'static) -> Self {
        self.on_value_change = Callback::new(on_value_change);
        self
    }
}

impl RenderOnce for ThemePicker {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            value,
            pressed,
            on_value_change,
            ..
        } = self;

        let key = choice_key_of(value);
        let pressed_values = vec![key.to_string()];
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
                on_value_change.call(choice.id);
            }
        };
        ToggleGroup::new()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.05))
                    .flex_wrap()
                    .rounded(theme().radius_lg)
                    .p_0p5(),
            )
            .aria_label("Show the quotes about")
            .value(pressed_values)
            .on_value_change(change)
            .travel(true)
            .size(ToggleSize::Sm)
            .indicator_look(thumb_look())
            .children(choices().into_iter().map(|choice| {
                ToggleGroupItem::new()
                    .key(choice_key_of(choice.id))
                    .look(choice_look_of(choice, pressed))
                    .value(choice_key_of(choice.id))
                    .child(choice.label)
                    .child(
                        div()
                            .look(Look::new().text_color(theme().muted_foreground).tabular())
                            .child(choice.count.to_string()),
                    )
            }))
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
