use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{AlertCircleIcon, ClockIcon, UserIcon, XIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Transition, use_layout_slide,
    use_presence_list, use_row_presence,
};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::lib::recipes::CONTROL_RECIPE;
use crate::components::ui::chip::Chip;

use super::invite_emails::{AddressEntry, AddressGlyph, AddressLook, look_of};
use super::motion::chip_variants_of;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldChip {
    pub email: String,
    pub look: AddressLook,
}

const COMMIT_KEYS: [&str; 5] = ["Enter", ",", ";", " ", "Tab"];

/// motion's transition for a `layout` change when the element names none.
const CHIP_SLIDE: Transition = Transition::tween(0.45, CubicBezier::new(0.4, 0.0, 0.1, 1.0));

const FIELD: &str = "flex min-h-9 cursor-text items-start gap-1 p-1";

const FIELD_FOCUS: &str =
    "focus-within:border-foreground/30 focus-within:ring-ring/25 focus-within:ring-[3px]";

const SCROLLER: &str = "relative flex max-h-[7rem] min-w-0 flex-1 flex-wrap items-center gap-1 overflow-y-auto overscroll-contain";

const CHIP: &str = "h-6 max-w-full gap-1 pr-0.5 pl-1.5 text-xs";

const REMOVE: &str = "hover:bg-foreground/10 focus-visible:ring-ring/25 flex size-5 shrink-0 cursor-pointer items-center justify-center rounded-[5px] opacity-70 transition-[opacity,background-color] duration-150 outline-none hover:opacity-100 focus-visible:opacity-100 focus-visible:ring-[3px]";

const INPUT: &str = "placeholder:text-muted-foreground/75 h-7 min-w-36 flex-1 bg-transparent px-1.5 text-base outline-none disabled:cursor-not-allowed md:text-[13px]";

fn chip_of(entry: &AddressEntry) -> FieldChip {
    FieldChip {
        email: entry.email.clone(),
        look: look_of(entry.state),
    }
}

pub fn chips_of(entries: &[AddressEntry]) -> Vec<FieldChip> {
    let chips = entries.iter().map(chip_of);
    chips.collect()
}

fn placeholder_of(has_chips: bool, empty: &'static str, more: &'static str) -> &'static str {
    if has_chips {
        return more;
    }
    empty
}

fn glyph_of(glyph: AddressGlyph) -> Element {
    match glyph {
        AddressGlyph::Clock => rsx! {
            ClockIcon { stroke_width: 2.25 }
        },
        AddressGlyph::User => rsx! {
            UserIcon { stroke_width: 2.25 }
        },
        AddressGlyph::AlertCircle => rsx! {
            AlertCircleIcon { stroke_width: 2.25 }
        },
    }
}

/// The chips, as one list, so a change of it slides them.
fn layout_of(chips: &[FieldChip]) -> String {
    let emails: Vec<&str> = chips.iter().map(|chip| chip.email.as_str()).collect();
    emails.join(",")
}

