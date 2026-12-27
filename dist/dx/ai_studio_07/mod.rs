use dioxus::prelude::*;

use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{DiceIcon, LockIcon, UnlockIcon};

use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::input::Input;
use crate::components::label::Label;
use crate::components::live_region::LiveRegion;
use crate::components::skeleton::Skeleton;

use self::parts::panel::{HINT, PanelCard, use_steps};
use self::parts::picture::Picture;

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
pub fn AiStudio07() -> Element {
    let mut prompt = use_signal(|| "Quiet hills under a low sun, flat paper shapes".to_string());
    let mut seed = use_signal(|| START_SEED);
    let mut seed_text = use_signal(|| START_SEED.to_string());
    let mut is_locked = use_signal(|| false);
    let mut shown = use_signal(|| TILES);
    let mut is_running = use_signal(|| false);
    let mut picked = use_signal(|| None::<usize>);
    let locked = is_locked();
    let current_seed = seed();
    let has_prompt = !prompt.read().trim().is_empty();
    let has_seed = seed_from(&seed_text.read()).is_some();
    let can_run = has_prompt && has_seed && !is_running();

    use_steps(is_running, TILE_MS, move || {
        let next = *shown.peek() + 1;
        shown.set(next);
        if next >= TILES {
            is_running.set(false);
        }
    });

    let mut draw_from = move |next: u32| {
        seed.set(next);
        seed_text.set(next.to_string());
        picked.set(None);
        shown.set(0);
        is_running.set(true);
    };
    let generate = move |event: FormEvent| {
        event.prevent_default();
        let typed = seed_from(&seed_text.peek());
        let Some(typed) = typed else {
            return;
        };
        let is_busy = *is_running.peek();
        let is_blank = prompt.peek().trim().is_empty();
        if is_busy || is_blank {
            return;
        }
        let is_edited = typed != *seed.peek();
        let keeps_seed = *is_locked.peek() || is_edited;
        if keeps_seed {
            draw_from(typed);
            return;
        }
        draw_from(next_seed(typed));
    };
    let vary = move |_| {
        let tile = *picked.peek();
        let Some(tile) = tile else {
            return;
        };
        let base = tile_seed_of(*seed.peek(), tile);
        draw_from(base);
    };

    rsx! {
        PanelCard {
            class: "max-w-2xl",
            title: "Picture variations",
            note: "Pictures are drawn from the seed in this demo. The prompt changes nothing.",
            form { class: "flex flex-col gap-3", onsubmit: generate,
                div { class: "flex flex-wrap items-end gap-2",
                    Label { class: "min-w-0 flex-[1_1_16rem] flex-col items-stretch gap-1.5",
                        "Prompt"
                        Input {
                            value: prompt(),
                            class: "font-normal",
                            placeholder: "Describe the picture",
                            on_value_change: move |text: String| prompt.set(text),
                        }
                    }
                    Label { class: "w-24 flex-col items-stretch gap-1.5",
                        "Seed"
                        Input {
                            value: seed_text(),
                            class: "font-normal tabular-nums",
                            inputmode: "numeric",
                            aria_invalid: "{!has_seed}",
                            on_value_change: move |text: String| seed_text.set(text),
                        }
                    }
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Icon,
                        aria_label: lock_label_of(locked),
                        aria_pressed: "{locked}",
                        onclick: move |_| is_locked.set(!locked),
                        if locked {
                            LockIcon {}
                        } else {
                            UnlockIcon {}
                        }
                    }
                    Button { r#type: "submit", disabled: !can_run, focusable_when_disabled: true, "Generate" }
                }
                p { class: HINT,
                    if has_seed {
                        {lock_hint_of(locked)}
                    } else {
                        span { class: "text-destructive-ink", "The seed is a number from 0 to 9999." }
                    }
                }
            }
            div { class: "grid grid-cols-2 gap-2",
                for tile in 0..TILES {
                    if tile < shown() {
                        button {
                            key: "{tile}",
                            r#type: "button",
                            "aria-pressed": "{picked() == Some(tile)}",
                            class: tile_class_of(picked() == Some(tile)),
                            onclick: move |_| picked.set(Some(tile)),
                            Picture {
                                seed: tile_seed_of(current_seed, tile),
                                label: tile_label_of(tile, tile_seed_of(current_seed, tile)),
                                class: PICTURE_IN,
                            }
                        }
                    } else {
                        Skeleton { key: "{tile}", class: "aspect-[4/3] w-full rounded-lg" }
                    }
                }
            }
            div { class: "flex flex-wrap items-center justify-between gap-2",
                p { class: "text-[13px]",
                    if let Some(tile) = picked() {
                        {tile_label_of(tile, tile_seed_of(current_seed, tile))}
                    } else {
                        span { class: "text-muted-foreground", "Pick a picture to go further with it." }
                    }
                }
                Button { variant: ButtonVariant::Outline, disabled: picked().is_none(), onclick: vary,
                    DiceIcon {}
                    "Four more like this"
                }
            }
            LiveRegion { message: notice_of(shown()) }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
