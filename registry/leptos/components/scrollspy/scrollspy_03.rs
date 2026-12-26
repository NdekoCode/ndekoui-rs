use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{
    Icon, IconProps, LeafIcon, MapPinIcon, PackageIcon, SunIcon, TruckIcon,
};
use ndekoui_leptos::{cn, use_id};

use crate::components::ui::page_moves::scroll_to_start;

use super::parts::reading::{Reading, follow, section_id_of};

struct Scene {
    name: &'static str,
    title: &'static str,
    text: &'static str,
    wash: &'static str,
    icon: Icon,
}

const SCENES: [Scene; 5] = [
    Scene {
        name: "Morning",
        title: "Up before the gulls",
        text: "The first oven is lit at four. By six there is bread on every shelf.",
        wash: "bg-chart-1/10",
        icon: SunIcon,
    },
    Scene {
        name: "Bread",
        title: "Six loaves, no more",
        text: "We bake a short list and bake it every day, so each one gets our full attention.",
        wash: "bg-chart-2/10",
        icon: PackageIcon,
    },
    Scene {
        name: "Grain",
        title: "From eleven kilometres away",
        text: "One mill, two farmers, and a field you can see from the shop door on a clear day.",
        wash: "bg-chart-3/10",
        icon: LeafIcon,
    },
    Scene {
        name: "Delivery",
        title: "At your door by eight",
        text: "The van does the coast road first, then the hill. Order before nine in the evening.",
        wash: "bg-chart-4/10",
        icon: TruckIcon,
    },
    Scene {
        name: "Visit",
        title: "Come and taste",
        text: "Harbor Row 14, every day but Monday. The end piece of the rye is free.",
        wash: "bg-primary/10",
        icon: MapPinIcon,
    },
];

const FRAME: &str = "hairline-ring ring-border relative h-[26rem] w-full min-w-0 max-w-4xl overflow-hidden rounded-xl";

const SCROLLER: &str = "focus-visible:inset-ring-ring/40 h-full snap-y snap-mandatory overflow-y-auto overscroll-contain outline-none focus-visible:inset-ring-2";

const SCENE: &str =
    "flex h-[26rem] snap-start flex-col justify-end gap-3 p-6 pr-16 sm:p-10 sm:pr-40";

const DOT_BUTTON: &str = "group/dot focus-visible:ring-ring/40 flex h-7 cursor-pointer items-center justify-end gap-2.5 rounded-full px-2 outline-none focus-visible:ring-[3px]";

const DOT: &str = "bg-foreground/25 group-hover/dot:bg-foreground/50 group-aria-[current=true]/dot:bg-primary block size-2 rounded-full transition-[background-color,scale] duration-200 ease-(--ease-out-strong) group-aria-[current=true]/dot:scale-150 motion-reduce:transition-colors";

const DOT_NAME: &str = "translate-x-1 text-xs font-medium opacity-0 transition-[opacity,translate] duration-150 group-hover/dot:translate-x-0 group-hover/dot:opacity-100 group-focus-visible/dot:translate-x-0 group-focus-visible/dot:opacity-100 group-aria-[current=true]/dot:translate-x-0 group-aria-[current=true]/dot:opacity-100 max-sm:hidden";

fn current_of(is_current: bool) -> Option<&'static str> {
    is_current.then_some("true")
}

fn neighbour_of(index: usize, key: &str) -> Option<usize> {
    let last = SCENES.len() - 1;
    match key {
        "ArrowUp" => Some(index.saturating_sub(1)),
        "ArrowDown" => Some((index + 1).min(last)),
        "Home" => Some(0),
        "End" => Some(last),
        _ => None,
    }
}

#[component]
pub fn Scrollspy03() -> impl IntoView {
    let reading = RwSignal::new(Reading::default());
    let id = use_id();
    let base = RwSignal::new(id);
    let go_to = move |index: usize| {
        let base = base.read_untracked();
        scroll_to_start(&base, &section_id_of(&base, index), 0.0);
    };
    let press_key = move |event: ev::KeyboardEvent| {
        let index = reading.read_untracked().index;
        if let Some(next) = neighbour_of(index, &event.key()) {
            event.prevent_default();
            go_to(next);
        }
    };
    view! {
        <div class=FRAME on:keydown=press_key>
            <div
                id=base.read_untracked().clone()
                tabindex="0"
                role="region"
                aria-label="About the bakery"
                class=SCROLLER
                on:scroll=move |_| follow(&base.read_untracked(), reading)
            >
                <For each=move || 0..SCENES.len() key=|index| *index let:index>
                    <section
                        id=section_id_of(&base.read_untracked(), index)
                        aria-label=SCENES[index].name
                        class=cn(&[SCENE, SCENES[index].wash])
                    >
                        <span
                            data-section=""
                            class="chip-3d mb-auto flex size-12 items-center justify-center rounded-xl [&_svg]:size-6"
                        >
                            {(SCENES[index].icon)(IconProps::builder().build())}
                        </span>
                        <h3 class="text-3xl font-semibold text-balance sm:text-4xl">
                            {SCENES[index].title}
                        </h3>
                        <p class="text-muted-foreground max-w-md text-sm text-pretty">
                            {SCENES[index].text}
                        </p>
                    </section>
                </For>
            </div>
            <nav
                aria-label="Sections"
                class="absolute inset-y-0 right-2 flex flex-col items-stretch justify-center gap-0.5 sm:right-4"
            >
                <For each=move || 0..SCENES.len() key=|index| *index let:index>
                    <button
                        type="button"
                        aria-label=SCENES[index].name
                        aria-current=move || current_of(reading.read().index == index)
                        class=DOT_BUTTON
                        on:click=move |_| go_to(index)
                    >
                        <span aria-hidden="true" class=DOT_NAME>{SCENES[index].name}</span>
                        <span aria-hidden="true" class=DOT></span>
                    </button>
                </For>
            </nav>
        </div>
    }
}
