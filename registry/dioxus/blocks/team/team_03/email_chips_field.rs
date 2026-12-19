//! Addresses become chips on Enter, comma or space; a pasted list splits
//! into chips.

use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{AlertCircleIcon, ClockIcon, UserIcon, XIcon};
use ndekoui_dioxus::motion::{
    LayoutSlide, PresenceItem, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_layout_slide, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::lib::recipes::CONTROL_RECIPE;
use crate::components::ui::chip::Chip;

const SEPARATOR_KEYS: [&str; 4] = ["Enter", ",", " ", "Tab"];

const CHIP_TRANSITION: Transition = Transition::tween(0.15, EASE_OUT_STRONG);

const CHIP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.9),
    ..Target::NONE
};

const CHIP_PRESENCE: PresenceMotion = PresenceMotion {
    initial: CHIP_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        ..Target::NONE
    },
    exit: CHIP_HIDDEN,
    transition: CHIP_TRANSITION,
    delay: 0.0,
    exit_transition: CHIP_TRANSITION,
    exit_delay: 0.0,
};

const CHIP_FADE: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: CHIP_TRANSITION,
    delay: 0.0,
    exit_transition: CHIP_TRANSITION,
    exit_delay: 0.0,
};

const FIELD: &str = "flex min-h-9 cursor-text flex-wrap items-center gap-1 px-1.5 py-1";

const FIELD_FOCUS: &str =
    "focus-within:border-foreground/30 focus-within:ring-ring/25 focus-within:ring-[3px]";

const CHIP: &str = "h-6 max-w-56 gap-1 pr-0.5 pl-2 text-[13px]";

const REMOVE: &str = "hover:bg-foreground/10 focus-visible:ring-ring/25 flex size-5 cursor-pointer items-center justify-center rounded-[5px] outline-none focus-visible:ring-[3px]";

const INPUT: &str = "placeholder:text-muted-foreground/75 h-6 min-w-40 flex-1 bg-transparent px-1 text-base outline-none md:text-[13px]";

/// The glyph a chip carries before its address.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChipGlyph {
    Clock,
    User,
    AlertCircle,
}

/// How a chip looks for what sending will do with its address.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChipLook {
    pub color: &'static str,
    pub icon: Option<ChipGlyph>,
    pub hint: &'static str,
}

/// An address of the field with its look.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldChip {
    pub email: String,
    pub look: ChipLook,
}

fn chip_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return CHIP_FADE;
    }
    CHIP_PRESENCE
}

fn glyph_of(glyph: ChipGlyph) -> Element {
    match glyph {
        ChipGlyph::Clock => rsx! {
            ClockIcon { stroke_width: 2.25 }
        },
        ChipGlyph::User => rsx! {
            UserIcon { stroke_width: 2.25 }
        },
        ChipGlyph::AlertCircle => rsx! {
            AlertCircleIcon { stroke_width: 2.25 }
        },
    }
}

/// The characters that make a paste a list: spaces, commas, semicolons.
fn is_list_separator(character: char) -> bool {
    let is_space = character.is_whitespace();
    let is_punctuation = character == ',' || character == ';';
    is_space || is_punctuation
}

/// The chips drawn, the leaving ones included, in their order: the slide
/// follows it, so the others slide once a chip has gone.
fn layout_of(rows: &[PresenceItem<String, FieldChip>]) -> String {
    let keys: Vec<&str> = rows.iter().map(|row| row.key.as_str()).collect();
    keys.join(",")
}

/// One address, scaling in and out while the others slide to their new
/// places.
#[component]
fn EmailChip(
    chip: FieldChip,
    presence: PresenceRow,
    motion: PresenceMotion,
    slide: LayoutSlide,
    on_remove: EventHandler<String>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let look = chip.look;
    let has_hint = !look.hint.is_empty();
    let remove_label = format!("Remove {}", chip.email);
    let email = chip.email.clone();
    rsx! {
        span {
            class: "flex",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            "data-ndekoui-slide-item": slide.mark(),
            onmounted: move |event: MountedEvent| {
                presence.on_mounted(event.clone());
                slide.on_mounted(event);
            },
            Chip { color: look.color, title: look.hint, class: CHIP,
                {look.icon.map(glyph_of)}
                span { class: "truncate", "{chip.email}" }
                if has_hint {
                    span { class: "sr-only", "{look.hint}" }
                }
                button {
                    r#type: "button",
                    aria_label: remove_label,
                    onclick: move |_| on_remove.call(email.clone()),
                    class: REMOVE,
                    XIcon { class: "size-3" }
                }
            }
        }
    }
}

