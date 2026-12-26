use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
    BookOpenIcon, BoxIcon, CalendarIcon, ChartBarIcon, CompassIcon, FileTextIcon,
    FlipHorizontalIcon, HeartIcon, Icon, IconProps, LeafIcon, LightbulbIcon, MapPinIcon, MusicIcon,
    PackageIcon, RocketIcon, ShieldIcon, ShuffleIcon, StarIcon, StoreIcon, TargetIcon, Trash2Icon,
    TruckIcon, UsersIcon, WalletIcon, ZapIcon,
};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::popover::{
    Align, OpenChangeReason, Popover, PopoverContent, PopoverTrigger,
};
use crate::components::ui::segments::{Segment, Segments};

use super::parts::emojis::all_emojis;
use super::parts::picker::{EmojiPicker, use_picker_memory};

const ICONS: [(&str, Icon); 23] = [
    ("Page", FileTextIcon),
    ("Book", BookOpenIcon),
    ("Calendar", CalendarIcon),
    ("Chart", ChartBarIcon),
    ("Compass", CompassIcon),
    ("Box", BoxIcon),
    ("Package", PackageIcon),
    ("Truck", TruckIcon),
    ("Store", StoreIcon),
    ("Wallet", WalletIcon),
    ("Users", UsersIcon),
    ("Target", TargetIcon),
    ("Rocket", RocketIcon),
    ("Idea", LightbulbIcon),
    ("Leaf", LeafIcon),
    ("Heart", HeartIcon),
    ("Star", StarIcon),
    ("Energy", ZapIcon),
    ("Shield", ShieldIcon),
    ("Place", MapPinIcon),
    ("Music", MusicIcon),
    ("Mirror", FlipHorizontalIcon),
    ("Mix", ShuffleIcon),
];

const INKS: [(&str, &str); 6] = [
    ("Plain", "var(--foreground)"),
    ("First", "var(--series-1)"),
    ("Second", "var(--series-2)"),
    ("Third", "var(--series-3)"),
    ("Fourth", "var(--series-4)"),
    ("Fifth", "var(--series-5)"),
];

const RANDOM_STEP: usize = 37;

const PAGE: &str = "bg-card hairline-ring ring-border flex w-full min-w-0 max-w-lg flex-col gap-4 rounded-xl p-6 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const FACE: &str = "hover:bg-foreground/5 focus-visible:ring-ring/40 data-popup-open:bg-foreground/5 -ml-2 flex size-16 cursor-pointer items-center justify-center rounded-xl outline-none transition-colors duration-150 focus-visible:ring-[3px]";

const GLYPH: &str = "flex items-center justify-center text-5xl leading-none transition-[opacity,scale] duration-200 ease-(--ease-out-strong) starting:scale-75 starting:opacity-0 [&_svg]:size-11";

const ICON_CELL: &str = "hover:bg-foreground/[0.06] focus-visible:ring-ring/40 aria-pressed:bg-foreground/[0.08] flex aspect-square cursor-pointer items-center justify-center rounded-md outline-none transition-colors duration-150 focus-visible:ring-[3px] [&_svg]:size-5";

const INK: &str = "focus-visible:ring-ring/40 aria-checked:ring-foreground/60 flex size-6 cursor-pointer items-center justify-center rounded-full ring-2 ring-transparent outline-none transition-shadow duration-150 focus-visible:ring-[3px]";

#[derive(Clone, Debug, PartialEq)]
enum Face {
    None,
    Emoji(String),
    Icon(usize),
}

fn kinds() -> Vec<Segment> {
    vec![
        Segment::new("emoji", "Emoji"),
        Segment::new("icon", "Icons"),
    ]
}

fn emoji_after(step: usize) -> String {
    let count = all_emojis().count();
    let index = step * RANDOM_STEP % count;
    let mut emojis = all_emojis();
    let emoji = emojis.nth(index);
    emoji
        .map(|emoji| emoji.glyph.to_string())
        .unwrap_or_default()
}

fn random_face_of(kind: &str, step: usize) -> Face {
    if kind == "icon" {
        return Face::Icon(step * RANDOM_STEP % ICONS.len());
    }
    Face::Emoji(emoji_after(step))
}

fn trigger_label_of(face: &Face) -> &'static str {
    if *face == Face::None {
        return "Add an icon to the page";
    }
    "Change the icon of the page"
}

fn ink_style_of(ink: usize) -> String {
    let (_, color) = INKS[ink];
    format!("color:{color}")
}

fn swatch_style_of(color: &str) -> String {
    format!("background:{color}")
}

fn icon_view(index: usize) -> impl IntoView {
    let (_, icon) = ICONS[index];
    icon(IconProps::builder().build())
}

