use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::icons::{DiceIcon, LockIcon, UnlockIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::skeleton::Skeleton;

use super::parts::panel::{PanelCard, hint_look, use_steps};
use super::parts::picture::Picture;

const TILE_MS: u64 = 380;

const TILES: usize = 4;

const START_SEED: u32 = 4_821;

const SEED_CEILING: u32 = 10_000;

fn tile_look() -> Look {
    Look::new()
        .group("group")
        .relative()
        .block()
        .w_full()
        .overflow_hidden()
        .rounded(theme().radius_lg)
        .transition(Moves::MOVE | Moves::SHADOW, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .active(|look| look.scale(0.98))
        .motion_reduce(|look| look.active(|look| look.scale(1.0)))
}

fn picture_in_look() -> Look {
    Look::new()
        .transition(Moves::OPACITY, 300, Curve::Default)
        .starting(|look| look.opacity(0.0))
}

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

fn tile_look_of(is_picked: bool) -> Look {
    if is_picked {
        return cn([tile_look(), Look::new().ring(px(2.0), theme().primary)]);
    }
    tile_look()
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

pub struct AiStudio07 {
    key: Key,
}

component!(AiStudio07);
ndekoui_gpui::default_new!(AiStudio07);

#[allow(dead_code)]
impl AiStudio07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AiStudio07 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let prompt = use_signal(window, cx, || {
            "Quiet hills under a low sun, flat paper shapes".to_string()
        });
        let seed = use_signal(window, cx, || START_SEED);
        let seed_text = use_signal(window, cx, || START_SEED.to_string());
        let is_locked = use_signal(window, cx, || false);
        let shown = use_signal(window, cx, || TILES);
        let is_running = use_signal(window, cx, || false);
        let picked = use_signal(window, cx, || None::<usize>);
        let locked = is_locked();
        let current_seed = seed();
        let has_prompt = !prompt.read().trim().is_empty();
        let has_seed = seed_from(&seed_text.read()).is_some();
        let can_run = has_prompt && has_seed && !is_running();

        use_steps(window, cx, is_running, TILE_MS, {
            let is_running = is_running.clone();
            let shown = shown.clone();
            move || {
                let next = *shown.peek() + 1;
                shown.set(next);
                if next >= TILES {
                    is_running.set(false);
                }
            }
        });

        let draw_from = {
            let is_running = is_running.clone();
            let picked = picked.clone();
            let seed = seed.clone();
            let seed_text = seed_text.clone();
            let shown = shown.clone();
            move |next: u32| {
                seed.set(next);
                seed_text.set(next.to_string());
                picked.set(None);
                shown.set(0);
                is_running.set(true);
            }
        };
        let generate = {
            let draw_from = draw_from.clone();
            let is_locked = is_locked.clone();
            let prompt = prompt.clone();
            let seed = seed.clone();
            let seed_text = seed_text.clone();
            move |_: FormEvent| {
                prevent_default();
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
            }
        };
        let vary = {
            let picked = picked.clone();
            move |_| {
                let tile = *picked.peek();
                let Some(tile) = tile else {
                    return;
                };
                let base = tile_seed_of(*seed.peek(), tile);
                draw_from(base);
            }
        };

        PanelCard::new()
            .look(Look::new().max_w(rems(42.0)))
            .title("Picture variations")
            .note("Pictures are drawn from the seed in this demo. The prompt changes nothing.")
            .child(control::form(
                generate,
                div()
                    .look(Look::new().flex().flex_col().gap_3())
                    .child(
                        div()
                            .look(Look::new().flex().flex_wrap().items_end().gap_2())
                            .child(
                                Label::new()
                                    .look(
                                        Look::new()
                                            .min_w_0()
                                            .flex_grow(1.0)
                                            .flex_shrink(1.0)
                                            .flex_basis(rems(16.0))
                                            .flex_col()
                                            .items_stretch()
                                            .gap_1p5(),
                                    )
                                    .child("Prompt")
                                    .child(
                                        Input::new()
                                            .look(Look::new().font_weight(FontWeight::NORMAL))
                                            .value(prompt())
                                            .placeholder("Describe the picture")
                                            .on_value_change(move |text: String| prompt.set(text)),
                                    ),
                            )
                            .child(
                                Label::new()
                                    .look(Look::new().w_24().flex_col().items_stretch().gap_1p5())
                                    .child("Seed")
                                    .child(
                                        Input::new()
                                            .look(
                                                Look::new()
                                                    .font_weight(FontWeight::NORMAL)
                                                    .tabular(),
                                            )
                                            .value(seed_text())
                                            .aria_invalid(!has_seed)
                                            .on_value_change(move |text: String| {
                                                seed_text.set(text)
                                            }),
                                    ),
                            )
                            .child(
                                Button::new()
                                    .r#type("button")
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::Icon)
                                    .aria_label(lock_label_of(locked))
                                    .aria_pressed(locked)
                                    .on_click({
                                        let locked = locked.clone();
                                        move |_| is_locked.set(!locked)
                                    })
                                    .map(|parent| {
                                        if locked {
                                            return parent.child(LockIcon::new());
                                        }
                                        parent.child(UnlockIcon::new())
                                    }),
                            )
                            .child(
                                Button::new()
                                    .r#type("submit")
                                    .disabled(!can_run)
                                    .focusable_when_disabled(true)
                                    .child("Generate"),
                            ),
                    )
                    .child(div().look(hint_look()).map(|parent| {
                        if has_seed {
                            return parent.child(lock_hint_of(locked));
                        }
                        parent.child(
                            div()
                                .look(Look::new().text_color(theme().destructive_ink))
                                .child("The seed is a number from 0 to 9999."),
                        )
                    })),
            ))
            .child(
                div()
                    .look(Look::new().grid().grid_cols(2).gap_2())
                    .children((0..TILES).map(|tile| {
                        if tile < shown() {
                            return html::button()
                                .key(tile)
                                .look(tile_look_of(picked() == Some(tile)))
                                .aria_pressed(picked() == Some(tile))
                                .on_click({
                                    let picked = picked.clone();
                                    let tile = tile.clone();
                                    move |_| picked.set(Some(tile))
                                })
                                .child(
                                    Picture::new()
                                        .look(picture_in_look())
                                        .seed(tile_seed_of(current_seed, tile))
                                        .label(tile_label_of(
                                            tile,
                                            tile_seed_of(current_seed, tile),
                                        )),
                                )
                                .into_any_element();
                        }
                        Skeleton::new()
                            .key(tile)
                            .look(
                                Look::new()
                                    .aspect_ratio(4.0 / 3.0)
                                    .w_full()
                                    .rounded(theme().radius_lg),
                            )
                            .into_any_element()
                    })),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap_2(),
                    )
                    .child(div().look(Look::new().text_size(px(13.0))).map(|parent| {
                        if let Some(tile) = picked() {
                            return parent
                                .child(tile_label_of(tile, tile_seed_of(current_seed, tile)));
                        }
                        parent.child(
                            div()
                                .look(Look::new().text_color(theme().muted_foreground))
                                .child("Pick a picture to go further with it."),
                        )
                    }))
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .disabled(picked().is_none())
                            .on_click(vary)
                            .child(DiceIcon::new())
                            .child("Four more like this"),
                    ),
            )
            .child(LiveRegion::new().message(notice_of(shown())))
    }
}
