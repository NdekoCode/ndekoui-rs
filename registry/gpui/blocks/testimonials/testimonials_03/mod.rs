pub mod data;
pub mod feature_note;

use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ChevronDownIcon, QuoteIcon};
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::demonstration::{PRESS_LEAD_MS, pressed_quiet_of, use_press};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::wash::Wash;

use self::data::{FEATURE, QUOTE, SECTION};
use self::feature_note::FeatureNote;

#[derive(Clone, Copy, PartialEq, Eq)]
enum NoteState {
    Rest,
    Open,
    Closed,
}

const OPEN_AFTER_MS: i32 = 2400;

const READ_MS: i32 = 4600;

const LOOP_AFTER_MS: i32 = 2800;

fn is_note_open(state: NoteState, should_reduce_motion: bool) -> bool {
    if state == NoteState::Rest {
        return should_reduce_motion;
    }
    state == NoteState::Open
}

fn toggled_of(is_open: bool) -> NoteState {
    if is_open {
        return NoteState::Closed;
    }
    NoteState::Open
}

fn spoken_of(state: NoteState) -> String {
    if state == NoteState::Open {
        return format!("{} opened under the quote", FEATURE.name);
    }
    format!("{} closed", FEATURE.name)
}

fn phrase_tone_of(is_open: bool) -> Look {
    if is_open {
        return Look::new().bg(theme().primary.opacity(0.1));
    }
    Look::new().hover(|look| look.bg(theme().primary.opacity(0.06)))
}

fn chevron_turn_of(is_open: bool) -> Look {
    if is_open {
        return Look::new().rotate(180.0);
    }
    Look::new().rotate(0.0)
}

pub struct Testimonials03 {
    key: Key,
}

component!(Testimonials03);
ndekoui_gpui::default_new!(Testimonials03);

#[allow(dead_code)]
impl Testimonials03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Testimonials03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let note_state: Signal<NoteState> = use_signal(window, cx, || NoteState::Rest);
        let message = use_signal(window, cx, || "".to_string());
        let (pressed, press) = use_press::<String>(window, cx);
        let note_id = use_id(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let is_open = is_note_open(note_state(), should_reduce_motion());
        let autoplay = use_autoplay(
            window,
            cx,
            vec![
                AutoplayStep::new(f64::from(OPEN_AFTER_MS), {
                    let press = press.clone();
                    move || press.call("phrase".to_string())
                }),
                AutoplayStep::new(PRESS_LEAD_MS as f64, {
                    let note_state = note_state.clone();
                    move || note_state.set(NoteState::Open)
                }),
                AutoplayStep::new(f64::from(READ_MS), move || press.call("phrase".to_string())),
                AutoplayStep::new(PRESS_LEAD_MS as f64, {
                    let note_state = note_state.clone();
                    move || note_state.set(NoteState::Closed)
                }),
            ],
            AutoplayOptions::new()
                .loop_after(f64::from(LOOP_AFTER_MS))
                .on_reset({
                    let note_state = note_state.clone();
                    move || note_state.set(NoteState::Rest)
                }),
        );
        let kept = use_kept_height(window, cx);
        let look = cn([
            Look::new()
                .text_color(theme().primary_ink)
                .underline()
                .text_decoration_color(theme().primary.opacity(0.35))
                .mx_neg_1()
                .cursor_pointer()
                .rounded(theme().radius_md)
                .px_1()
                .text_left()
                .text_decoration_2()
                .transition(Moves::COLORS | Moves::MOVE, 150, Curve::OutStrong)
                .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25))),
            phrase_tone_of(is_open),
            pressed_quiet_of(pressed().as_deref() == Some("phrase")),
        ]);
        let icon_look = cn([
            Look::new()
                .ml_1()
                .block()
                .using(|look, vars| look.size(vars.em(0.6)))
                .transition(Moves::MOVE, 200, Curve::OutStrong),
            chevron_turn_of(is_open),
        ]);
        let id = note_id.clone();
        let toggle_note = {
            let is_open = is_open.clone();
            let message = message.clone();
            move |_| {
                let next = toggled_of(is_open);
                note_state.set(next);
                message.set(spoken_of(next));
            }
        };
        div()
            .look(cn([
                Look::new().min_h(kept.min_height()),
                Look::new().container().min_h(rems(42.0)),
            ]))
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .max_w(rems(64.0))
                            .px_4()
                            .py_16()
                            .at_container(px(672.0), |look| look.px_6().py_24())
                            .at_container(px(1024.0), |look| look.px_8()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().card)
                                    .ring(theme().hairline, theme().border)
                                    .relative()
                                    .flex()
                                    .flex_col()
                                    .rounded(theme().radius_2xl)
                                    .p_6()
                                    .shadow_css(&[BoxShadow::new(
                                        px(0.0),
                                        px(1.0),
                                        black().opacity(0.04),
                                    )
                                    .blur_radius(px(2.0))])
                                    .at_container(px(672.0), |look| look.p_10())
                                    .at_container(px(896.0), |look| look.p(rems(3.5)))
                                    .dark(|look| look.bg(theme().foreground.opacity(0.04))),
                            )
                            .child(Wash::new())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .mb_8()
                                            .flex()
                                            .flex_wrap()
                                            .items_center()
                                            .justify_between()
                                            .gap_3(),
                                    )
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
                                        Badge::new()
                                            .variant(BadgeVariant::Secondary)
                                            .child("Sample quote"),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_2xl()
                                            .line_height(relative(1.375))
                                            .font_weight(FontWeight::MEDIUM)
                                            .at_container(px(768.0), |look| {
                                                look.text_size(rems(2.5)).line_height(relative(1.2))
                                            }),
                                    )
                                    .child(
                                        html::inline()
                                            .child(QUOTE.before)
                                            .child(
                                                html::button()
                                                    .look(look)
                                                    .aria_expanded(is_open)
                                                    .on_click(toggle_note)
                                                    .child(
                                                        html::inline()
                                                            .children(html::words(
                                                                QUOTE.phrase,
                                                                Look::new(),
                                                            ))
                                                            .child(
                                                                ChevronDownIcon::new()
                                                                    .look(icon_look),
                                                            ),
                                                    ),
                                            )
                                            .children(html::words(QUOTE.after, Look::new())),
                                    ),
                            )
                            .child(FeatureNote::new().id(id).is_open(is_open))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .mt_10()
                                            .flex()
                                            .flex_wrap()
                                            .items_center()
                                            .gap_x_4()
                                            .gap_y_3(),
                                    )
                                    .child(
                                        Avatar::new()
                                            .look(Look::new().size_12())
                                            .seed(QUOTE.person.name),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().min_w_0().flex_col())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_base()
                                                            .line_height(rems(1.5))
                                                            .font_weight(FontWeight::MEDIUM),
                                                    )
                                                    .child(QUOTE.person.name),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .text_sm()
                                                            .line_height(rems(1.25)),
                                                    )
                                                    .child(QUOTE.person.role),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .flex()
                                                    .items_center()
                                                    .gap_2()
                                                    .text_sm()
                                                    .line_height(rems(1.25))
                                                    .at_container(px(576.0), |look| look.ml_auto()),
                                            )
                                            .child(
                                                CompanyMark::new()
                                                    .seed(QUOTE.person.company)
                                                    .size(CompanyMarkSize::Lg),
                                            )
                                            .child(QUOTE.person.company),
                                    ),
                            ),
                    ),
            )
            .child(LiveRegion::new().message(message()))
            .child(autoplay.probe())
            .child(kept.probe())
    }
}
