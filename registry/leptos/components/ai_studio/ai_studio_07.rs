use leptos::ev;
use leptos::prelude::*;

use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{DiceIcon, LockIcon, UnlockIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::skeleton::Skeleton;

use super::parts::panel::{HINT, PanelCard, use_steps};
use super::parts::picture::Picture;

const TILE_MS: u64 = 380;

const TILES: usize = 4;

const START_SEED: u32 = 4_821;

const SEED_CEILING: u32 = 10_000;

const TILE: &str = "group focus-visible:ring-ring/25 relative block w-full overflow-hidden rounded-lg outline-none transition-[scale,box-shadow] duration-150 focus-visible:ring-[3px] active:scale-[0.98] motion-reduce:active:scale-100";

const PICTURE_IN: &str = "transition-opacity duration-300 starting:opacity-0";

fn next_seed(seed: u32) -> u32 {
    let mixed = seed.wrapping_mul(7_919).wrapping_add(4_271);
    mixed % SEED_CEILING
}

fn tile_seed_of(seed: u32, tile: usize) -> u32 {
    let offset = tile as u32;
    (seed + offset * 37) % SEED_CEILING
}

fn seed_from(text: &str) -> Option<u32> {
    let seed = text.trim().parse::<u32>().ok()?;
    let is_allowed = seed < SEED_CEILING;
    is_allowed.then_some(seed)
}

fn tile_class_of(is_picked: bool) -> String {
    if is_picked {
        return cn(&[TILE, "ring-primary ring-2"]);
    }
    TILE.to_string()
}

fn tile_label_of(tile: usize, seed: u32) -> String {
    let number = tile + 1;
    format!("Variation {number}, seed {seed}")
}

fn notice_of(shown: usize) -> String {
    if shown < TILES {
        return format!("Drawing {} of {TILES}", shown + 1);
    }
    format!("{TILES} variations are ready")
}

fn lock_label_of(is_locked: bool) -> &'static str {
    if is_locked {
        return "Unlock the seed";
    }
    "Lock the seed"
}

fn lock_hint_of(is_locked: bool) -> &'static str {
    if is_locked {
        return "The seed is locked: the same prompt gives the same four pictures.";
    }
    "Each run picks a new seed. Lock it to get the same pictures again."
}

#[component]
fn Tile(
    tile: usize,
    seed: RwSignal<u32>,
    shown: RwSignal<usize>,
    picked: RwSignal<Option<usize>>,
) -> impl IntoView {
    let is_shown = move || tile < shown.get();
    let is_picked = move || picked.get() == Some(tile);
    let tile_seed = Signal::derive(move || tile_seed_of(seed.get(), tile));
    let label = Signal::derive(move || tile_label_of(tile, tile_seed.get()));
    let waiting = || view! { <Skeleton class="aspect-[4/3] w-full rounded-lg" /> };
    view! {
        <Show when=is_shown fallback=waiting>
            <button
                type="button"
                aria-pressed=move || is_picked().to_string()
                class=move || tile_class_of(is_picked())
                on:click=move |_| picked.set(Some(tile))
            >
                <Picture seed=tile_seed label=label class=PICTURE_IN />
            </button>
        </Show>
    }
}

