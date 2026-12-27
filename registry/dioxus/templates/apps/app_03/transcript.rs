use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{BookmarkIcon, MicIcon};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::ui::avatar::Avatar;

use super::data::SPEAKERS;
use super::dom::reveal_later;
use super::model::{Phase, Share, Spoken, clock_of};
use super::store::{Store, act};

const CHIP: &str = "inline-flex h-7 max-w-full cursor-pointer items-center gap-1.5 rounded-full ps-1 pe-2.5 text-xs outline-none transition-[background-color,scale] duration-150 active:scale-[0.97] focus-visible:ring-[3px] focus-visible:ring-ring/25";

const LINE: &str = "scroll-my-24 flex gap-3 rounded-lg px-3 py-2 transition-[background-color,opacity] duration-200 starting:opacity-0";

fn chip_tone_of(is_chosen: bool) -> &'static str {
    if is_chosen {
        return "bg-primary/10 text-primary-ink";
    }
    "bg-foreground/[0.05] hover:bg-foreground/[0.08]"
}

fn line_tone_of(is_focused: bool) -> &'static str {
    if is_focused {
        return "bg-primary/10";
    }
    "bg-transparent"
}

fn share_style_of(share: Share) -> String {
    let color = SPEAKERS[share.speaker].color;
    format!("width:{:.1}%;background-color:{color}", share.percent)
}

#[component]
fn Voices(store: Store, shares: Vec<Share>) -> Element {
    let chosen = store.read().speaker;
    rsx! {
        section { aria_label: "Share of the talking", class: "flex flex-col gap-2",
            div { "aria-hidden": "true", class: "flex h-1.5 gap-0.5 overflow-hidden rounded-full",
                for share in shares.iter().copied() {
                    span { key: "{share.speaker}", class: "h-full rounded-full", style: share_style_of(share) }
                }
            }
            div { class: "flex flex-wrap gap-1",
                for share in shares.iter().copied() {
                    button {
                        key: "{share.speaker}",
                        r#type: "button",
                        "aria-pressed": "{chosen == Some(share.speaker)}",
                        class: cn(&[CHIP, chip_tone_of(chosen == Some(share.speaker))]),
                        onclick: move |_| act(store, |recorder| recorder.toggle_speaker(share.speaker)),
                        Avatar { seed: SPEAKERS[share.speaker].name, class: "size-5" }
                        span { class: "truncate", {SPEAKERS[share.speaker].name} }
                        span { class: "text-muted-foreground tabular-nums", "{share.percent:.0}%" }
                    }
                }
            }
        }
    }
}

#[component]
fn SpokenLine(said: Spoken, is_focused: bool) -> Element {
    let speaker = SPEAKERS[said.line.speaker];
    rsx! {
        li {
            "data-line": "{said.line.at}",
            "aria-current": is_focused.then_some("true"),
            class: cn(&[LINE, line_tone_of(is_focused)]),
            Avatar { seed: speaker.name, class: "mt-0.5 size-7 shrink-0" }
            div { class: "min-w-0 flex-1",
                p { class: "flex items-center gap-2 text-xs",
                    span { class: "truncate font-medium", "{speaker.name}" }
                    span { class: "text-muted-foreground tabular-nums", {clock_of(f64::from(said.line.at))} }
                    if said.is_marked {
                        span { class: "text-primary-ink inline-flex items-center gap-1",
                            BookmarkIcon { class: "size-3", fill: "currentColor" }
                            "Marked"
                        }
                    }
                }
                p { class: "pt-0.5 text-[15px] leading-6 text-pretty", "{said.text}" }
            }
        }
    }
}

#[component]
pub fn Transcript(store: Store) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let last_at = use_memo(move || {
        let recorder = store.read();
        let is_followed = recorder.is_live_open() && recorder.phase == Phase::Recording;
        let spoken = recorder
            .meeting()
            .map(|meeting| meeting.spoken(recorder.speaker));
        let last = spoken.and_then(|spoken| spoken.last().map(|said| said.line.at));
        last.filter(|_| is_followed)
    });
    let focused = use_memo(move || store.read().focused);
    use_effect(move || {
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
        return rsx! {};
    };
    let spoken = meeting.spoken(recorder.speaker);
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-col gap-4 px-3 pt-2 pb-36",
            div { class: "px-3", Voices { store, shares: meeting.shares() } }
            if spoken.is_empty() {
                div { class: "text-muted-foreground flex flex-col items-center gap-2 py-16 text-center",
                    MicIcon { class: "size-5" }
                    p { class: "text-[13px]", "Nobody has spoken yet. Words appear here as they are said." }
                }
            }
            ol { class: "flex flex-col gap-0.5",
                for said in spoken {
                    SpokenLine {
                        key: "{meeting.id}-{said.line.at}",
                        is_focused: recorder.focused == Some(said.line.at),
                        said,
                    }
                }
            }
        }
    }
}
