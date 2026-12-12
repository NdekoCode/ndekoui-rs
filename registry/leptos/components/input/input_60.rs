use leptos::prelude::*;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::{EyeIcon, EyeOffIcon};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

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

/// The character at `index`, counted as `Array.from` counts them.
fn character_at(password: &str, index: usize) -> String {
    let character = password.chars().nth(index);
    character.map(String::from).unwrap_or_default()
}

fn row_style_of(scroll_offset: i32) -> String {
    let row_offset = -scroll_offset;
    format!("translate:{row_offset}px 0")
}

fn visibility_glyph_of(is_visible: bool) -> AnyView {
    if is_visible {
        return view! { <EyeOffIcon class="size-4" /> }.into_any();
    }
    view! { <EyeIcon class="size-4" /> }.into_any()
}

fn cell_content_of(shows_character: bool, character: Signal<String>) -> AnyView {
    if shows_character {
        return (move || character.get()).into_any();
    }
    view! { <span class="size-[0.35em] rounded-full bg-current"></span> }.into_any()
}

/// A password field whose show button morphs each dot into its character,
/// one after the other, and back.
#[component]
pub fn Input60() -> impl IntoView {
    let input_id = use_id();
    let input_ref = NodeRef::<leptos::html::Input>::new();
    let password = RwSignal::new(String::new());
    let is_visible = RwSignal::new(false);
    let morph = RwSignal::new(None::<Morph>);
    let scroll_offset = RwSignal::new(0);
    let should_reduce_motion = use_prefers_reduced_motion();
    let swap_motion = Signal::derive(move || swap_variants_of(should_reduce_motion.get()));
    let visible = Signal::derive(move || is_visible.get());
    let glyphs = use_swap(visible, |is_visible: &bool| *is_visible);
    let is_morphing = move || morph.with(Option::is_some);
    let field_class = Signal::derive(move || cn(&[FIELD, field_ink_of(is_morphing())]));
    let overlay_class = move || cn(&[OVERLAY, overlay_visibility_of(is_morphing())]);
    let row_style = move || row_style_of(scroll_offset.get());
    let input_type = move || input_type_of(is_visible.get());
    let character_count = move || password.with(|password| password.chars().count());
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(current) = morph.get() else {
            return;
        };
        let timeout = start_timeout(move || morph.set(None), current.duration_ms);
        on_cleanup(move || timeout.clear());
    });
    let change_password = move |text: String| password.set(text);
    let toggle_visibility = move |_| {
        is_visible.update(|is_visible| *is_visible = !*is_visible);
        if should_reduce_motion.get_untracked() {
            return;
        }
        let input = input_ref.get_untracked();
        let scroll_left = input.map_or(0, |input| input.scroll_left());
        scroll_offset.set(scroll_left);
        let length = password.with_untracked(|password| password.chars().count());
        morph.update(|current| *current = Some(next_morph_of(*current, length)));
    };
    let overlay = move || {
        let renders_overlay = !should_reduce_motion.get();
        renders_overlay.then(|| {
            view! {
                <span aria-hidden="true" class=overlay_class>
                    <span class="flex whitespace-pre" style=row_style>
                        <For each=move || 0..character_count() key=|index| *index let:index>
                            <MaskCell index=index password=password is_visible=visible />
                        </For>
                    </span>
                </span>
            }
        })
    };
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel>"Password"</FieldLabel>
            <div class="relative">
                <Input
                    node_ref=input_ref
                    id=input_id.clone()
                    class=field_class
                    attr:r#type=input_type
                    attr:autocomplete="new-password"
                    attr:spellcheck="false"
                    attr:placeholder="At least 12 characters"
                    value=password
                    on_value_change=change_password
                />
                {overlay}
                <button
                    type="button"
                    class=FIELD_BUTTON
                    on:click=toggle_visibility
                    aria-label="Show password"
                    aria-pressed=move || is_visible.get().to_string()
                    aria-controls=input_id
                >
                    <For each=move || glyphs.rows() key=|row| row.key let:row>
                        <GlyphRow is_visible=row.item presence=row.presence motion=swap_motion />
                    </For>
                </button>
            </div>
        </Field>
    }
}

/// The eye or the crossed eye, entering and leaving its place.
#[component]
fn GlyphRow(
    is_visible: bool,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span class="flex" style=move || presence.style() node_ref=presence.node()>
            {visibility_glyph_of(is_visible)}
        </span>
    }
}

/// One character's cell over the field: a dot or the character, swapped
/// after the cells before it.
#[component]
fn MaskCell(index: usize, password: RwSignal<String>, is_visible: Signal<bool>) -> impl IntoView {
    let character = Signal::derive(move || password.with(|password| character_at(password, index)));
    let motion = Signal::stored(cell_variants_of(index));
    let swap = use_swap(is_visible, |is_visible: &bool| *is_visible);
    view! {
        <span class="relative inline-flex w-[1ch] items-center justify-center">
            <For each=move || swap.rows() key=|row| row.key let:row>
                <CellRow
                    shows_character=row.item
                    character=character
                    presence=row.presence
                    motion=motion
                />
            </For>
        </span>
    }
}

/// The dot or the character of a cell, entering and leaving its place.
#[component]
fn CellRow(
    shows_character: bool,
    character: Signal<String>,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span
            class="inline-flex items-center justify-center"
            style=move || presence.style()
            node_ref=presence.node()
        >
            {cell_content_of(shows_character, character)}
        </span>
    }
}