/// Addresses become chips on Enter, comma or space; a pasted list splits
/// into chips.
#[component]
pub fn EmailChipsField(
    id: String,
    /// The addresses, each with the look of what sending does with it.
    chips: Vec<FieldChip>,
    draft: String,
    is_invalid: bool,
    described_by: String,
    on_draft_change: EventHandler<String>,
    on_commit: EventHandler<String>,
    on_remove: EventHandler<String>,
) -> Element {
    let mut input_ref = use_signal(|| None::<Rc<MountedData>>);
    // A paste lands in the input as the browser puts it, then the input
    // event hands the whole line over.
    let mut is_pasting = use_signal(|| false);
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let motion = chip_variants_of(reduce);
    let slide = use_layout_slide();
    let list = use_presence_list(
        &chips,
        |chip: &FieldChip| chip.email.clone(),
        PresenceMode::Sync,
    );
    let rows = list.rows();
    let layout = layout_of(&rows);
    // Before the page drops a chip that has left or draws a new one, so
    // the slide reads where the others stood.
    slide.follow(&layout, &CHIP_TRANSITION, reduce);
    let has_draft = !draft.trim().is_empty();
    let last_email = chips.last().map(|chip| chip.email.clone());
    let focus_input = move || {
        let Some(element) = input_ref() else {
            return;
        };
        spawn(async move {
            let _ = element.set_focus(true).await;
        });
    };
    let change_draft = move |event: FormEvent| {
        let value = event.value();
        let was_pasting = *is_pasting.peek();
        is_pasting.set(false);
        let trimmed = value.trim();
        let has_several = trimmed.contains(is_list_separator);
        let commits_paste = was_pasting && has_several;
        if commits_paste {
            on_commit.call(value);
            return;
        }
        on_draft_change.call(value);
    };
    let typed = draft.clone();
    let handle_key_down = move |event: KeyboardEvent| {
        // A paste that gave no input event, such as an image, must not turn
        // the next typed letter into an address.
        is_pasting.set(false);
        let key = event.key().to_string();
        let is_separator = SEPARATOR_KEYS.contains(&key.as_str());
        let commits_draft = is_separator && has_draft;
        if commits_draft {
            event.prevent_default();
            on_commit.call(typed.clone());
            return;
        }
        let is_backspace = key == "Backspace";
        let removes_last = is_backspace && !has_draft;
        let removed = last_email.clone().filter(|_| removes_last);
        if let Some(removed) = removed {
            on_remove.call(removed);
        }
    };
    let blurred = draft.clone();
    let commit_on_blur = move |_| {
        if has_draft {
            on_commit.call(blurred.clone());
        }
    };
    let invalid_mark = is_invalid.then_some("true");
    let field_class = cn(&[CONTROL_RECIPE, FIELD, FIELD_FOCUS]);
    rsx! {
        div {
            onclick: move |_| focus_input(),
            "data-invalid": invalid_mark,
            class: field_class,
            for row in rows {
                EmailChip {
                    key: "{row.key}",
                    chip: row.item,
                    presence: row.presence,
                    motion,
                    slide,
                    on_remove: move |email: String| {
                        on_remove.call(email);
                        focus_input();
                    },
                }
            }
            input {
                onmounted: move |event| input_ref.set(Some(event.data())),
                id,
                r#type: "email",
                multiple: true,
                autocomplete: "off",
                value: "{draft}",
                aria_invalid: "{is_invalid}",
                aria_describedby: described_by,
                placeholder: "name@company.com",
                oninput: change_draft,
                onkeydown: handle_key_down,
                onpaste: move |_| is_pasting.set(true),
                onblur: commit_on_blur,
                class: INPUT,
            }
        }
    }
}
