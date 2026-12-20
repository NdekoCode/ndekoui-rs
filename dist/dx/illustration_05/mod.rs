use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use self::parts::use_scene_frames::{SceneFrame, use_scene_frames};
use self::parts::use_scene_play::use_scene_play;
use crate::components::brand_logos::{BrandLogo, BrandSlug};

/// A browser window in the pile: the site it shows and how many tabs it
/// keeps open.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OverloadWindow {
    pub id: &'static str,
    pub title: &'static str,
    pub brand: BrandSlug,
    pub tab_count: usize,
}

/// Where a window sits in the pile, from the top left corner.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Slot {
    left: &'static str,
    top: &'static str,
}

const SLOTS: [Slot; 5] = [
    Slot {
        left: "4%",
        top: "8%",
    },
    Slot {
        left: "30%",
        top: "4%",
    },
    Slot {
        left: "14%",
        top: "26%",
    },
    Slot {
        left: "46%",
        top: "24%",
    },
    Slot {
        left: "26%",
        top: "44%",
    },
];

/// The order the light wanders through the pile, front window first.
const TOUR: [usize; 5] = [4, 1, 3, 0, 2];

const WANDER_MS: u64 = 1800;

/// A title bar shows at most this many tab stubs, however many are open.
const MAX_STUB_TABS: usize = 6;

const DOT_COUNT: usize = 3;

const PILE_CLASS: &str =
    "bg-foreground/[0.03] relative aspect-[4/3] w-full max-w-[22rem] rounded-xl";

const WINDOW_CLASS: &str = "bg-card absolute h-[46%] w-[48%] rounded-lg transition-[translate] duration-300 ease-(--ease-out-strong) data-[lit=true]:-translate-y-1.5";

const LIT_RING_CLASS: &str = "hairline-ring ring-primary-ink absolute inset-0 rounded-[inherit] opacity-0 shadow-[0_4px_8px_-2px_rgb(0_0_0/0.06),0_12px_32px_-4px_rgb(0_0_0/0.1)] transition-opacity duration-300 ease-(--ease-out-strong) data-[lit=true]:opacity-100";

fn tour_of(window_count: usize) -> Vec<SceneFrame<usize>> {
    let frames: Vec<SceneFrame<usize>> = TOUR
        .iter()
        .filter(|slot| **slot < window_count)
        .map(|slot| SceneFrame {
            state: *slot,
            hold_ms: WANDER_MS,
        })
        .collect();
    if frames.is_empty() {
        let only = SceneFrame {
            state: 0,
            hold_ms: WANDER_MS,
        };
        return vec![only];
    }
    frames
}

fn stub_count_of(tab_count: usize) -> usize {
    tab_count.min(MAX_STUB_TABS)
}

fn label_of(windows: &[OverloadWindow]) -> String {
    let titles: Vec<&str> = windows.iter().map(|site| site.title).collect();
    let list = titles.join(", ");
    let count = windows.len();
    format!("{count} browser windows piled on each other: {list}")
}

