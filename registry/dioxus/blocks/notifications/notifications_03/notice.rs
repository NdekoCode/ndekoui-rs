use dioxus::prelude::*;
use ndekoui_dioxus::icons::{LoaderIcon, XIcon};
use ndekoui_dioxus::motion::{PresenceRow, use_row_presence, use_swap};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::ui::animated_size::{AnimatedSize, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

use super::data::{NoticeData, NoticeText, NoticeTone};
use super::motion_parts::{MorphText, fade_presence, height_presence_of};

/// Where a notice stands: waiting on the reader, working on the fix, or
/// fixed.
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

/// The notice's title and line for one state; the open and the fixed
/// wording fade into each other in place.
#[component]
fn NoticeCopy(notice: NoticeData, is_resolved: bool, presence: PresenceRow) -> Element {
    let presence = use_row_presence(presence, fade_presence());
    let text = text_of(&notice, is_resolved);
    rsx! {
        div {
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            p { class: "text-[13px] font-medium", "{text.title}" }
            p { class: "text-muted-foreground mt-0.5 text-[13px] text-pretty", "{text.line}" }
        }
    }
}

/// One notice: what went wrong and why, the action that fixes it with a
/// link to the source, and a dismiss button. Once fixed, its wording turns
/// to the outcome and its actions fold away. It opens to its height as it
/// arrives and closes as it is dismissed.
#[component]
pub fn Notice(
    notice: NoticeData,
    presence: PresenceRow,
    phase: NoticePhase,
    recovery_href: String,
    on_action: EventHandler<&'static str>,
    on_dismiss: EventHandler<&'static str>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = height_presence_of(should_reduce_motion());
    let presence = use_row_presence(presence, motion);
    let is_resolved = phase == NoticePhase::Resolved;
    let is_working = phase == NoticePhase::Working;
    let tone = orb_tone_of(notice.tone, phase);
    let copy_swap = use_swap(&is_resolved, |resolved: &bool| *resolved);
    let copies = copy_swap.rows();
    let action_label = action_label_of(&notice, is_working);
    let text = text_of(&notice, is_resolved);
    let dismiss_label = format!("Dismiss: {}", text.title);
    let notice_id = notice.id;
    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: "pb-3",
                div { class: "bg-card hairline-ring ring-border flex items-start gap-3 rounded-xl py-3 ps-3.5 pe-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
                    StatusOrb { tone, size: StatusOrbSize::Sm, class: "mt-px" }
                    AnimatedSize { class: "min-w-0 flex-1",
                        div { class: "relative",
                            for copy in copies {
                                NoticeCopy {
                                    key: "{copy.key}",
                                    notice,
                                    is_resolved: copy.item,
                                    presence: copy.presence,
                                }
                            }
                        }
                        if !is_resolved {
                            div { class: "mt-3 flex flex-wrap items-center gap-x-4 gap-y-2",
                                Button {
                                    size: ButtonSize::Sm,
                                    variant: ButtonVariant::Outline,
                                    disabled: is_working,
                                    onclick: move |_| on_action.call(notice_id),
                                    AnimatedSize { axis: SizeAxis::Width,
                                        span { class: "flex items-center gap-1.5",
                                            if is_working {
                                                LoaderIcon { class: "size-3.5 animate-spin" }
                                            }
                                            MorphText { text: action_label }
                                        }
                                    }
                                }
                                a {
                                    href: recovery_href,
                                    class: "text-muted-foreground hover:text-foreground focus-visible:ring-ring/25 rounded-sm text-xs underline-offset-4 outline-none hover:underline focus-visible:ring-[3px]",
                                    "{notice.recovery_link}"
                                }
                            }
                        }
                    }
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::IconSm,
                        aria_label: dismiss_label,
                        onclick: move |_| on_dismiss.call(notice_id),
                        class: "text-muted-foreground -mt-0.5",
                        XIcon {}
                    }
                }
            }
        }
    }
}
