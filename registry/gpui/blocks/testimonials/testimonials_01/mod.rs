pub mod data;
pub mod quote_card;
pub mod theme_picker;

use ndekoui_gpui::frames::use_box;
use ndekoui_gpui::icons::QuoteIcon;
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::lib::demonstration::{PRESS_LEAD_MS, use_press};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::live_region::LiveRegion;

use self::data::{QUOTES, Quote, SECTION, ThemeChoice, ThemeId};
use self::quote_card::QuoteCard;
use self::theme_picker::{ThemePicker, spoken_line_of};

const DEMO_THEMES: [ThemeChoice; 4] = [
    ThemeChoice::Theme(ThemeId::Replies),
    ThemeChoice::Theme(ThemeId::Handoffs),
    ThemeChoice::Theme(ThemeId::Setup),
    ThemeChoice::All,
];

/// The widths of the block from which the quotes stand in two, then in three columns, less its margins.
const MEDIUM: Pixels = px(544.0);

const WIDE: Pixels = px(848.0);

const LETTERS_PER_LINE: usize = 42;

/// What a card holds beside its text: its margins and the person.
const CARD_LINES: usize = 4;

const FIRST_PICK_MS: f64 = 2200.0;

const READ_MS: f64 = 3400.0;

const LOOP_AFTER_MS: f64 = 2600.0;

fn delay_before_pick(index: usize) -> f64 {
    if index == 0 {
        return FIRST_PICK_MS;
    }
    READ_MS
}

fn column_count_of(width: Pixels) -> usize {
    if width >= WIDE {
        return 3;
    }
    if width >= MEDIUM {
        return 2;
    }
    1
}

/// About how tall a card is, in lines of its text.
fn lines_of(quote: &Quote) -> usize {
    let letters: usize = quote.parts.iter().map(|part| part.text().len()).sum();
    CARD_LINES + letters.div_ceil(LETTERS_PER_LINE)
}

/// Fills a column up to `tallest` lines before it starts the next one.
fn filled_columns(quotes: &'static [Quote], tallest: usize) -> Vec<&'static [Quote]> {
    let mut columns = Vec::new();
    let mut start = 0;
    let mut height = 0;
    for (index, quote) in quotes.iter().enumerate() {
        let lines = lines_of(quote);
        let is_full = index > start && height + lines > tallest;
        if is_full {
            columns.push(&quotes[start..index]);
            start = index;
            height = 0;
        }
        height += lines;
    }
    columns.push(&quotes[start..]);
    columns
}

/// Shares the quotes out, in their order, in columns as even as they can be.
fn columns_of(quotes: &'static [Quote], count: usize) -> Vec<&'static [Quote]> {
    let total: usize = quotes.iter().map(lines_of).sum();
    let mut heights = total.div_ceil(count)..=total;
    let tallest = heights.find(|height| filled_columns(quotes, *height).len() <= count);
    filled_columns(quotes, tallest.unwrap_or(total))
}

fn demo_steps_of(press: Callback<ThemeChoice>, theme: Signal<ThemeChoice>) -> Vec<AutoplayStep> {
    let mut steps = Vec::new();
    for (index, choice) in DEMO_THEMES.into_iter().enumerate() {
        let after = delay_before_pick(index);
        steps.push(AutoplayStep::new(after, {
            let choice = choice.clone();
            let press = press.clone();
            move || press.call(choice)
        }));
        steps.push(AutoplayStep::new(PRESS_LEAD_MS as f64, {
            let theme = theme.clone();
            move || theme.set(choice)
        }));
    }
    steps
}

pub struct Testimonials01 {
    key: Key,
}

component!(Testimonials01);
ndekoui_gpui::default_new!(Testimonials01);

#[allow(dead_code)]
impl Testimonials01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Testimonials01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let choice = use_signal(window, cx, || ThemeChoice::All);
        let message = use_signal(window, cx, String::new);
        let (pressed, press) = use_press::<ThemeChoice>(window, cx);
        let start_over = {
            let choice = choice.clone();
            move || choice.set(ThemeChoice::All)
        };
        let options = AutoplayOptions::new()
            .loop_after(LOOP_AFTER_MS)
            .on_reset(start_over);
        let autoplay = use_autoplay(window, cx, demo_steps_of(press, choice), options);
        let pick = {
            let message = message.clone();
            let choice = choice.clone();
            move |picked: ThemeChoice| {
                choice.set(picked);
                message.set(spoken_line_of(picked));
            }
        };
        let chosen = choice();
        let area = use_box(window, cx);
        let width = area.get().map_or(WIDE, |area| area.size.width);
        let columns = columns_of(QUOTES, column_count_of(width));
        div()
            .look(Look::new().container())
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .max_w(rems(72.0))
                            .flex_col()
                            .gap_10()
                            .px_4()
                            .py_16()
                            .at_container(px(672.0), |look| look.px_6().py_24())
                            .at_container(px(1024.0), |look| look.px_8()),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().max_w(rems(42.0)).flex_col().gap_3())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().primary_ink)
                                            .flex()
                                            .items_center()
                                            .gap_1p5()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(QuoteIcon::new().look(Look::new().size_4()))
                                    .child(SECTION.label),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_2xl()
                                            .line_height(rems(2.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .balance()
                                            .at_container(px(672.0), |look| {
                                                look.text_3xl().line_height(rems(2.25))
                                            }),
                                    )
                                    .child(SECTION.title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_base()
                                            .line_height(rems(1.5)),
                                    )
                                    .child(SECTION.lead),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_wrap()
                                            .items_center()
                                            .justify_between()
                                            .gap_3(),
                                    )
                                    .child(
                                        ThemePicker::new(chosen)
                                            .when_some(pressed(), |parent, pressed| {
                                                parent.pressed(pressed)
                                            })
                                            .on_value_change(pick),
                                    )
                                    .child(
                                        Badge::new()
                                            .variant(BadgeVariant::Secondary)
                                            .child("Sample quotes"),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().relative().flex().items_start().gap_4())
                                    .children(columns.into_iter().map(|quotes| {
                                        let cards = quotes.iter();
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .flex_1()
                                                    .min_w_0()
                                                    .flex_col()
                                                    .gap_4(),
                                            )
                                            .children(cards.map(|quote| {
                                                QuoteCard::new(quote, chosen).key(quote.id)
                                            }))
                                    }))
                                    .child(area.probe()),
                            ),
                    ),
            )
            .child(LiveRegion::new().message(message()))
            .child(autoplay.probe())
    }
}
