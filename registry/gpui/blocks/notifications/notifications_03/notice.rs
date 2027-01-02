use ndekoui_gpui::html;
use ndekoui_gpui::icons::{LoaderIcon, XIcon};
use ndekoui_gpui::motion::{PresenceRow, use_row_presence, use_swap};
use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::{AnimatedSize, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

use super::data::{NoticeData, NoticeText, NoticeTone};
use super::motion_parts::{MorphText, fade_presence, height_presence_of};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NoticePhase {
    Open,
    Working,
    Resolved,
}

fn tone_orb_of(tone: NoticeTone) -> StatusOrbTone {
    match tone {
        NoticeTone::Warning => StatusOrbTone::Warning,
        NoticeTone::Error => StatusOrbTone::Error,
        NoticeTone::Info => StatusOrbTone::Info,
    }
}

fn orb_tone_of(tone: NoticeTone, phase: NoticePhase) -> StatusOrbTone {
    if phase == NoticePhase::Resolved {
        return StatusOrbTone::Success;
    }
    tone_orb_of(tone)
}

fn text_of(notice: &NoticeData, is_resolved: bool) -> NoticeText {
    if is_resolved {
        return notice.resolved;
    }
    notice.open
}

fn action_label_of(notice: &NoticeData, is_working: bool) -> &'static str {
    if is_working {
        return notice.working_action;
    }
    notice.action
}

struct NoticeCopy {
    key: Key,
    notice: NoticeData,
    is_resolved: bool,
    presence: PresenceRow,
}

component!(NoticeCopy);

impl NoticeCopy {
    #[track_caller]
    pub fn new(notice: NoticeData, presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            notice,
            is_resolved: false,
            presence,
        }
    }

    pub fn is_resolved(mut self, is_resolved: bool) -> Self {
        self.is_resolved = is_resolved;
        self
    }
}

impl RenderOnce for NoticeCopy {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            notice,
            is_resolved,
            presence,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, fade_presence());
        let text = text_of(&notice, is_resolved);
        div()
            .look(presence.look())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(text.title),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .mt_0p5()
                            .text_size(px(13.0)),
                    )
                    .child(text.line),
            )
            .carried(presence)
    }
}

pub struct Notice {
    key: Key,
    notice: NoticeData,
    presence: PresenceRow,
    phase: NoticePhase,
    recovery_href: String,
    on_action: EventHandler<&'static str>,
    on_dismiss: EventHandler<&'static str>,
}

component!(Notice);

#[allow(dead_code)]
impl Notice {
    #[track_caller]
    pub fn new(notice: NoticeData, presence: PresenceRow, phase: NoticePhase) -> Self {
        Self {
            key: Key::here(),
            notice,
            presence,
            phase,
            recovery_href: String::new(),
            on_action: Callback::new(|_| {}),
            on_dismiss: Callback::new(|_| {}),
        }
    }

    pub fn recovery_href(mut self, recovery_href: impl Into<String>) -> Self {
        self.recovery_href = recovery_href.into();
        self
    }

    pub fn on_action(mut self, on_action: impl Fn(&'static str) + 'static) -> Self {
        self.on_action = Callback::new(on_action);
        self
    }

    pub fn on_dismiss(mut self, on_dismiss: impl Fn(&'static str) + 'static) -> Self {
        self.on_dismiss = Callback::new(on_dismiss);
        self
    }
}

impl RenderOnce for Notice {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            notice,
            presence,
            phase,
            recovery_href,
            on_action,
            on_dismiss,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = height_presence_of(should_reduce_motion());
        let presence = use_row_presence(window, cx, presence, motion);
        let is_resolved = phase == NoticePhase::Resolved;
        let is_working = phase == NoticePhase::Working;
        let tone = orb_tone_of(notice.tone, phase);
        let copy_swap = use_swap(window, cx, &is_resolved, |resolved: &bool| *resolved);
        let copies = copy_swap.rows();
        let action_label = action_label_of(&notice, is_working);
        let text = text_of(&notice, is_resolved);
        let dismiss_label = format!("Dismiss: {}", text.title);
        let notice_id = notice.id;
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                div().look(Look::new().pb_3()).child(
                    div()
                        .look(
                            Look::new()
                                .bg(theme().card)
                                .ring(theme().hairline, theme().border)
                                .flex()
                                .items_start()
                                .gap_3()
                                .rounded(theme().radius_xl)
                                .py_3()
                                .pl_3p5()
                                .pr_2()
                                .shadow_css(&[BoxShadow::new(
                                    px(0.0),
                                    px(1.0),
                                    black().opacity(0.04),
                                )
                                .blur_radius(px(2.0))]),
                        )
                        .child(
                            StatusOrb::new()
                                .look(Look::new().mt_px())
                                .tone(tone)
                                .size(StatusOrbSize::Sm),
                        )
                        .child(
                            AnimatedSize::new()
                                .look(Look::new().min_w_0().flex_1())
                                .child(div().look(Look::new().relative()).children(
                                    copies.into_iter().map(|copy| {
                                        NoticeCopy::new(notice, copy.presence)
                                            .key(copy.key.to_string())
                                            .is_resolved(copy.item)
                                    }),
                                ))
                                .when(!is_resolved, |parent| {
                                    parent.child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .mt_3()
                                                    .flex()
                                                    .flex_wrap()
                                                    .items_center()
                                                    .gap_x_4()
                                                    .gap_y_2(),
                                            )
                                            .child(
                                                Button::new()
                                                    .size(ButtonSize::Sm)
                                                    .variant(ButtonVariant::Outline)
                                                    .disabled(is_working)
                                                    .on_click({
                                                        let notice_id = notice_id;
                                                        move |_| on_action.call(notice_id)
                                                    })
                                                    .child(
                                                        AnimatedSize::new()
                                                            .axis(SizeAxis::Width)
                                                            .child(
                                                                div()
                                                                    .look(
                                                                        Look::new()
                                                                            .flex()
                                                                            .items_center()
                                                                            .gap_1p5(),
                                                                    )
                                                                    .when(is_working, |parent| {
                                                                        parent.child(
                                                                        LoaderIcon::new().look(
                                                                            Look::new()
                                                                                .size_3p5()
                                                                                .animate(
                                                                                    Animation::Spin,
                                                                                ),
                                                                        ),
                                                                    )
                                                                    })
                                                                    .child(
                                                                        MorphText::new()
                                                                            .text(action_label),
                                                                    ),
                                                            ),
                                                    ),
                                            )
                                            .child(
                                                html::anchor()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .rounded(theme().radius_sm)
                                                            .text_xs()
                                                            .line_height(rems(1.0))
                                                            .hover(|look| {
                                                                look.text_color(theme().foreground)
                                                                    .underline()
                                                            })
                                                            .focus_visible(|look| {
                                                                look.ring(
                                                                    px(3.0),
                                                                    theme().ring.opacity(0.25),
                                                                )
                                                            }),
                                                    )
                                                    .href(recovery_href)
                                                    .child(notice.recovery_link),
                                            ),
                                    )
                                }),
                        )
                        .child(
                            Button::new()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .mt_neg_0p5(),
                                )
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::IconSm)
                                .aria_label(dismiss_label)
                                .on_click(move |_| on_dismiss.call(notice_id))
                                .child(XIcon::new()),
                        ),
                ),
            )
            .carried(presence)
    }
}
