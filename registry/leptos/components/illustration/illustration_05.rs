use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::cn;

use super::parts::use_scene_frames::{SceneFrame, use_scene_frames};
use super::parts::use_scene_play::use_scene_play;
use crate::components::lib::brand_logos::{BrandLogo, BrandSlug};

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
    #[prop(into)] is_lit: Signal<bool>,
    on_point: Callback<()>,
) -> impl IntoView {
    let lit = move || is_lit.get().to_string();
    let style = format!("left:{};top:{}", place.left, place.top);
    let dots = (0..DOT_COUNT)
        .map(|_| view! { <span class="bg-foreground/15 size-1.5 rounded-full"></span> })
        .collect_view();
    let stubs = (0..stub_count_of(site.tab_count))
        .map(|_| view! { <span class="bg-foreground/[0.07] h-2.5 w-4 shrink-0 rounded-[3px]"></span> })
        .collect_view();
    view! {
        <div data-lit=lit style=style on:pointerenter=move |_| on_point.run(()) class=WINDOW_CLASS>
            <span class="hairline-ring ring-border absolute inset-0 rounded-[inherit] shadow-[0_1px_2px_rgb(0_0_0/0.06)]"></span>
            <span data-lit=lit class=LIT_RING_CLASS></span>
            <div class="relative flex h-full flex-col overflow-hidden rounded-[inherit]">
                <div class="bg-foreground/[0.04] flex h-6 shrink-0 items-center gap-1.5 px-2">
                    <span class="flex shrink-0 gap-1">{dots}</span>
                    <span class="bg-card flex h-4 max-w-[70%] shrink-0 items-center gap-1 rounded-[5px] px-1.5">
                        <BrandLogo brand=site.brand class="size-2.5 shrink-0" />
                        <span class="truncate text-[10px] leading-none font-medium">{site.title}</span>
                    </span>
                    <span class="flex min-w-0 gap-1.5 overflow-hidden">{stubs}</span>
                </div>
                <div class="flex min-h-0 flex-1 flex-col gap-1.5 p-2">
                    <span class="bg-foreground/[0.09] h-1.5 w-3/5 shrink-0 rounded-full"></span>
                    <span class="bg-foreground/[0.05] h-1.5 w-full shrink-0 rounded-full"></span>
                    <span class="bg-foreground/[0.05] h-1.5 w-4/5 shrink-0 rounded-full"></span>
                    <span class="bg-foreground/[0.04] mt-0.5 min-h-0 flex-1 rounded-md"></span>
                </div>
            </div>
        </div>
    }
}

/// Browser windows piled on each other, each with its own row of tabs.
/// A light wanders from window to window; under the pointer it follows
/// the window pointed at. It holds off screen and in a hidden tab, and
/// rests on the front window under reduced motion.
#[component]
fn TabOverload(
    windows: &'static [OverloadWindow],
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let play = use_scene_play::<Div>();
    let is_playing = play.is_playing;
    let pointed = RwSignal::new(None::<usize>);
    let pile_count = windows.len().min(SLOTS.len());
    let pile = &windows[..pile_count];
    let is_wandering = Signal::derive(move || {
        let playing = is_playing.get();
        let is_free = pointed.get().is_none();
        playing && is_free
    });
    let wandering = use_scene_frames(tour_of(pile_count), is_wandering, play.is_still);
    let lit = Signal::derive(move || {
        let pointed_at = pointed.get();
        pointed_at.unwrap_or_else(|| wandering.get())
    });
    let pile_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[PILE_CLASS, &caller_class])
    };
    let window_views = pile
        .iter()
        .zip(SLOTS)
        .enumerate()
        .map(|(index, (site, slot))| {
            let is_lit = Signal::derive(move || lit.get() == index);
            let on_point = Callback::new(move |()| pointed.set(Some(index)));
            view! { <BrowserWindow site=*site place=slot is_lit=is_lit on_point=on_point /> }
        })
        .collect_view();
    view! {
        <div
            node_ref=play.node_ref
            role="img"
            aria-label=label_of(pile)
            on:pointerleave=move |_| pointed.set(None)
            class=pile_class
        >
            {window_views}
        </div>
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
pub fn Illustration05() -> impl IntoView {
    view! { <TabOverload windows=&WINDOWS /> }
}
