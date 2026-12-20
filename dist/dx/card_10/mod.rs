use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{FileTextIcon, PinIcon};

use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::demonstration::{PRESS_LEAD_MS, use_press};
use crate::components::avatar::Avatar;
use crate::components::chat_motion::Swap;
use crate::components::live_region::LiveRegion;

use self::parts::people::{AMARA, JONAS, Person};
use self::parts::pressed_shape::pressed_shape_of;
use self::parts::use_card_demo::use_card_demo;
use self::parts::use_peek::{use_hover, use_peek};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaperFile {
    pub name: &'static str,
    /// The kind and the size as they read: "PDF", "2.4 MB".
    pub kind: &'static str,
    pub size: &'static str,
    /// When it last changed, as the card shows it: "Edited 2h ago".
    pub edited: &'static str,
}

const FILE_GEM: &str = "--gem:var(--primary)";

const STACK: &str = "group/stack @container relative block h-60 w-full cursor-pointer rounded-xl text-start outline-none transition-[scale] duration-150 ease-(--ease-out-strong) active:scale-[0.98] focus-visible:ring-ring focus-visible:ring-offset-background focus-visible:ring-2 focus-visible:ring-offset-4";

/// A piece rises first and turns a moment later: the second delay is the
/// one of its rotation.
const MOVING: &str = "origin-bottom transition-[translate,rotate] duration-300 ease-(--ease-out-strong) [transition-delay:0ms,70ms]";

const SHEET: &str = "bg-card hairline-ring ring-border absolute inset-x-14 bottom-4 flex h-32 flex-col gap-2 rounded-lg p-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// Two profile cards fan out side by side, so they narrow under 20rem to
/// keep the names in the clear.
const PROFILE: &str = "bg-card hairline-ring ring-border absolute bottom-24 flex h-14 w-36 items-center gap-2 rounded-lg p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)] @max-xs:w-32";

/// Each sheet rests behind the card with its top showing, and has its own
/// place in the fan.
const SHEETS: [(&str, &str); 3] = [
    (
        "left",
        "-translate-y-3 -rotate-2 group-data-[fanned=true]/stack:-translate-x-6 group-data-[fanned=true]/stack:-translate-y-16 group-data-[fanned=true]/stack:rotate-[-8deg]",
    ),
    (
        "right",
        "-translate-y-3 rotate-2 group-data-[fanned=true]/stack:translate-x-6 group-data-[fanned=true]/stack:-translate-y-16 group-data-[fanned=true]/stack:rotate-[8deg]",
    ),
    (
        "middle",
        "-translate-y-5 group-data-[fanned=true]/stack:-translate-y-20",
    ),
];

const PROFILE_POSES: [&str; 2] = [
    "start-7 -rotate-6 group-data-[fanned=true]/stack:-translate-x-5 group-data-[fanned=true]/stack:-translate-y-12 group-data-[fanned=true]/stack:rotate-[-10deg] @max-3xs:start-5",
    "end-7 rotate-6 group-data-[fanned=true]/stack:translate-x-5 group-data-[fanned=true]/stack:-translate-y-12 group-data-[fanned=true]/stack:rotate-[10deg] @max-3xs:end-5",
];

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

#[component]
fn Sheet(pose: &'static str) -> Element {
    let sheet = cn(&[SHEET, MOVING]);
    let classes = cn(&[&sheet, pose]);
    rsx! {
        span { "aria-hidden": "true", class: classes,
            span { class: "bg-foreground/10 h-1 w-2/3 rounded-full" }
            span { class: "bg-foreground/10 h-1 rounded-full" }
            span { class: "bg-foreground/10 h-1 w-5/6 rounded-full" }
        }
    }
}

#[component]
fn ProfileCard(person: Person, pose: &'static str) -> Element {
    let profile = cn(&[PROFILE, MOVING]);
    let classes = cn(&[&profile, pose]);
    rsx! {
        span { "aria-hidden": "true", class: classes,
            Avatar { seed: person.name, class: "size-7 @max-xs:size-6" }
            span { class: "min-w-0",
                span { class: "block truncate text-xs font-medium", "{person.name}" }
                span { class: "text-muted-foreground block truncate text-xs", "{person.role}" }
            }
        }
    }
}

fn shared_with_of(people: &[Person]) -> String {
    if people.is_empty() {
        return "not shared yet".to_string();
    }
    let names: Vec<&str> = people.iter().map(|person| person.name).collect();
    let list = names.join(" and ");
    format!("shared with {list}")
}

