use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ClockIcon, PinIcon, PinOffIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::color_picker::{Color, ColorPicker, ColorSwatch};

use super::parts::surface::{CARD, ENTER, color_of, owned};

const MOST_RECENT: usize = 7;

const MOST_SAVED: usize = 7;

const EMPTY_SLOT: &str = "size-6 rounded-md border border-dashed border-foreground/15";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    Sky,
    Hill,
    House,
    Roof,
}

impl Part {
    const ALL: [Self; 4] = [Self::Sky, Self::Hill, Self::House, Self::Roof];

    fn label(self) -> &'static str {
        match self {
            Self::Sky => "Sky",
            Self::Hill => "Hill",
            Self::House => "House",
            Self::Roof => "Roof",
        }
    }

    fn path(self) -> &'static str {
        match self {
            Self::Sky => "M0 0H200V110H0Z",
            Self::Hill => "M0 84C40 62 70 64 104 78S170 88 200 70V110H0Z",
            Self::House => "M84 50H128V88H84Z",
            Self::Roof => "M78 52L106 28L134 52Z",
        }
    }
}

type Picture = [Color; 4];

fn first_picture() -> Picture {
    [
        color_of("#BAE6FD"),
        color_of("#4D7C0F"),
        color_of("#FEF3C7"),
        color_of("#B45309"),
    ]
}

fn first_recent() -> Vec<String> {
    owned(&["#B45309", "#FEF3C7", "#4D7C0F", "#BAE6FD"])
}

fn used(recent: &[String], color: Color) -> Vec<String> {
    let hex = color.hex();
    let mut next = vec![hex.clone()];
    let older = recent
        .iter()
        .filter(|kept| !kept.eq_ignore_ascii_case(&hex));
    next.extend(older.cloned());
    next.truncate(MOST_RECENT);
    next
}

fn is_kept(colors: &[String], color: Color) -> bool {
    let hex = color.hex();
    colors.iter().any(|kept| kept.eq_ignore_ascii_case(&hex))
}

fn toggled(colors: &[String], color: Color) -> Vec<String> {
    let hex = color.hex();
    if is_kept(colors, color) {
        let others = colors
            .iter()
            .filter(|kept| !kept.eq_ignore_ascii_case(&hex));
        return others.cloned().collect();
    }
    let mut next = colors.to_vec();
    next.push(hex);
    next
}

#[component]
fn SwatchRow(
    label: &'static str,
    colors: RwSignal<Vec<String>>,
    color: RwSignal<Color>,
) -> impl IntoView {
    let swatch_view = move |text: String| {
        let own = text.clone();
        let is_selected = Signal::derive(move || own.eq_ignore_ascii_case(&color.get().hex()));
        view! {
            <span class=cn(&["flex", ENTER])>
                <ColorSwatch
                    color=text
                    is_selected=is_selected
                    on_pick=move |next: Color| color.set(next)
                />
            </span>
        }
    };
    let slots = move || {
        let count = MOST_RECENT.saturating_sub(colors.with(Vec::len));
        let slots = (0..count).map(|_| view! { <span aria-hidden="true" class=EMPTY_SLOT></span> });
        slots.collect_view()
    };
    view! {
        <div role="group" aria-label=label class="flex flex-wrap gap-1.5">
            <For each=move || colors.get() key=|text| text.clone() children=swatch_view />
            {slots}
        </div>
    }
}

fn keep_view(is_saved: bool, hex: String) -> AnyView {
    if is_saved {
        return view! {
            <PinOffIcon />
            {format!("Stop keeping {hex}")}
        }
        .into_any();
    }
    view! {
        <PinIcon />
        {format!("Keep {hex}")}
    }
    .into_any()
}

#[component]
pub fn ColorPicker07() -> impl IntoView {
    let picture = RwSignal::new(first_picture());
    let color = RwSignal::new(color_of("#B45309"));
    let recent = RwSignal::new(first_recent());
    let saved = RwSignal::new(owned(&["#0369A1"]));
    let is_saved = Memo::new(move |_| saved.with(|saved| is_kept(saved, color.get())));
    let cannot_keep = Signal::derive(move || {
        let is_full = saved.with(Vec::len) >= MOST_SAVED;
        is_full && !is_saved.get()
    });
    let paint = move |index: usize| {
        let chosen = color.get_untracked();
        picture.update(|picture| picture[index] = chosen);
        let next = recent.with_untracked(|recent| used(recent, chosen));
        recent.set(next);
    };
    let keep = move |_: ev::MouseEvent| {
        let next = saved.with_untracked(|saved| toggled(saved, color.get_untracked()));
        saved.set(next);
    };
    let part_view = move |(index, part): (usize, Part)| {
        let press_key = move |event: ev::KeyboardEvent| {
            if event.key() == "Enter" {
                paint(index);
            }
        };
        view! {
            <path
                d=part.path()
                fill=move || picture.get()[index].hex()
                role="button"
                tabindex="0"
                aria-label=format!("Paint the {}", part.label())
                class="focus-visible:stroke-ring cursor-pointer outline-none transition-[fill,opacity] duration-150 hover:opacity-85 focus-visible:stroke-2"
                on:click=move |_| paint(index)
                on:keydown=press_key
            ></path>
        }
    };
    let parts = Part::ALL
        .into_iter()
        .enumerate()
        .map(part_view)
        .collect_view();
    view! {
        <section
            aria-label="Recent colors"
            class=cn(
                &[CARD, "grid w-full max-w-2xl gap-5 p-4 sm:grid-cols-[1fr_15rem]"],
            )
        >
            <div class="flex min-w-0 flex-col gap-4">
                <svg
                    viewBox="0 0 200 110"
                    role="group"
                    aria-label="Picture to color"
                    class="hairline-ring ring-foreground/10 w-full rounded-lg"
                >
                    {parts}
                </svg>
                <p class="text-muted-foreground text-xs">
                    "Choose a color, then press a shape. A color becomes recent once it is used."
                </p>
                <div class="flex flex-col gap-1.5">
                    <h4 class="text-muted-foreground flex items-center gap-1.5 text-xs">
                        <ClockIcon class="size-3.5" />
                        "Recent"
                    </h4>
                    <SwatchRow label="Recent colors" colors=recent color=color />
                </div>
                <div class="flex flex-col gap-1.5">
                    <h4 class="text-muted-foreground flex items-center gap-1.5 text-xs">
                        <PinIcon class="size-3.5" />
                        "Kept"
                    </h4>
                    <SwatchRow label="Kept colors" colors=saved color=color />
                </div>
            </div>
            <div class="flex flex-col gap-3">
                <ColorPicker
                    value=color
                    show_alpha=false
                    on_value_change=move |next: Color| color.set(next)
                />
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    disabled=cannot_keep
                    on_click=keep
                >
                    {move || keep_view(is_saved.get(), color.get().hex())}
                </Button>
            </div>
        </section>
    }
}