#[component]
pub fn AiStudio07() -> impl IntoView {
    let prompt = RwSignal::new("Quiet hills under a low sun, flat paper shapes".to_string());
    let seed = RwSignal::new(START_SEED);
    let seed_text = RwSignal::new(START_SEED.to_string());
    let is_locked = RwSignal::new(false);
    let shown = RwSignal::new(TILES);
    let is_running = RwSignal::new(false);
    let picked = RwSignal::new(None::<usize>);
    let has_seed = move || seed_text.with(|text| seed_from(text).is_some());
    let cannot_run = Signal::derive(move || {
        let is_blank = prompt.with(|text| text.trim().is_empty());
        let has_no_seed = !has_seed();
        is_blank || has_no_seed || is_running.get()
    });

    use_steps(is_running, TILE_MS, move || {
        let next = shown.get_untracked() + 1;
        shown.set(next);
        if next >= TILES {
            is_running.set(false);
        }
    });

    let draw_from = move |next: u32| {
        seed.set(next);
        seed_text.set(next.to_string());
        picked.set(None);
        shown.set(0);
        is_running.set(true);
    };
    let generate = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let typed = seed_text.with_untracked(|text| seed_from(text));
        let Some(typed) = typed else {
            return;
        };
        let is_busy = is_running.get_untracked();
        let is_blank = prompt.with_untracked(|text| text.trim().is_empty());
        if is_busy || is_blank {
            return;
        }
        let is_edited = typed != seed.get_untracked();
        let keeps_seed = is_locked.get_untracked() || is_edited;
        if keeps_seed {
            draw_from(typed);
            return;
        }
        draw_from(next_seed(typed));
    };
    let vary = move |_: ev::MouseEvent| {
        let Some(tile) = picked.get_untracked() else {
            return;
        };
        let base = tile_seed_of(seed.get_untracked(), tile);
        draw_from(base);
    };
    let change_prompt = move |text: String| prompt.set(text);
    let change_seed = move |text: String| seed_text.set(text);
    let toggle_lock = move |_: ev::MouseEvent| is_locked.update(|locked| *locked = !*locked);
    let has_no_pick = Signal::derive(move || picked.get().is_none());
    let picked_line = move || {
        let Some(tile) = picked.get() else {
            return view! {
                <span class="text-muted-foreground">"Pick a picture to go further with it."</span>
            }
            .into_any();
        };
        tile_label_of(tile, tile_seed_of(seed.get(), tile)).into_any()
    };
    let notice = Signal::derive(move || notice_of(shown.get()));
    let tiles = (0..TILES).map(move |tile| {
        view! { <Tile tile=tile seed=seed shown=shown picked=picked /> }
    });

    view! {
        <PanelCard
            class="max-w-2xl"
            title="Picture variations"
            note="Pictures are drawn from the seed in this demo. The prompt changes nothing."
        >
            <form class="flex flex-col gap-3" on:submit=generate>
                <div class="flex flex-wrap items-end gap-2">
                    <Label class="min-w-0 flex-[1_1_16rem] flex-col items-stretch gap-1.5">
                        "Prompt"
                        <Input
                            value=prompt
                            class="font-normal"
                            attr:placeholder="Describe the picture"
                            on_value_change=change_prompt
                        />
                    </Label>
                    <Label class="w-24 flex-col items-stretch gap-1.5">
                        "Seed"
                        <Input
                            value=seed_text
                            class="font-normal tabular-nums"
                            attr:inputmode="numeric"
                            attr:aria-invalid=move || (!has_seed()).to_string()
                            on_value_change=change_seed
                        />
                    </Label>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Icon
                        attr:aria-label=move || lock_label_of(is_locked.get())
                        attr:aria-pressed=move || is_locked.get().to_string()
                        on_click=toggle_lock
                    >
                        <Show when=move || is_locked.get() fallback=|| view! { <UnlockIcon /> }>
                            <LockIcon />
                        </Show>
                    </Button>
                    <Button r#type="submit" disabled=cannot_run focusable_when_disabled=true>
                        "Generate"
                    </Button>
                </div>
                <p class=HINT>
                    <Show
                        when=has_seed
                        fallback=|| {
                            view! {
                                <span class="text-destructive-ink">
                                    "The seed is a number from 0 to 9999."
                                </span>
                            }
                        }
                    >
                        {move || lock_hint_of(is_locked.get())}
                    </Show>
                </p>
            </form>
            <div class="grid grid-cols-2 gap-2">{tiles.collect_view()}</div>
            <div class="flex flex-wrap items-center justify-between gap-2">
                <p class="text-[13px]">{picked_line}</p>
                <Button variant=ButtonVariant::Outline disabled=has_no_pick on_click=vary>
                    <DiceIcon />
                    "Four more like this"
                </Button>
            </div>
            <LiveRegion message=notice />
        </PanelCard>
    }
}