#[component]
fn AddressChip(
    chip: FieldChip,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_remove: EventHandler<String>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let has_hint = !chip.look.hint.is_empty();
    let remove_label = format!("Remove {}", chip.email);
    let email = chip.email.clone();
    rsx! {
        li {
            class: "flex max-w-full",
            title: chip.look.hint,
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            Chip { color: chip.look.color, class: CHIP,
                {chip.look.icon.map(glyph_of)}
                span { class: "truncate", "{chip.email}" }
                if has_hint {
                    span { class: "sr-only", "{chip.look.hint}" }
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

/// The chips, as one list that slides when an address comes or goes.
#[component]
fn ChipList(chips: Vec<FieldChip>, on_remove: EventHandler<String>) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduces_motion = should_reduce_motion();
    let variants = chip_variants_of(reduces_motion);
    let slide = use_layout_slide();
    let layout = layout_of(&chips);
    // Before the list pops its leaving chips, so the slide reads where the
    // others stood.
    slide.follow(&layout, &CHIP_SLIDE, reduces_motion);
    let list = use_presence_list(
        &chips,
        |chip: &FieldChip| chip.email.clone(),
        PresenceMode::PopLayout,
    );
    let rows = list.rows();
    rsx! {
        ul {
            aria_label: "Addresses to invite",
            class: "contents",
            "data-ndekoui-slide": slide.mark(),
            onmounted: move |event| slide.on_mounted(event),
            for row in rows {
                AddressChip {
                    key: "{row.key}",
                    chip: row.item,
                    presence: row.presence,
                    motion: variants,
                    on_remove,
                }
            }
        }
    }
}

/// One field for many addresses, like the To line of a mail: each address
/// becomes a chip tinted by what sending will do with it, a pasted list
/// fills it at once, Backspace on an empty line takes the last chip back.
#[component]
pub fn AddressField(
    #[props(into)] label: String,
    chips: Vec<FieldChip>,
    on_add: EventHandler<String>,
    on_remove: EventHandler<String>,
    /// Enter on an empty line, or Cmd Enter at any time, sends what the
    /// field holds.
    on_submit_shortcut: Option<EventHandler<()>>,
    /// Sits at the right end of the field, such as the role of the batch.
    trailing: Option<Element>,
    #[props(default = "name@company.com, another@company.com")] placeholder: &'static str,
    #[props(default = "Add another address")] more_placeholder: &'static str,
    #[props(into)] described_by: Option<String>,
    #[props(default)] is_invalid: bool,
    #[props(default)] disabled: bool,
    #[props(into)] class: Option<String>,
) -> Element {
    let input_id = use_id();
    let mut input_ref = use_signal(|| None::<Rc<MountedData>>);
    let mut draft = use_signal(String::new);
    // A paste lands in the input as the browser puts it, then the input
    // event hands the whole line over as typed and pasted text.
    let mut is_pasting = use_signal(|| false);
    let has_chips = !chips.is_empty();
    let shown_placeholder = placeholder_of(has_chips, placeholder, more_placeholder);
    let last_email = chips.last().map(|chip| chip.email.clone());
    let typed = draft();
    let focus_input = move || {
        if let Some(element) = input_ref() {
            spawn(async move {
                let _ = element.set_focus(true).await;
            });
        }
    };
    let mut commit_draft = move || {
        let typed = draft.peek().trim().to_string();
        if typed.is_empty() {
            return false;
        }
        on_add.call(typed);
        draft.set(String::new());
        true
    };
    let change_draft = move |event: FormEvent| {
        let value = event.value();
        if !*is_pasting.peek() {
            draft.set(value);
            return;
        }
        is_pasting.set(false);
        on_add.call(value);
        draft.set(String::new());
    };
    let handle_key_down = move |event: KeyboardEvent| {
        // A paste that gave no input event, such as an image, must not turn
        // the next typed letter into an address.
        is_pasting.set(false);
        let key = event.key().to_string();
        let is_enter = key == "Enter";
        let modifiers = event.modifiers();
        let has_modifier = modifiers.meta() || modifiers.ctrl();
        let is_draft_empty = draft.peek().trim().is_empty();
        let is_submit_shortcut = is_enter && has_modifier;
        let is_enter_on_empty_line = is_enter && is_draft_empty;
        let asks_to_send = is_submit_shortcut || is_enter_on_empty_line;
        let shortcut = on_submit_shortcut.filter(|_| asks_to_send);
        if let Some(shortcut) = shortcut {
            event.prevent_default();
            commit_draft();
            shortcut.call(());
            return;
        }
        let is_commit_key = COMMIT_KEYS.contains(&key.as_str());
        if is_commit_key {
            let has_committed = commit_draft();
            let is_tab = key == "Tab";
            let keeps_tab_moving = is_tab && !has_committed;
            if !keeps_tab_moving {
                event.prevent_default();
            }
            return;
        }
        let is_backspace = key == "Backspace";
        let is_draft_blank = draft.peek().is_empty();
        let takes_last_chip = is_backspace && is_draft_blank;
        let taken = last_email.clone().filter(|_| takes_last_chip);
        if let Some(taken) = taken {
            on_remove.call(taken);
        }
    };
    let caller_classes = class.unwrap_or_default();
    let field_class = cn(&[CONTROL_RECIPE, FIELD, FIELD_FOCUS, &caller_classes]);
    let invalid_mark = is_invalid.then_some("true");
    let trailing_view = trailing.map(|trailing| {
        rsx! {
            div { class: "flex h-7 shrink-0 items-center", {trailing} }
        }
    });
    rsx! {
        div {
            role: "presentation",
            onclick: move |_| focus_input(),
            "data-invalid": invalid_mark,
            class: field_class,
            div { class: SCROLLER,
                if has_chips {
                    ChipList {
                        chips: chips.clone(),
                        on_remove: move |email: String| {
                            on_remove.call(email);
                            focus_input();
                        },
                    }
                }
                label { r#for: "{input_id}", class: "sr-only", "{label}" }
                input {
                    onmounted: move |event| input_ref.set(Some(event.data())),
                    id: "{input_id}",
                    r#type: "text",
                    inputmode: "email",
                    autocomplete: "off",
                    "spellcheck": "false",
                    value: "{typed}",
                    disabled,
                    aria_describedby: described_by,
                    aria_invalid: invalid_mark,
                    placeholder: shown_placeholder,
                    oninput: change_draft,
                    onkeydown: handle_key_down,
                    onpaste: move |_| is_pasting.set(true),
                    onblur: move |_| {
                        commit_draft();
                    },
                    class: INPUT,
                }
            }
            {trailing_view}
        }
    }
}
