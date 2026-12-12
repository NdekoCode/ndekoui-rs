use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::{EyeIcon, EyeOffIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

/// One reveal or hide: the cells morph for `duration_ms`.
#[derive(Clone, Copy, PartialEq)]
struct Morph {
    id: u32,
    duration_ms: u64,
}

const SWAP_MS: u64 = 150;

const STAGGER_MS: u64 = 14;

const MAX_STAGGER_MS: u64 = 210;

const FIELD_BUTTON: &str = "text-muted-foreground hover:bg-foreground/5 hover:text-foreground focus-visible:ring-ring/25 absolute inset-y-0 end-1 my-auto flex size-6 items-center justify-center rounded-md outline-none transition-[color,background-color,box-shadow] focus-visible:ring-[3px] disabled:pointer-events-none disabled:opacity-50";

const OVERLAY: &str = "text-foreground pointer-events-none absolute inset-y-0 start-px end-8 flex items-center overflow-hidden ps-2.5 font-mono text-base md:text-[13px]";

const FIELD: &str = "caret-foreground pe-8 font-mono";

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const SWAP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const SWAP_VARIANTS: PresenceMotion = PresenceMotion {
    initial: SWAP_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: SWAP_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: FADE_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

fn swap_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SWAP_VARIANTS
}

fn input_type_of(is_visible: bool) -> &'static str {
    if is_visible {
        return "text";
    }
    "password"
}

fn field_ink_of(is_morphing: bool) -> &'static str {
    if is_morphing {
        return "text-transparent";
    }
    ""
}

fn overlay_visibility_of(is_morphing: bool) -> &'static str {
    if is_morphing {
        return "";
    }
    "invisible"
}

fn stagger_of(index: usize) -> u64 {
    let stagger = index as u64 * STAGGER_MS;
    stagger.min(MAX_STAGGER_MS)
}

/// The cell's swap, started later the further right the cell sits.
fn cell_variants_of(index: usize) -> PresenceMotion {
    let delay = stagger_of(index) as f64 / 1000.0;
    PresenceMotion {
        delay,
        exit_delay: delay,
        ..SWAP_VARIANTS
    }
}

fn next_morph_of(current: Option<Morph>, length: usize) -> Morph {
    let previous_id = current.map_or(0, |morph| morph.id);
    let last_stagger = stagger_of(length);
    Morph {
        id: previous_id + 1,
        duration_ms: last_stagger + SWAP_MS,
    }
}

fn row_style_of(scroll_offset: i32) -> String {
    let row_offset = -scroll_offset;
    format!("translate:{row_offset}px 0")
}

fn visibility_glyph_of(is_visible: bool) -> Element {
    if is_visible {
        return rsx! {
            EyeOffIcon { class: "size-4" }
        };
    }
    rsx! {
        EyeIcon { class: "size-4" }
    }
}

fn cell_content_of(shows_character: bool, character: String) -> Element {
    if shows_character {
        return rsx! { "{character}" };
    }
    rsx! {
        span { class: "size-[0.35em] rounded-full bg-current" }
    }
}

/// A password field whose show button morphs each dot into its character,
/// one after the other, and back.
#[component]
pub fn Input60() -> Element {
    let input_id = use_id();
    let mut input_ref = use_signal(|| None::<Rc<MountedData>>);
    let mut password = use_signal(String::new);
    let mut is_visible = use_signal(|| false);
    let mut morph = use_signal(|| None::<Morph>);
    let mut scroll_offset = use_signal(|| 0);
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let swap_motion = swap_variants_of(reduce);
    let visible = is_visible();
    let glyphs = use_swap(&visible, |is_visible: &bool| *is_visible);
    let glyph_rows = glyphs.rows();
    let is_morphing = morph().is_some();
    let field_class = cn(&[FIELD, field_ink_of(is_morphing)]);
    let overlay_class = cn(&[OVERLAY, overlay_visibility_of(is_morphing)]);
    let row_style = row_style_of(scroll_offset());
    let typed = password();
    let characters: Vec<char> = typed.chars().collect();
    let renders_overlay = !reduce;
    use_cleanup_effect(move || {
        let Some(current) = morph() else {
            return;
        };
        let timeout = start_timeout(move || morph.set(None), current.duration_ms);
        on_cleanup(move || timeout.clear());
    });
    let change_password = move |text: String| password.set(text);
    let toggle_visibility = move |_| {
        is_visible.toggle();
        if should_reduce_motion() {
            return;
        }
        let length = password.peek().chars().count();
        let current = *morph.peek();
        morph.set(Some(next_morph_of(current, length)));
        // The page answers the scroll a moment later; the cells keep their
        // place until it does.
        let Some(input) = input_ref() else {
            return;
        };
        spawn(async move {
            let Ok(offset) = input.get_scroll_offset().await else {
                return;
            };
            scroll_offset.set(offset.x as i32);
        });
    };
    rsx! {
        Field { class: "w-full max-w-xs",
            FieldLabel { "Password" }
            div { class: "relative",
                Input {
                    id: "{input_id}",
                    class: field_class,
                    r#type: input_type_of(visible),
                    autocomplete: "new-password",
                    "spellcheck": "false",
                    placeholder: "At least 12 characters",
                    value: "{typed}",
                    on_value_change: change_password,
                    onmounted: move |event: MountedEvent| input_ref.set(Some(event.data())),
                }
                if renders_overlay {
                    span { aria_hidden: "true", class: overlay_class,
                        span { class: "flex whitespace-pre", style: row_style,
                            for (index, character) in characters.into_iter().enumerate() {
                                MaskCell {
                                    key: "{index}",
                                    index,
                                    character: character.to_string(),
                                    is_visible: visible,
                                }
                            }
                        }
                    }
                }
                button {
                    r#type: "button",
                    class: FIELD_BUTTON,
                    onclick: toggle_visibility,
                    aria_label: "Show password",
                    aria_pressed: "{visible}",
                    aria_controls: "{input_id}",
                    for row in glyph_rows {
                        GlyphRow {
                            key: "{row.key}",
                            is_visible: row.item,
                            presence: row.presence,
                            motion: swap_motion,
                        }
                    }
                }
            }
        }
    }
}

/// The eye or the crossed eye, entering and leaving its place.
#[component]
fn GlyphRow(is_visible: bool, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class: "flex",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {visibility_glyph_of(is_visible)}
        }
    }
}

/// One character's cell over the field: a dot or the character, swapped
/// after the cells before it.
#[component]
fn MaskCell(index: usize, character: String, is_visible: bool) -> Element {
    let motion = cell_variants_of(index);
    let swap = use_swap(&is_visible, |is_visible: &bool| *is_visible);
    let rows = swap.rows();
    rsx! {
        span { class: "relative inline-flex w-[1ch] items-center justify-center",
            for row in rows {
                CellRow {
                    key: "{row.key}",
                    shows_character: row.item,
                    character: character.clone(),
                    presence: row.presence,
                    motion,
                }
            }
        }
    }
}

/// The dot or the character of a cell, entering and leaving its place.
#[component]
fn CellRow(
    shows_character: bool,
    character: String,
    presence: PresenceRow,
    motion: PresenceMotion,
) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class: "inline-flex items-center justify-center",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {cell_content_of(shows_character, character)}
        }
    }
}