#[component]
fn BrowserWindow(
    site: OverloadWindow,
    place: Slot,
    is_lit: bool,
    on_point: EventHandler<()>,
) -> Element {
    let stub_count = stub_count_of(site.tab_count);
    rsx! {
        div {
            "data-lit": is_lit.to_string(),
            style: "left:{place.left};top:{place.top}",
            onpointerenter: move |_| on_point.call(()),
            class: WINDOW_CLASS,
            span { class: "hairline-ring ring-border absolute inset-0 rounded-[inherit] shadow-[0_1px_2px_rgb(0_0_0/0.06)]" }
            span { "data-lit": is_lit.to_string(), class: LIT_RING_CLASS }
            div { class: "relative flex h-full flex-col overflow-hidden rounded-[inherit]",
                div { class: "bg-foreground/[0.04] flex h-6 shrink-0 items-center gap-1.5 px-2",
                    span { class: "flex shrink-0 gap-1",
                        for dot in 0..DOT_COUNT {
                            span {
                                key: "{dot}",
                                class: "bg-foreground/15 size-1.5 rounded-full",
                            }
                        }
                    }
                    span { class: "bg-card flex h-4 max-w-[70%] shrink-0 items-center gap-1 rounded-[5px] px-1.5",
                        BrandLogo { brand: site.brand, class: "size-2.5 shrink-0" }
                        span { class: "truncate text-[10px] leading-none font-medium",
                            "{site.title}"
                        }
                    }
                    span { class: "flex min-w-0 gap-1.5 overflow-hidden",
                        for stub in 0..stub_count {
                            span {
                                key: "{stub}",
                                class: "bg-foreground/[0.07] h-2.5 w-4 shrink-0 rounded-[3px]",
                            }
                        }
                    }
                }
                div { class: "flex min-h-0 flex-1 flex-col gap-1.5 p-2",
                    span { class: "bg-foreground/[0.09] h-1.5 w-3/5 shrink-0 rounded-full" }
                    span { class: "bg-foreground/[0.05] h-1.5 w-full shrink-0 rounded-full" }
                    span { class: "bg-foreground/[0.05] h-1.5 w-4/5 shrink-0 rounded-full" }
                    span { class: "bg-foreground/[0.04] mt-0.5 min-h-0 flex-1 rounded-md" }
                }
            }
        }
    }
}

/// Browser windows piled on each other, each with its own row of tabs.
/// A light wanders from window to window; under the pointer it follows
/// the window pointed at. It holds off screen and in a hidden tab, and
/// rests on the front window under reduced motion.
#[component]
fn TabOverload(
    windows: &'static [OverloadWindow],
    #[props(into)] class: Option<String>,
) -> Element {
    let play = use_scene_play();
    let mut pointed = use_signal(|| None::<usize>);
    let pile_count = windows.len().min(SLOTS.len());
    let pile = &windows[..pile_count];
    let tour = use_hook(|| tour_of(pile_count));
    let is_free = pointed().is_none();
    let is_wandering = play.is_playing && is_free;
    let wandering = use_scene_frames(&tour, is_wandering, play.is_still);
    let pointed_at = pointed();
    let lit = pointed_at.unwrap_or(wandering);
    let caller_class = class.unwrap_or_default();
    let pile_class = cn(&[PILE_CLASS, &caller_class]);
    rsx! {
        div {
            role: "img",
            aria_label: label_of(pile),
            onpointerleave: move |_| pointed.set(None),
            class: pile_class,
            "data-ndekoui-scene-play": play.mark(),
            onmounted: move |event| play.on_mounted(event),
            for (index, (site, slot)) in pile.iter().zip(SLOTS).enumerate() {
                BrowserWindow {
                    key: "{site.id}",
                    site: *site,
                    place: slot,
                    is_lit: index == lit,
                    on_point: move |()| pointed.set(Some(index)),
                }
            }
        }
    }
}

const WINDOWS: [OverloadWindow; 5] = [
    OverloadWindow {
        id: "linear",
        title: "Linear",
        brand: BrandSlug::Linear,
        tab_count: 5,
    },
    OverloadWindow {
        id: "github",
        title: "GitHub",
        brand: BrandSlug::GitHub,
        tab_count: 3,
    },
    OverloadWindow {
        id: "notion",
        title: "Notion",
        brand: BrandSlug::Notion,
        tab_count: 6,
    },
    OverloadWindow {
        id: "figma",
        title: "Figma",
        brand: BrandSlug::Figma,
        tab_count: 4,
    },
    OverloadWindow {
        id: "gmail",
        title: "Gmail",
        brand: BrandSlug::Gmail,
        tab_count: 6,
    },
];

/// Five browser windows piled up, the light wandering between them.
#[component]
pub fn Illustration05() -> Element {
    rsx! {
        TabOverload { windows: &WINDOWS }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
