pub mod data;
pub mod plan_card;
pub mod volume_model;
pub mod volume_sentence;
pub mod volume_track;

use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_autoplay::{
    AutoplayOptions, AutoplayStep, TypingOptions, typing_steps, use_autoplay,
};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::demonstration::{key_delay_of, spoken_unless};
use crate::components::ui::live_region::LiveRegion;

use self::data::{MAX_VOLUME, PLANS, Plan, SECTION, START_VOLUME};
use self::plan_card::PlanCard;
use self::volume_model::{cheapest_plan_at, clamp_volume, position_of, volume_at, volume_of_text};
use self::volume_sentence::VolumeSentence;
use self::volume_track::VolumeTrack;

const DEMO_SCRUB_TO: f64 = 200_000.0;

const DEMO_TYPED: &str = "4500";

const SCRUB_STEP_MS: u64 = 130;

const LOOP_AFTER_MS: f64 = 3000.0;

fn scrub_steps(
    from: f64,
    to: f64,
    write: impl Fn(f64) + Copy + 'static,
    start_after: u64,
) -> Vec<AutoplayStep> {
    let first = position_of(from);
    let first_position = first.round();
    let last = position_of(to);
    let last_position = last.round();
    let distance = last_position - first_position;
    let direction = distance.signum();
    let span = distance.abs();
    let count = span as usize;
    let mut steps = Vec::new();
    for index in 0..count {
        let walked = index + 1;
        let walked_stops = walked as f64;
        let offset = walked_stops * direction;
        let position = first_position + offset;
        let volume = volume_at(position);
        let delay = key_delay_of(index, start_after, SCRUB_STEP_MS);
        let after = delay as f64;
        let step = AutoplayStep::new(after, {
            let write = write.clone();
            move || write(volume)
        });
        steps.push(step);
    }
    steps
}

fn is_plan_of(cheapest: &Plan, plan: &Plan) -> bool {
    cheapest.id == plan.id
}

fn announcement_of(cheapest: &Plan, is_over_limit: bool) -> String {
    if is_over_limit {
        return SECTION.over.to_string();
    }
    let name = cheapest.name;
    format!("{name} is the cheapest plan at this volume.")
}

pub struct Pricing04 {
    key: Key,
}

component!(Pricing04);
ndekoui_gpui::default_new!(Pricing04);

#[allow(dead_code)]
impl Pricing04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Pricing04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let volume = use_signal(window, cx, || START_VOLUME);
        let draft = use_signal(window, cx, || None::<String>);
        let is_over_limit = use_signal(window, cx, || false);
        let is_demo_scrubbing = use_signal(window, cx, || false);
        let hint_id = use_id(window, cx);
        let current_volume = volume();
        let cheapest = cheapest_plan_at(current_volume);
        let type_text = {
            let draft = draft.clone();
            let is_over_limit = is_over_limit.clone();
            let volume = volume.clone();
            move |text: String| {
                let typed = volume_of_text(&text);
                draft.set(Some(text));
                let Some(typed) = typed else {
                    is_over_limit.set(false);
                    return;
                };
                let is_over = typed > MAX_VOLUME;
                let next = clamp_volume(typed);
                volume.set(next);
                is_over_limit.set(is_over);
            }
        };
        let commit = {
            let draft = draft.clone();
            move || draft.set(None)
        };
        let scrub_to = {
            let draft = draft.clone();
            let is_over_limit = is_over_limit.clone();
            let volume = volume.clone();
            move |next: f64| {
                volume.set(next);
                draft.set(None);
                is_over_limit.set(false);
            }
        };
        let start_over = {
            let draft = draft.clone();
            let is_demo_scrubbing = is_demo_scrubbing.clone();
            let is_over_limit = is_over_limit.clone();
            move || {
                volume.set(START_VOLUME);
                draft.set(None);
                is_over_limit.set(false);
                is_demo_scrubbing.set(false);
            }
        };
        let typing = TypingOptions {
            start_after: 420.0,
            character_ms: 170.0,
        };
        let mut steps = vec![AutoplayStep::new(1300.0, {
            let is_demo_scrubbing = is_demo_scrubbing.clone();
            move || {
                is_demo_scrubbing.set(true);
            }
        })];
        steps.extend(scrub_steps(START_VOLUME, DEMO_SCRUB_TO, scrub_to, 180));
        steps.extend([
            AutoplayStep::new(260.0, {
                let is_demo_scrubbing = is_demo_scrubbing.clone();
                move || is_demo_scrubbing.set(false)
            }),
            AutoplayStep::new(1800.0, {
                let type_text = type_text.clone();
                move || type_text(String::new())
            }),
        ]);
        steps.extend(typing_steps(DEMO_TYPED, type_text, typing));
        steps.push(AutoplayStep::new(600.0, commit));
        let options = AutoplayOptions::new()
            .loop_after(LOOP_AFTER_MS)
            .on_reset(start_over);
        let autoplay = use_autoplay(window, cx, steps, options);
        let kept = use_kept_height(window, cx);
        let is_autoplaying = autoplay.is_autoplaying();
        let shows_demo_scrub = is_demo_scrubbing() && is_autoplaying;
        let shown_draft = draft();
        let shows_over_limit = is_over_limit();
        let announcement = announcement_of(cheapest, shows_over_limit);
        let spoken = spoken_unless(is_autoplaying, &announcement);
        let message = spoken.to_string();
        div()
            .look(Look::new().container())
            .child(
                div()
                    .look(cn([
                        Look::new()
                            .mx_auto()
                            .flex()
                            .min_h(rems(44.0))
                            .max_w(rems(64.0))
                            .flex_col()
                            .gap_10()
                            .px_4()
                            .py_16()
                            .at_container(px(672.0), |look| look.gap_12().px_6().py_24()),
                        Look::new().min_h(kept.min_height()),
                    ]))
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_6())
                            .child(
                                div()
                                    .look(Look::new().flex().max_w(rems(42.0)).flex_col().gap_3())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().primary_ink)
                                                    .text_sm()
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::MEDIUM),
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
                                            .child(SECTION.description),
                                    ),
                            )
                            .child(
                                VolumeSentence::new()
                                    .volume(current_volume)
                                    .when_some(shown_draft, |parent, draft| parent.draft(draft))
                                    .is_over_limit(shows_over_limit)
                                    .is_demo_scrubbing(shows_demo_scrub)
                                    .hint_id(hint_id)
                                    .on_type(move |text: String| type_text(text))
                                    .on_commit(move |()| commit())
                                    .on_scrub({
                                        let scrub_to = scrub_to.clone();
                                        move |next: f64| scrub_to(next)
                                    }),
                            )
                            .child(
                                VolumeTrack::new(cheapest)
                                    .volume(current_volume)
                                    .on_volume_change(move |next: f64| scrub_to(next)),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .grid()
                                    .gap_4()
                                    .at_container(px(768.0), |look| look.grid_cols(3)),
                            )
                            .children(PLANS.iter().map(|plan| {
                                PlanCard::new(plan)
                                    .key(plan.name)
                                    .volume(current_volume)
                                    .is_cheapest(is_plan_of(cheapest, plan))
                            })),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(SECTION.footnote),
                    )
                    .child(autoplay.probe())
                    .child(kept.probe()),
            )
            .child(LiveRegion::new().message(message))
    }
}
