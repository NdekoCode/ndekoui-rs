use leptos::prelude::*;
use ndekoui_leptos::icons::{LoaderIcon, XIcon};
use ndekoui_leptos::motion::{PresenceRow, use_row_presence, use_swap};
use ndekoui_leptos::use_prefers_reduced_motion;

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
fn NoticeCopy(notice: NoticeData, is_resolved: bool, presence: PresenceRow) -> impl IntoView {
    let presence = use_row_presence(presence, fade_presence());
    let text = text_of(&notice, is_resolved);
    view! {
        <div style=move || presence.style() node_ref=presence.node()>
            <p class="text-[13px] font-medium">{text.title}</p>
            <p class="text-muted-foreground mt-0.5 text-[13px] text-pretty">{text.line}</p>
        </div>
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
    #[prop(into)] phase: Signal<NoticePhase>,
    recovery_href: String,
    on_action: Callback<&'static str>,
    on_dismiss: Callback<&'static str>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || height_presence_of(should_reduce_motion.get()));
    let presence = use_row_presence(presence, motion);
    let is_resolved = Signal::derive(move || phase.get() == NoticePhase::Resolved);
    let is_working = Signal::derive(move || phase.get() == NoticePhase::Working);
    let tone = Signal::derive(move || orb_tone_of(notice.tone, phase.get()));
    let copy_swap = use_swap(is_resolved, |resolved: &bool| *resolved);
    let action_label = Signal::derive(move || {
        let current = is_working.get();
        let label = action_label_of(&notice, current);
        label.to_string()
    });
    let dismiss_label = move || {
        let current = is_resolved.get();
        let text = text_of(&notice, current);
        format!("Dismiss: {}", text.title)
    };
    let recovery_href = StoredValue::new(recovery_href);
    let notice_id = notice.id;
    let act = move |_: leptos::ev::MouseEvent| on_action.run(notice_id);
    let dismiss = move |_: leptos::ev::MouseEvent| on_dismiss.run(notice_id);
    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <div class="pb-3">
                <div class="bg-card hairline-ring ring-border flex items-start gap-3 rounded-xl py-3 ps-3.5 pe-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
                    <StatusOrb tone=tone size=StatusOrbSize::Sm class="mt-px" />
                    <AnimatedSize class="min-w-0 flex-1">
                        <div class="relative">
                            <For each=move || copy_swap.rows() key=|row| row.key let:row>
                                <NoticeCopy
                                    notice=notice
                                    is_resolved=row.item
                                    presence=row.presence
                                />
                            </For>
                        </div>
                        <Show when=move || !is_resolved.get()>
                            <div class="mt-3 flex flex-wrap items-center gap-x-4 gap-y-2">
                                <Button
                                    size=ButtonSize::Sm
                                    variant=ButtonVariant::Outline
                                    disabled=is_working
                                    on_click=act
                                >
                                    <AnimatedSize axis=SizeAxis::Width>
                                        <span class="flex items-center gap-1.5">
                                            <Show when=move || is_working.get()>
                                                <LoaderIcon class="size-3.5 animate-spin" />
                                            </Show>
                                            <MorphText text=action_label />
                                        </span>
                                    </AnimatedSize>
                                </Button>
                                <a
                                    href=move || recovery_href.get_value()
                                    class="text-muted-foreground hover:text-foreground focus-visible:ring-ring/25 rounded-sm text-xs underline-offset-4 outline-none hover:underline focus-visible:ring-[3px]"
                                >
                                    {notice.recovery_link}
                                </a>
                            </div>
                        </Show>
                    </AnimatedSize>
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::IconSm
                        attr:aria-label=dismiss_label
                        on_click=dismiss
                        class="text-muted-foreground -mt-0.5"
                    >
                        <XIcon />
                    </Button>
                </div>
            </div>
        </li>
    }
}
