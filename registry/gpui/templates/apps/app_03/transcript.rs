use gpui::{Empty, Role};
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{BookmarkIcon, MicIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;

use super::data::SPEAKERS;
use super::dom::reveal_later;
use super::model::{Phase, Share, Spoken, clock_of};
use super::store::{Store, act};

fn chip_look() -> Look {
    Look::new()
        .flex()
        .h_7()
        .max_w_full()
        .cursor_pointer()
        .items_center()
        .gap_1p5()
        .rounded_full()
        .pl_1()
        .pr_2p5()
        .text_xs()
        .line_height(rems(1.0))
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .active(|look| look.scale(0.97))
}

fn line_look() -> Look {
    Look::new()
        .flex()
        .gap_3()
        .rounded(theme().radius_lg)
        .px_3()
        .py_2()
        .transition(Moves::COLORS | Moves::OPACITY, 200, Curve::Default)
        .starting(|look| look.opacity(0.0))
}

fn chip_tone_of(is_chosen: bool) -> Look {
    if is_chosen {
        return Look::new()
            .bg(theme().primary.opacity(0.1))
            .text_color(theme().primary_ink);
    }
    Look::new()
        .bg(theme().foreground.opacity(0.05))
        .hover(|look| look.bg(theme().foreground.opacity(0.08)))
}

fn line_tone_of(is_focused: bool) -> Look {
    if is_focused {
        return Look::new().bg(theme().primary.opacity(0.1));
    }
    Look::new().bg(transparent_black())
}

fn share_style_of(share: Share) -> Look {
    let color = SPEAKERS[share.speaker].color;
    Look::new()
        .w(relative(share.percent as f32 / 100.0))
        .bg(css_color(color))
}

struct Voices {
    key: Key,
    store: Store,
    shares: Vec<Share>,
}

component!(Voices);

impl Voices {
    #[track_caller]
    pub fn new(store: Store, shares: Vec<Share>) -> Self {
        Self {
            key: Key::here(),
            store,
            shares,
        }
    }
}

impl RenderOnce for Voices {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, shares, .. } = self;

        let chosen = store.read().speaker;
        div()
            .look(Look::new().flex().flex_col().gap_2())
            .role(Role::Region)
            .aria_label("Share of the talking")
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_1p5()
                            .gap_0p5()
                            .overflow_hidden()
                            .rounded_full(),
                    )
                    .data("aria-hidden", true)
                    .children(shares.iter().copied().map(|share| {
                        div().id(share.speaker).look(cn([
                            Look::new().h_full().rounded_full(),
                            share_style_of(share),
                        ]))
                    })),
            )
            .child(div().look(Look::new().flex().flex_wrap().gap_1()).children(
                shares.iter().copied().map(|share| {
                    html::button()
                        .key(share.speaker)
                        .look(cn([
                            chip_look(),
                            chip_tone_of(chosen == Some(share.speaker)),
                        ]))
                        .aria_pressed(chosen == Some(share.speaker))
                        .on_click({
                            let share = share.clone();
                            let store = store.clone();
                            move |_| act(store, |recorder| recorder.toggle_speaker(share.speaker))
                        })
                        .child(
                            Avatar::new()
                                .look(Look::new().size_5())
                                .seed(SPEAKERS[share.speaker].name),
                        )
                        .child(
                            div()
                                .look(Look::new().truncate())
                                .child(SPEAKERS[share.speaker].name),
                        )
                        .child(
                            div()
                                .look(Look::new().text_color(theme().muted_foreground).tabular())
                                .child(format!("{:.0}%", share.percent)),
                        )
                }),
            ))
    }
}

struct SpokenLine {
    key: Key,
    said: Spoken,
    is_focused: bool,
}

component!(SpokenLine);

impl SpokenLine {
    #[track_caller]
    pub fn new(said: Spoken) -> Self {
        Self {
            key: Key::here(),
            said,
            is_focused: false,
        }
    }

    pub fn is_focused(mut self, is_focused: bool) -> Self {
        self.is_focused = is_focused;
        self
    }
}

impl RenderOnce for SpokenLine {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            said, is_focused, ..
        } = self;

        let speaker = SPEAKERS[said.line.speaker];
        html::tag()
            .look(cn([line_look(), line_tone_of(is_focused)]))
            .data(format!("line={}", said.line.at), true)
            .when(is_focused, |parent| parent.aria_current("true"))
            .child(
                Avatar::new()
                    .look(Look::new().mt_0p5().size_7().flex_shrink_0())
                    .seed(speaker.name),
            )
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(
                                div()
                                    .look(Look::new().truncate().font_weight(FontWeight::MEDIUM))
                                    .child(speaker.name),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new().text_color(theme().muted_foreground).tabular(),
                                    )
                                    .child(clock_of(f64::from(said.line.at))),
                            )
                            .when(said.is_marked, |parent| {
                                parent.child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().primary_ink)
                                                .flex()
                                                .items_center()
                                                .gap_1(),
                                        )
                                        .child(
                                            BookmarkIcon::new().look(Look::new().size_3()).filled(),
                                        )
                                        .child("Marked"),
                                )
                            }),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .pt_0p5()
                                    .text_size(px(15.0))
                                    .line_height(rems(1.5)),
                            )
                            .child(said.text.clone()),
                    ),
            )
    }
}

pub struct Transcript {
    key: Key,
    store: Store,
}

component!(Transcript);

#[allow(dead_code)]
impl Transcript {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
        }
    }
}

impl RenderOnce for Transcript {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { store, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let last_at = use_memo(window, cx, {
            let store = store.clone();
            move || {
                let recorder = store.read();
                let is_followed = recorder.is_live_open() && recorder.phase == Phase::Recording;
                let spoken = recorder
                    .meeting()
                    .map(|meeting| meeting.spoken(recorder.speaker));
                let last = spoken.and_then(|spoken| spoken.last().map(|said| said.line.at));
                last.filter(|_| is_followed)
            }
        });
        let focused = use_memo(window, cx, {
            let store = store.clone();
            move || store.read().focused
        });
        use_effect(window, cx, move || {
            let target = focused().or(last_at());
            if let Some(at) = target {
                reveal_later(
                    format!("[data-line=\"{at}\"]"),
                    *should_reduce_motion.peek(),
                );
            }
        });

        let recorder = store.read();
        let Some(meeting) = recorder.meeting() else {
            return Empty.into_any_element();
        };
        let spoken = meeting.spoken(recorder.speaker);
        div()
            .look(
                Look::new()
                    .mx_auto()
                    .flex()
                    .w_full()
                    .max_w(rems(42.0))
                    .flex_col()
                    .gap_4()
                    .px_3()
                    .pt_2()
                    .pb(rems(9.0)),
            )
            .child(
                div()
                    .look(Look::new().px_3())
                    .child(Voices::new(store, meeting.shares())),
            )
            .when(spoken.is_empty(), |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .flex()
                                .flex_col()
                                .items_center()
                                .gap_2()
                                .py_16()
                                .text_center(),
                        )
                        .child(MicIcon::new().look(Look::new().size_5()))
                        .child(
                            div().look(Look::new().text_size(px(13.0))).child(
                                "Nobody has spoken yet. Words appear here as they are said.",
                            ),
                        ),
                )
            })
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_0p5())
                    .role(Role::List)
                    .children(spoken.into_iter().map(|said| {
                        SpokenLine::new(said.clone())
                            .key(format!("{}-{}", meeting.id, said.line.at))
                            .is_focused(recorder.focused == Some(said.line.at))
                    })),
            )
            .into_any_element()
    }
}
