//! Addresses become chips on Enter, comma or space; a pasted list splits
//! into chips.

use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{AlertCircleIcon, ClockIcon, UserIcon, XIcon};
use ndekoui_leptos::motion::{
    BothNodes, LayoutSlide, PresenceItem, PresenceMode, PresenceMotion, PresenceRow, Target,
    Transition, use_layout_slide, use_presence_list, use_row_presence,
};
use ndekoui_leptos::use_prefers_reduced_motion;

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

fn glyph_of(glyph: ChipGlyph) -> AnyView {
    match glyph {
        ChipGlyph::Clock => view! { <ClockIcon stroke_width=2.25 /> }.into_any(),
        ChipGlyph::User => view! { <UserIcon stroke_width=2.25 /> }.into_any(),
        ChipGlyph::AlertCircle => view! { <AlertCircleIcon stroke_width=2.25 /> }.into_any(),
    }
}

fn look_by_email(chips: &[FieldChip], email: &str) -> Option<ChipLook> {
    let found = chips.iter().find(|chip| chip.email == email)?;
    Some(found.look)
}

fn last_email_of(chips: &[FieldChip]) -> Option<String> {
    let last = chips.last()?;
    Some(last.email.clone())
}

/// The characters that make a paste a list: spaces, commas, semicolons.
fn is_list_separator(character: char) -> bool {
    let is_space = character.is_whitespace();
    let is_punctuation = character == ',' || character == ';';
    is_space || is_punctuation
}

fn same_keys(
    drawn: &[PresenceItem<String, FieldChip>],
    next: &[PresenceItem<String, FieldChip>],
) -> bool {
    let drawn_keys = drawn.iter().map(|row| &row.key);
    let next_keys = next.iter().map(|row| &row.key);
    drawn_keys.eq(next_keys)
}

/// One address, scaling in and out while the others slide to their new
/// places.
#[component]
fn EmailChip(
    first: FieldChip,
    chips: Signal<Vec<FieldChip>>,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    slide: LayoutSlide,
    on_remove: Callback<String>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let email = first.email.clone();
    let first_look = first.look;
    let look_email = email.clone();
    // A row keeps its first item: read the look anew, and keep the last one
    // once the chip leaves.
    let look = Memo::new(move |previous: Option<&ChipLook>| {
        let found = chips.with(|all| look_by_email(all, &look_email));
        let kept = previous.copied().unwrap_or(first_look);
        found.unwrap_or(kept)
    });
    let color = Signal::derive(move || look.get().color.to_string());
    let hint = move || look.get().hint;
    let has_hint = move || !look.get().hint.is_empty();
    let glyph = move || {
        let icon = look.get().icon;
        icon.map(glyph_of)
    };
    let remove_label = format!("Remove {email}");
    let removed = email.clone();
    let remove = move |_| on_remove.run(removed.clone());
    let nodes = BothNodes(presence.node(), slide.item());
    view! {
        <span class="flex" style=move || presence.style() node_ref=nodes>
            <Chip color=color attr:title=hint class=CHIP>
                {glyph}
                <span class="truncate">{email}</span>
                <Show when=has_hint>
                    <span class="sr-only">{hint}</span>
                </Show>
                <button type="button" aria-label=remove_label on:click=remove class=REMOVE>
                    <XIcon class="size-3" />
                </button>
            </Chip>
        </span>
    }
}

/// Addresses become chips on Enter, comma or space; a pasted list splits
/// into chips.
#[component]
pub fn EmailChipsField(
    id: String,
    /// The addresses, each with the look of what sending does with it.
    #[prop(into)]
    chips: Signal<Vec<FieldChip>>,
    #[prop(into)] draft: Signal<String>,
    #[prop(into)] is_invalid: Signal<bool>,
    described_by: String,
    on_draft_change: Callback<String>,
    on_commit: Callback<String>,
    on_remove: Callback<String>,
) -> impl IntoView {
    let input_ref = NodeRef::<html::Input>::new();
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || chip_variants_of(should_reduce_motion.get()));
    let slide = use_layout_slide();
    let list = use_presence_list(
        chips,
        |chip: &FieldChip| chip.email.clone(),
        PresenceMode::Sync,
    );
    let drawn = RwSignal::new_local(list.rows());
    // Effects run after mount, and never on the server. When a chip comes in
    // or has left, the chips are measured before the page changes, then
    // slide to their new places, as elements with `layout`.
    Effect::new(move |_| {
        let next = list.rows();
        let is_same = drawn.with_untracked(|rows| same_keys(rows, &next));
        if !is_same {
            let reduce = should_reduce_motion.get_untracked();
            slide.slide_on_change(CHIP_TRANSITION, reduce);
        }
        drawn.set(next);
    });
    let focus_input = move || {
        let Some(input) = input_ref.get_untracked() else {
            return;
        };
        let _ = input.focus();
    };
    let has_draft = move || draft.with_untracked(|text| !text.trim().is_empty());
    let change_draft = move |event: ev::Event| on_draft_change.run(event_target_value(&event));
    let handle_key_down = move |event: ev::KeyboardEvent| {
        let key = event.key();
        let is_separator = SEPARATOR_KEYS.contains(&key.as_str());
        let has_text = has_draft();
        let commits_draft = is_separator && has_text;
        if commits_draft {
            event.prevent_default();
            on_commit.run(draft.get_untracked());
            return;
        }
        let is_backspace = key == "Backspace";
        let removes_last = is_backspace && !has_text;
        if !removes_last {
            return;
        }
        let last_email = chips.with_untracked(|all| last_email_of(all));
        let Some(last_email) = last_email else {
            return;
        };
        on_remove.run(last_email);
    };
    let handle_paste = move |event: ev::ClipboardEvent| {
        let data = event.clipboard_data();
        let pasted = data.and_then(|data| data.get_data("text").ok());
        let pasted = pasted.unwrap_or_default();
        let trimmed = pasted.trim();
        let has_several = trimmed.contains(is_list_separator);
        if !has_several {
            return;
        }
        event.prevent_default();
        on_commit.run(pasted);
    };
    let commit_on_blur = move |_: ev::FocusEvent| {
        if has_draft() {
            on_commit.run(draft.get_untracked());
        }
    };
    let remove_chip = Callback::new(move |email: String| {
        on_remove.run(email);
        focus_input();
    });
    let invalid_mark = move || is_invalid.get().then_some("true");
    let invalid_text = move || is_invalid.get().to_string();
    let field_class = cn(&[CONTROL_RECIPE, FIELD, FIELD_FOCUS]);
    view! {
        <div on:click=move |_| focus_input() data-invalid=invalid_mark class=field_class>
            <For each=move || drawn.get() key=|row| row.key.clone() let:row>
                <EmailChip
                    first=row.item
                    chips=chips
                    presence=row.presence
                    motion=motion
                    slide=slide
                    on_remove=remove_chip
                />
            </For>
            <input
                node_ref=input_ref
                id=id
                type="email"
                multiple=true
                autocomplete="off"
                value=""
                prop:value=move || draft.get()
                aria-invalid=invalid_text
                aria-describedby=described_by
                placeholder="name@company.com"
                on:input=change_draft
                on:keydown=handle_key_down
                on:paste=handle_paste
                on:blur=commit_on_blur
                class=INPUT
            />
        </div>
    }
}
