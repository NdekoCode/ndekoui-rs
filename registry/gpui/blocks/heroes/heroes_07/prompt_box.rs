use ndekoui_gpui::html;
use ndekoui_gpui::icons::PlugIcon;
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_autoplay::{
    AutoplayOptions, AutoplayStep, TypingOptions, typing_steps, use_autoplay,
};
use crate::components::lib::demonstration::{key_delay_of, prefixes_of};
use crate::components::lib::recipes::focus_ring;
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::chat_prompt_input::{
    PromptInput, PromptInputSubmit, PromptInputTextarea,
};
use crate::components::ui::live_region::LiveRegion;

use super::data::{HERO, QUESTIONS, apps};

const BEFORE_TYPING_MS: f64 = 350.0;

const TYPE_MS: f64 = 38.0;

const HOLD_MS: u64 = 1600;

const ERASE_MS: u64 = 14;

const LOOP_AFTER_MS: f64 = 500.0;

const TYPING: TypingOptions = TypingOptions {
    start_after: BEFORE_TYPING_MS,
    character_ms: TYPE_MS,
};

fn erasing_steps(text: &str, typed: Signal<String>) -> Vec<AutoplayStep> {
    let mut remaining = prefixes_of(text);
    remaining.pop();
    remaining.reverse();
    remaining.push(String::new());
    let mut steps = Vec::new();
    for (index, shown) in remaining.into_iter().enumerate() {
        let after = key_delay_of(index, HOLD_MS, ERASE_MS) as f64;
        let step = AutoplayStep::new(after, move || typed.set(shown.clone()));
        steps.push(step);
    }
    steps
}

fn question_steps(typed: Signal<String>) -> Vec<AutoplayStep> {
    let mut steps = Vec::new();
    for question in QUESTIONS {
        let typing = typing_steps(question, move |text: String| typed.set(text), TYPING);
        steps.extend(typing);
        let erasing = erasing_steps(question, typed);
        steps.extend(erasing);
    }
    steps
}

fn placeholder_of(is_autoplaying: bool) -> &'static str {
    if is_autoplaying {
        return "";
    }
    QUESTIONS[0]
}

fn hint_key_of(is_sent: bool) -> &'static str {
    if is_sent {
        return "sent";
    }
    "idle"
}

fn announcement_of(is_sent: bool) -> &'static str {
    if is_sent {
        return HERO.sent_announcement;
    }
    ""
}

fn box_look() -> Look {
    let contact = BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04));
    let ground = BoxShadow::new(px(0.0), px(16.0), black().opacity(0.16));
    Look::new()
        .cursor_text()
        .rounded(theme().radius_2xl)
        .p_2p5()
        .shadow_css(&[
            contact.blur_radius(px(2.0)),
            ground.blur_radius(px(40.0)).spread_radius(px(-20.0)),
        ])
        .dark(|look| look.bg(theme().card))
}

fn caret_look(is_live: bool) -> Look {
    let caret = Look::new()
        .bg(theme().foreground.opacity(0.6))
        .ml(px(1.0))
        .w_0p5()
        .rounded_full()
        // It stands on the foot of the line, and the web sets it on the foot of the letters.
        .using(|look, vars| look.h(vars.em(1.15)).translate_y(vars.em(-0.2)));
    if is_live {
        return caret.animate(Animation::Pulse);
    }
    caret
}

/// The question as if a hand wrote it. The caret follows the last word on its line.
fn typed_question(text: &str, is_live: bool) -> impl IntoElement {
    let words = text.split_inclusive(' ').map(str::to_string);
    let words: Vec<String> = words.collect();
    let look = Look::new()
        .text_color(theme().muted_foreground.opacity(0.75))
        .pointer_events_none()
        .absolute()
        .inset_0()
        .px_2()
        .py_1p5()
        .text_base()
        .line_height(relative(1.5))
        .select_none();
    div().look(look).data("aria-hidden", true).child(
        html::inline()
            .children(words.into_iter().map(|word| div().child(word)))
            .child(div().look(caret_look(is_live))),
    )
}

fn hint_content_of(is_sent: bool) -> AnyElement {
    if is_sent {
        let link = Look::new()
            .text_color(theme().primary_ink)
            .rounded(theme().radius_sm)
            .hover(|look| look.underline());
        return html::anchor()
            .href("#")
            .look(cn([link, focus_ring()]))
            .child(HERO.sent_hint)
            .into_any_element();
    }
    let app_count = apps().len();
    let icon_look = Look::new().size_3p5().flex_shrink_0();
    div()
        .look(Look::new().flex().items_center().gap_1p5())
        .child(PlugIcon::new().look(icon_look))
        .child(format!("Reads from {app_count} connected apps"))
        .into_any_element()
}

fn hint(is_sent: bool) -> impl IntoElement {
    let look = Look::new()
        .text_color(theme().muted_foreground)
        .min_w_0()
        .text_xs()
        .line_height(rems(1.0));
    Swap::new()
        .swap_key(hint_key_of(is_sent))
        .look(look)
        .content(move || hint_content_of(is_sent))
}

pub struct PromptBox {
    key: Key,
}

component!(PromptBox);
ndekoui_gpui::default_new!(PromptBox);

impl PromptBox {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for PromptBox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let question = use_signal(window, cx, String::new);
        let typed = use_signal(window, cx, String::new);
        let is_sent = use_signal(window, cx, || false);
        let steps = question_steps(typed);
        let options = AutoplayOptions::new()
            .loop_after(LOOP_AFTER_MS)
            .on_reset(move || typed.set(String::new()));
        let autoplay = use_autoplay(window, cx, steps, options);
        let is_autoplaying = autoplay.is_autoplaying();
        let is_in_view = autoplay.is_in_view();
        let change_question = move |value: String| {
            question.set(value);
            is_sent.set(false);
        };
        let send = move |()| {
            let is_blank = question.peek().trim().is_empty();
            if !is_blank {
                is_sent.set(true);
            }
        };
        let field = PromptInputTextarea::new()
            .look(Look::new().min_h(rems(4.5)).text_base())
            .aria_label(HERO.box_label)
            .placeholder(placeholder_of(is_autoplaying));
        let foot = Look::new()
            .flex()
            .min_h_8()
            .items_center()
            .justify_between()
            .gap_3()
            .pl_2();
        div()
            .look(Look::new().relative().w_full().max_w(rems(30.0)))
            .child(
                PromptInput::new()
                    .value(question.get())
                    .on_value_change(change_question)
                    .on_submit(send)
                    .look(box_look())
                    .child(
                        div()
                            .look(Look::new().relative())
                            .child(field)
                            .when(is_autoplaying, |parent| {
                                parent.child(typed_question(&typed.get(), is_in_view))
                            }),
                    )
                    .child(
                        div()
                            .look(foot)
                            .child(hint(is_sent.get()))
                            .child(PromptInputSubmit::new().send_label(HERO.send_label)),
                    ),
            )
            .child(LiveRegion::new().message(announcement_of(is_sent.get())))
            .child(autoplay.probe())
    }
}
