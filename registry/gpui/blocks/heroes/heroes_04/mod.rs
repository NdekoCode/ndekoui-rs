pub mod data;
pub mod fact_picker;

use ndekoui_gpui::html;
use ndekoui_gpui::icons::ArrowRightIcon;
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::lib::demonstration::{PRESS_LEAD_MS, use_press};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::wash::Wash;

use self::data::{FIRST_FACT, FactId, HERO, PHRASES, Phrase};
use self::fact_picker::FactPicker;

fn statement_look() -> Look {
    Look::new()
        .text_size(rems(2.5))
        .line_height(relative(1.05))
        .font_weight(FontWeight::SEMIBOLD)
        .tracking(-0.03)
        .balance()
        .at_container(px(672.0), |look| look.text_size(rems(3.75)))
        .at_container(px(1024.0), |look| {
            look.text_size(rems(4.5)).line_height(relative(1.02))
        })
}

/// More than a phrase has words.
const MOST_WORDS: usize = 100;

/// A box for each word: the lines of the statement break inside a phrase too.
fn phrase_words(index: usize, phrase: &'static Phrase, is_lit: bool) -> Vec<AnyElement> {
    let look = Look::new()
        .transition(Moves::COLORS, 300, Curve::Default)
        .when(is_lit, |look| look.text_color(theme().primary_ink));
    let mut words = vec![text_when(index > 0, " ").into_any_element()];
    for (place, word) in phrase.text.split_inclusive(' ').enumerate() {
        let element = html::tag()
            .key(index * MOST_WORDS + place)
            .look(look.clone())
            .child(word);
        words.push(element.into_any_element());
    }
    words
}

const DEMO_ORDER: [FactId; 3] = [FactId::Hourly, FactId::Restore, FactId::Laptops];

const PICK_EVERY_MS: i32 = 2600;

fn text_when(is_shown: bool, text: &'static str) -> &'static str {
    if is_shown {
        return text;
    }
    ""
}

pub struct Heroes04 {
    key: Key,
}

component!(Heroes04);
ndekoui_gpui::default_new!(Heroes04);

#[allow(dead_code)]
impl Heroes04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Heroes04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let picked: Signal<FactId> = use_signal(window, cx, || FIRST_FACT);
        let (pressed, press) = use_press::<FactId>(window, cx);
        let start_over = {
            let picked = picked.clone();
            move || picked.set(FIRST_FACT)
        };
        let autoplay = use_autoplay(
            window,
            cx,
            DEMO_ORDER
                .iter()
                .flat_map(|&fact| {
                    [
                        AutoplayStep::new(f64::from(PICK_EVERY_MS), {
                            let fact = fact.clone();
                            let press = press.clone();
                            move || press.call(fact)
                        }),
                        AutoplayStep::new(PRESS_LEAD_MS as f64, {
                            let picked = picked.clone();
                            move || picked.set(fact)
                        }),
                    ]
                })
                .collect::<Vec<_>>(),
            AutoplayOptions::new()
                .loop_after(f64::from(0))
                .on_reset(start_over),
        );
        let look = cn([statement_look(), Look::new().max_w(rems(64.0))]);
        let picked_2 = picked();
        let pressed_2 = pressed();
        div().look(Look::new().container()).child(
            div()
                .look(Look::new().relative())
                .child(Wash::new().look(Look::new().h(rems(30.0))))
                .child(
                    div()
                        .look(
                            Look::new()
                                .mx_auto()
                                .flex()
                                .max_w(rems(72.0))
                                .flex_col()
                                .gap_12()
                                .px_4()
                                .py_16()
                                .at_container(px(672.0), |look| look.gap(rems(3.5)).px_6().py_24()),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().flex_col().items_start().gap_6())
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().primary_ink)
                                                .text_sm()
                                                .line_height(rems(1.25))
                                                .font_weight(FontWeight::MEDIUM),
                                        )
                                        .child(HERO.eyebrow),
                                )
                                .child(div().look(look).children(
                                    PHRASES.iter().enumerate().flat_map(|(index, phrase)| {
                                        let is_lit = phrase.fact == picked();
                                        phrase_words(index, phrase, is_lit)
                                    }),
                                ))
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .max_w(rems(42.0))
                                                .text_base()
                                                .line_height(rems(1.5))
                                                .at_container(px(672.0), |look| {
                                                    look.text_lg().line_height(rems(1.75))
                                                }),
                                        )
                                        .child(HERO.lead),
                                )
                                .child(
                                    div()
                                        .look(Look::new().flex().flex_wrap().gap_2().pt_1())
                                        .child(
                                            Button::new()
                                                .size(ButtonSize::Lg)
                                                .href("#")
                                                .child(HERO.primary_action)
                                                .child(ArrowRightIcon::new()),
                                        )
                                        .child(
                                            Button::new()
                                                .size(ButtonSize::Lg)
                                                .variant(ButtonVariant::Outline)
                                                .href("#")
                                                .child(HERO.secondary_action),
                                        ),
                                ),
                        )
                        .child(
                            FactPicker::new(picked_2)
                                .when_some(pressed_2, |parent, pressed| parent.pressed(pressed))
                                .on_pick(move |value: FactId| picked.set(value)),
                        ),
                )
                .child(autoplay.probe()),
        )
    }
}