fn face_view(face: Face, ink: RwSignal<usize>) -> AnyView {
    match face {
        Face::None => view! {
            <span class=cn(&[GLYPH, "text-muted-foreground/50"])>
                <FileTextIcon />
            </span>
        }
        .into_any(),
        Face::Emoji(glyph) => view! {
            <For
                each=move || [glyph.clone()]
                key=|glyph| glyph.clone()
                let:glyph
            >
                <span class=GLYPH>{glyph}</span>
            </For>
        }
        .into_any(),
        Face::Icon(index) => view! {
            <For each=move || [index] key=|index| *index let:index>
                <span class=GLYPH style=move || ink_style_of(ink.get())>
                    {icon_view(index)}
                </span>
            </For>
        }
        .into_any(),
    }
}

#[component]
fn IconShelf(
    face: RwSignal<Face>,
    ink: RwSignal<usize>,
    #[prop(into)] on_pick: Callback<usize>,
) -> impl IntoView {
    let inks = INKS.into_iter().enumerate().map(|(index, (label, color))| {
        view! {
            <button
                type="button"
                role="radio"
                aria-label=format!("{label} colour")
                aria-checked=move || (ink.get() == index).to_string()
                class=INK
                on:click=move |_| ink.set(index)
            >
                <span class="size-4 rounded-full" style=swatch_style_of(color)></span>
            </button>
        }
    });
    let icons = ICONS.into_iter().enumerate().map(|(index, (label, _))| {
        let is_worn = move || face.with(|face| *face == Face::Icon(index));
        view! {
            <button
                type="button"
                aria-label=label
                aria-pressed=move || is_worn().to_string()
                class=ICON_CELL
                on:click=move |_| on_pick.run(index)
            >
                {icon_view(index)}
            </button>
        }
    });
    view! {
        <div class="flex flex-col gap-3 p-3">
            <div
                role="radiogroup"
                aria-label="Colour"
                class="flex items-center justify-between"
            >
                {inks.collect_view()}
            </div>
            <div class="grid grid-cols-7 gap-1" style=move || ink_style_of(ink.get())>
                {icons.collect_view()}
            </div>
        </div>
    }
}

#[component]
pub fn EmojiPicker04() -> impl IntoView {
    let memory = use_picker_memory();
    let face = RwSignal::new(Face::Emoji("🌱".to_string()));
    let kind = RwSignal::new("emoji".to_string());
    let ink = RwSignal::new(1_usize);
    let step = RwSignal::new(1_usize);
    let is_open = RwSignal::new(false);
    let shows_icons = move || kind.with(|kind| kind == "icon");
    let has_no_face = Signal::derive(move || face.with(|face| *face == Face::None));
    let wear = move |next: Face| {
        face.set(next);
        is_open.set(false);
    };
    let shuffle = move |_: ev::MouseEvent| {
        let next = kind.with_untracked(|kind| random_face_of(kind, step.get_untracked()));
        face.set(next);
        step.update(|step| *step += 1);
    };
    let change_open = move |(open, _): (bool, OpenChangeReason)| is_open.set(open);
    let emoji_shelf = move || {
        view! {
            <EmojiPicker
                memory=memory
                on_pick=move |glyph: String| wear(Face::Emoji(glyph))
            />
        }
    };
    view! {
        <article class=PAGE>
            <Popover open=is_open on_open_change=change_open>
                <PopoverTrigger
                    class=FACE
                    attr:aria-label=move || face.with(trigger_label_of)
                >
                    {move || face_view(face.get(), ink)}
                </PopoverTrigger>
                <PopoverContent
                    align=Align::Start
                    class="w-76 max-w-[calc(100vw-2rem)] overflow-hidden p-0"
                >
                    <div class="flex items-center gap-1 p-2 pb-0">
                        <Segments
                            label="Kind of icon"
                            value=kind
                            segments=kinds()
                            on_value_change=move |next: String| kind.set(next)
                        />
                        <Button
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::IconSm
                            class="ml-auto"
                            attr:aria-label="Pick one at random"
                            on_click=shuffle
                        >
                            <ShuffleIcon />
                        </Button>
                        <Button
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::IconSm
                            attr:aria-label="Remove the icon"
                            disabled=has_no_face
                            on_click=move |_: ev::MouseEvent| wear(Face::None)
                        >
                            <Trash2Icon />
                        </Button>
                    </div>
                    <Show when=shows_icons fallback=emoji_shelf>
                        <IconShelf
                            face=face
                            ink=ink
                            on_pick=move |index: usize| wear(Face::Icon(index))
                        />
                    </Show>
                </PopoverContent>
            </Popover>
            <div class="flex flex-col gap-1.5">
                <h2 class="text-2xl font-semibold text-balance">"Garden plan for spring"</h2>
                <p class="text-muted-foreground text-[13px] text-pretty">
                    "What goes in the ground, bed by bed, and who waters it. The icon above follows the page into the sidebar and the links to it."
                </p>
            </div>
        </article>
    }
}
