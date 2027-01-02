pub mod agent_face;
pub mod data;
pub mod typed_phrase;
pub mod use_gaze;

use gpui::Role;
use ndekoui_gpui::icons::ArrowRightIcon;
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_autoplay::{
    AutoplayOptions, AutoplayStep, TypingOptions, typing_steps, use_autoplay,
};
use crate::components::lib::demonstration::{key_delay_of, prefixes_of};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::wash::Wash;

use self::agent_face::AgentFace;
use self::data::{HERO, PHRASES, PhraseView, initial_view};
use self::typed_phrase::TypedPhrase;

const HOLD_MS: u64 = 1800;

const ERASE_MS: u64 = 22;

const BEFORE_TYPING_MS: f64 = 350.0;

const TYPE_MS: f64 = 55.0;

fn erasing_steps(index: usize, view: Signal<PhraseView>) -> Vec<AutoplayStep> {
    let mut remaining = prefixes_of(PHRASES[index]);
    remaining.pop();
    remaining.reverse();
    remaining.push(String::new());
    let mut steps = Vec::new();
    for (position, typed) in remaining.into_iter().enumerate() {
        let after = key_delay_of(position, HOLD_MS, ERASE_MS);
        let shown_view = view;
        let step = AutoplayStep::new(after as f64, move || {
            let shown = PhraseView {
                index,
                typed: typed.clone(),
            };
            shown_view.set(shown);
        });
        steps.push(step);
    }
    steps
}

fn writing_steps(index: usize, view: Signal<PhraseView>) -> Vec<AutoplayStep> {
    let options = TypingOptions {
        start_after: BEFORE_TYPING_MS,
        character_ms: TYPE_MS,
    };
    let shown_view = view;
    let write = move |typed: String| {
        let shown = PhraseView { index, typed };
        shown_view.set(shown);
    };
    typing_steps(PHRASES[index], write, options)
}

fn phrase_steps(view: Signal<PhraseView>) -> Vec<AutoplayStep> {
    let mut steps = Vec::new();
    for index in 0..PHRASES.len() {
        let following = index + 1;
        let next = following % PHRASES.len();
        steps.extend(erasing_steps(index, view));
        steps.extend(writing_steps(next, view));
    }
    steps
}

fn shown_text_of(is_autoplaying: bool, typed: String, phrase: &'static str) -> String {
    if is_autoplaying {
        return typed;
    }
    phrase.to_string()
}

fn title_look() -> Look {
    Look::new()
        .text_size(rems(2.25))
        .line_height(rems(2.5))
        .font_weight(FontWeight::SEMIBOLD)
        .at_container(px(672.0), |look| {
            look.text_size(rems(3.0)).line_height(relative(1.0))
        })
        .at_container(px(896.0), |look| look.text_size(rems(3.75)))
}

fn actions() -> impl IntoElement {
    div()
        .look(Look::new().flex().flex_wrap().gap_2())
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
        )
}

pub struct Heroes12 {
    key: Key,
}

component!(Heroes12);
ndekoui_gpui::default_new!(Heroes12);

impl Heroes12 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Heroes12 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let view = use_signal(window, cx, initial_view);
        let autoplay = use_autoplay(
            window,
            cx,
            phrase_steps(view),
            AutoplayOptions::new()
                .loop_after(f64::from(0))
                .on_reset(move || view.set(initial_view())),
        );
        let is_autoplaying = autoplay.is_autoplaying();
        let shown = view.get();
        let phrase = PHRASES[shown.index];
        let typed = shown_text_of(is_autoplaying, shown.typed, phrase);
        let spoken_title = format!("{} {}", HERO.title_start, PHRASES.join(", "));
        let columns = Look::new()
            .mx_auto()
            .flex()
            .max_w(rems(64.0))
            .flex_col()
            .gap_8()
            .px_4()
            .py_16()
            .at_container(px(672.0), |look| look.px_6().py_24())
            .at_container(px(768.0), |look| {
                look.flex_row().items_center().gap(rems(3.5))
            });
        let title = div()
            .look(title_look())
            .role(Role::Heading)
            .aria_label(spoken_title)
            .child(HERO.title_start)
            .child(
                TypedPhrase::new(phrase, typed)
                    .has_caret(is_autoplaying)
                    .is_live(autoplay.is_in_view()),
            );
        let description = div()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .max_w(rems(36.0))
                    .text_base()
                    .line_height(rems(1.5)),
            )
            .child(HERO.description);
        let words = Look::new()
            .flex()
            .min_w_0()
            .flex_col()
            .items_start()
            .gap_6()
            .at_container(px(768.0), |look| look.flex_1());
        div().look(Look::new().container()).child(
            div()
                .look(Look::new().relative())
                .child(Wash::new().look(Look::new().h(rems(26.0))))
                .child(
                    div().look(columns).child(AgentFace::new()).child(
                        div()
                            .look(words)
                            .child(title)
                            .child(description)
                            .child(actions()),
                    ),
                )
                .child(autoplay.probe()),
        )
    }
}
