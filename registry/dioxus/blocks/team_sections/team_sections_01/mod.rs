pub mod data;
pub mod member_bio;
pub mod member_card;
pub mod opening_card;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::UsersIcon;
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::demonstration::{PRESS_LEAD_MS, use_press};

use self::data::{MEMBERS, SECTION};
use self::member_card::MemberCard;
use self::opening_card::OpeningCard;

/// From two columns on, this card sits in the last row, so opening its bio
/// moves no other card.
const SHOWN_ID: &str = "mei";

/// The open bios: `None` until someone opens one, so closed while the
/// demonstration plays and one open under reduced motion.
type OpenIds = Option<Vec<&'static str>>;

fn open_ids_of(state: &OpenIds, should_reduce_motion: bool) -> Vec<&'static str> {
    if let Some(ids) = state {
        return ids.clone();
    }
    if should_reduce_motion {
        return vec![SHOWN_ID];
    }
    Vec::new()
}

fn with_toggled(ids: &[&'static str], id: &'static str, is_open: bool) -> Vec<&'static str> {
    let others = ids.iter().filter(|candidate| **candidate != id);
    let mut others: Vec<&'static str> = others.copied().collect();
    if is_open {
        others.push(id);
    }
    others
}

/// A grid of the team, each card with a bio that opens in place, and one
/// dashed seat for the role still open. A demonstration opens one bio and
/// closes it again until the first press.
#[component]
pub fn TeamSections01() -> Element {
    let mut state = use_signal(|| None::<Vec<&'static str>>);
    let (pressed, press) = use_press::<&'static str>();
    let should_reduce_motion = use_prefers_reduced_motion();
    let open_ids = use_memo(move || {
        let is_still = should_reduce_motion();
        state.with(|state| open_ids_of(state, is_still))
    });
    let mut set_open = move |id: &'static str, is_open: bool| {
        let next = open_ids.with_peek(|ids| with_toggled(ids, id, is_open));
        state.set(Some(next));
    };
    let mut toggle = move |id: &'static str| {
        let is_open = open_ids.with_peek(|ids| ids.contains(&id));
        set_open(id, !is_open);
    };
    let press_lead = PRESS_LEAD_MS as f64;
    let steps = vec![
        AutoplayStep::new(2600.0, move || press.call(SHOWN_ID)),
        AutoplayStep::new(press_lead, move || set_open(SHOWN_ID, true)),
        AutoplayStep::new(4200.0, move || press.call(SHOWN_ID)),
        AutoplayStep::new(press_lead, move || set_open(SHOWN_ID, false)),
    ];
    let options = AutoplayOptions::new()
        .loop_after(2400.0)
        .on_reset(move || state.set(None));
    let autoplay = use_autoplay(steps, options);
    let kept = use_kept_height();
    let shown_ids = open_ids();
    let pressed_id = pressed();
    rsx! {
        section {
            "data-ndekoui-autoplay": autoplay.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                autoplay.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            class: "@container min-h-[61rem]",
            div { class: "mx-auto flex max-w-6xl flex-col gap-10 px-4 py-16 @2xl:px-6 @2xl:py-24 @5xl:px-8",
                header { class: "flex max-w-2xl flex-col gap-3",
                    p { class: "text-primary-ink flex items-center gap-1.5 text-[13px] font-medium",
                        UsersIcon { class: "size-4" }
                        "{SECTION.label}"
                    }
                    h2 { class: "text-2xl font-semibold text-balance @2xl:text-3xl",
                        "{SECTION.title}"
                    }
                    p { class: "text-muted-foreground text-base text-pretty", "{SECTION.lead}" }
                }
                ul { class: "grid items-start gap-3 @xl:grid-cols-2 @4xl:grid-cols-3 @6xl:grid-cols-4",
                    for member in MEMBERS.iter() {
                        li { key: "{member.id}",
                            MemberCard {
                                member,
                                is_open: shown_ids.contains(&member.id),
                                is_pressed: pressed_id == Some(member.id),
                                on_toggle: move |id: &'static str| toggle(id),
                            }
                        }
                    }
                    li { OpeningCard {} }
                }
            }
        }
    }
}