/// A file with the papers and the people it is shared with tucked behind
/// it. A look closer fans them out; a press keeps them fanned.
#[component]
fn PaperStack(
    file: PaperFile,
    /// The people the file is shared with. The first two have their card
    /// behind it.
    people: Vec<Person>,
    /// Whether the stack stays fanned out once the pointer has left.
    is_pinned: bool,
    on_pinned_change: EventHandler<bool>,
    /// Fans the stack out with no pointer on it, for a demonstration.
    #[props(default)]
    is_fanned: bool,
    /// Shows the stack held down, for a demonstration that presses it.
    #[props(default)]
    is_pressed: bool,
    #[props(into)] class: Option<String>,
) -> Element {
    let peek = use_peek();
    let is_held_open = is_fanned || is_pinned;
    let shows_fan = peek.is_peeking() || is_held_open;
    let shared_with = shared_with_of(&people);
    let label = format!("{}, {shared_with}. Keep the papers fanned out", file.name);
    let pressed_shape = pressed_shape_of(is_pressed);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[STACK, pressed_shape, &caller_classes]);
    let swap_key = is_pinned.to_string();
    let kind_and_size = format!("{} · {}", file.kind, file.size);
    let shown_people: Vec<(Person, &str)> = people.iter().copied().zip(PROFILE_POSES).collect();
    rsx! {
        button {
            r#type: "button",
            "aria-pressed": "{is_pinned}",
            "aria-label": label,
            "data-fanned": "{shows_fan}",
            onclick: move |_| on_pinned_change.call(!is_pinned),
            onpointerenter: move |event| peek.hover.starts(&event),
            onpointerleave: move |_| peek.hover.ends(),
            onfocus: move |_| peek.focus_enters(),
            onblur: move |_| peek.focus_leaves(),
            class: classes,
            for (id, pose) in SHEETS {
                Sheet { key: "{id}", pose }
            }
            for (person, pose) in shown_people {
                ProfileCard { key: "{person.id}", person, pose }
            }
            span { class: "bg-card hairline-ring ring-border absolute inset-x-10 bottom-0 flex h-36 flex-col justify-between rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)] @max-xs:inset-x-4",
                span { class: "flex items-start gap-3",
                    span {
                        style: FILE_GEM,
                        class: "gem-plate flex size-9 shrink-0 items-center justify-center rounded-lg",
                        FileTextIcon { class: "size-4" }
                    }
                    span { class: "min-w-0 flex-1",
                        span { class: "line-clamp-2 text-[13px] font-medium", "{file.name}" }
                        span { class: "text-muted-foreground block truncate text-xs tabular-nums",
                            "{kind_and_size}"
                        }
                    }
                    Swap { swap_key, class: "mt-0.5",
                        if is_pinned {
                            PinIcon {
                                fill: "currentColor",
                                class: "text-primary-ink size-4",
                            }
                        }
                        if !is_pinned {
                            PinIcon { class: "text-muted-foreground size-4" }
                        }
                    }
                }
                span { class: "flex items-center justify-between gap-2",
                    span { class: "flex items-center",
                        for person in people {
                            Avatar {
                                key: "{person.id}",
                                seed: person.name,
                                class: "ring-card -ms-1.5 size-5 ring-2 first:ms-0",
                            }
                        }
                    }
                    span { class: "text-muted-foreground truncate text-xs", "{file.edited}" }
                }
            }
        }
    }
}

const FILE: PaperFile = PaperFile {
    name: "Board report, third quarter.pdf",
    kind: "PDF",
    size: "2.4 MB",
    edited: "Edited 2h ago",
};

fn announcement_of(is_pinned: bool) -> String {
    if is_pinned {
        return "The papers stay fanned out".to_string();
    }
    "The papers are back behind the card".to_string()
}

/// A stack of papers behind a file card: a look closer fans the papers
/// and the people it is shared with out, a press keeps them fanned. The
/// demonstration fans it, pins it and lets it go.
#[component]
pub fn Card10() -> Element {
    let mut is_pinned = use_signal(|| false);
    let mut is_fanned = use_signal(|| false);
    let mut announcement = use_signal(String::new);
    let (pressed, press) = use_press::<()>();
    let hover = use_hover();
    let is_hovered = hover.is_hovered();
    let demo = use_card_demo(
        vec![
            AutoplayStep::new(1500.0, move || is_fanned.set(true)),
            AutoplayStep::new(1700.0, move || press.call(())),
            AutoplayStep::new(PRESS_LEAD, move || is_pinned.set(true)),
            AutoplayStep::new(500.0, move || is_fanned.set(false)),
            AutoplayStep::new(1900.0, move || press.call(())),
            AutoplayStep::new(PRESS_LEAD, move || is_pinned.set(false)),
        ],
        AutoplayOptions::new()
            .loop_after(1400.0)
            .on_reset(move || {
                is_pinned.set(false);
                is_fanned.set(false);
            })
            .enabled(!is_hovered),
    );
    // Only a person's press is said: a pointer resting on the stack pauses
    // the demonstration, and that pause must stay silent.
    let pin_from_stack = move |next_is_pinned: bool| {
        is_pinned.set(next_is_pinned);
        let message = announcement_of(next_is_pinned);
        announcement.set(message);
    };
    // A pointer on the piece only pauses the demonstration: its fan holds
    // then, and lets go once a person took over.
    let holds_demo_pose = demo.is_autoplaying() || is_hovered;
    let is_demo_fanned = is_fanned() && holds_demo_pose;
    let is_pressed = pressed().is_some();
    rsx! {
        div {
            class: "min-h-60 w-full max-w-[20rem]",
            "data-ndekoui-autoplay": demo.autoplay_mark(),
            "data-ndekoui-kept-height": demo.kept_mark(),
            onmounted: move |event| demo.on_mounted(event),
            onpointerenter: move |event| hover.starts(&event),
            onpointerleave: move |_| hover.ends(),
            PaperStack {
                file: FILE,
                people: vec![AMARA, JONAS],
                is_pinned: is_pinned(),
                on_pinned_change: pin_from_stack,
                is_fanned: is_demo_fanned,
                is_pressed,
            }
            LiveRegion { message: announcement() }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
