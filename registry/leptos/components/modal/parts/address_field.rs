use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use ndekoui_leptos::icons::{AlertCircleIcon, ClockIcon, UserIcon, XIcon};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Transition, use_layout_slide,
    use_presence_list, use_row_presence,
};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use crate::components::lib::recipes::CONTROL_RECIPE;
use crate::components::ui::chip::Chip;

use super::invite_emails::{AddressEntry, AddressGlyph, AddressLook, look_of};
use super::motion::{chip_variants_of, use_slid_list};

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

fn look_by_email(chips: &[FieldChip], email: &str) -> Option<AddressLook> {
    let mut candidates = chips.iter();
    let found = candidates.find(|chip| chip.email == email);
    found.map(|chip| chip.look)
}

fn glyph_of(glyph: AddressGlyph) -> AnyView {
    match glyph {
        AddressGlyph::Clock => view! { <ClockIcon stroke_width=2.25 /> }.into_any(),
        AddressGlyph::User => view! { <UserIcon stroke_width=2.25 /> }.into_any(),
        AddressGlyph::AlertCircle => view! { <AlertCircleIcon stroke_width=2.25 /> }.into_any(),
    }
}

#[component]
fn AddressChip(
    chip: FieldChip,
    #[prop(into)] chips: Signal<Vec<FieldChip>>,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    on_remove: Callback<String>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let email = StoredValue::new(chip.email.clone());
    let first_look = chip.look;
    // A row keeps its first item: read the look anew, and keep the last one
    // once the chip leaves.
    let look = Memo::new(move |previous: Option<&AddressLook>| {
        let found = email.with_value(|address| chips.with(|all| look_by_email(all, address)));
        let kept = previous.copied().unwrap_or(first_look);
        found.unwrap_or(kept)
    });
    let color = Signal::derive(move || look.get().color.to_string());
    let hint = move || look.get().hint;
    let has_hint = move || !look.get().hint.is_empty();
    let glyph = move || look.get().icon.map(glyph_of);
    let remove_label = format!("Remove {}", chip.email);
    let remove = move |_| on_remove.run(email.get_value());
    view! {
        <li class="flex max-w-full" title=hint style=move || presence.style() node_ref=presence.node()>
            <Chip color=color class=CHIP>
                {glyph}
                <span class="truncate">{chip.email}</span>
                <Show when=has_hint>
                    <span class="sr-only">{hint}</span>
                </Show>
                <button type="button" aria-label=remove_label on:click=remove class=REMOVE>
                    <XIcon class="size-3" />
                </button>
            </Chip>
        </li>
    }
}

/// The chips, as one list that slides when an address comes or goes.
#[component]
fn ChipList(
    #[prop(into)] chips: Signal<Vec<FieldChip>>,
    on_remove: Callback<String>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let variants = Signal::derive(move || chip_variants_of(should_reduce_motion.get()));
    let listed = Memo::new(move |_| chips.get());
    let slide = use_layout_slide();
    let drawn = use_slid_list(listed, slide, CHIP_SLIDE, should_reduce_motion);
    let rows = use_presence_list(
        drawn,
        |chip: &FieldChip| chip.email.clone(),
        PresenceMode::PopLayout,
    );
    view! {
        <ul aria-label="Addresses to invite" class="contents" node_ref=slide.node()>
            <For each=move || rows.rows() key=|row| row.key.clone() let:row>
                <AddressChip
                    chip=row.item
                    chips=chips
                    presence=row.presence
                    motion=variants
                    on_remove=on_remove
                />
            </For>
        </ul>
    }
}

/// One field for many addresses, like the To line of a mail: each address
/// becomes a chip tinted by what sending will do with it, a pasted list
/// fills it at once, Backspace on an empty line takes the last chip back.
#[component]
pub fn AddressField(
    #[prop(into)] label: String,
    #[prop(into)] chips: Signal<Vec<FieldChip>>,
    on_add: Callback<String>,
    on_remove: Callback<String>,
    /// Enter on an empty line, or Cmd Enter at any time, sends what the
    /// field holds.
    #[prop(optional, into)]
    on_submit_shortcut: Option<Callback<()>>,
    /// Sits at the right end of the field, such as the role of the batch.
    #[prop(optional, into)]
    trailing: Option<ViewFn>,
    #[prop(default = "name@company.com, another@company.com")] placeholder: &'static str,
    #[prop(default = "Add another address")] more_placeholder: &'static str,
    #[prop(optional, into)] described_by: MaybeProp<String>,
    #[prop(optional, into)] is_invalid: Signal<bool>,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let input_id = use_id();
    let input_for = input_id.clone();
    let input_ref = NodeRef::<html::Input>::new();
    let draft = RwSignal::new(String::new());
    let has_chips = move || chips.with(|all| !all.is_empty());
    let shown_placeholder = move || placeholder_of(has_chips(), placeholder, more_placeholder);
    let focus_input = move || {
        if let Some(input) = input_ref.get_untracked() {
            let _ = input.focus();
        }
    };
    let commit_draft = move || {
        let typed = draft.with_untracked(|text| text.trim().to_string());
        if typed.is_empty() {
            return false;
        }
        on_add.run(typed);
        draft.set(String::new());
        true
    };
    let change_draft = move |event: ev::Event| draft.set(event_target_value(&event));
    let remove_chip = Callback::new(move |email: String| {
        on_remove.run(email);
        focus_input();
    });
    let handle_key_down = move |event: ev::KeyboardEvent| {
        let key = event.key();
        let is_enter = key == "Enter";
        let has_modifier = event.meta_key() || event.ctrl_key();
        let is_draft_empty = draft.with_untracked(|text| text.trim().is_empty());
        let is_submit_shortcut = is_enter && has_modifier;
        let is_enter_on_empty_line = is_enter && is_draft_empty;
        let asks_to_send = is_submit_shortcut || is_enter_on_empty_line;
        let shortcut = on_submit_shortcut.filter(|_| asks_to_send);
        if let Some(shortcut) = shortcut {
            event.prevent_default();
            commit_draft();
            shortcut.run(());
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
        let is_draft_blank = draft.with_untracked(String::is_empty);
        let takes_last_chip = is_backspace && is_draft_blank;
        let last_chip = chips.with_untracked(|all| all.last().cloned());
        let taken = last_chip.filter(|_| takes_last_chip);
        if let Some(taken) = taken {
            on_remove.run(taken.email);
        }
    };
    let handle_paste = move |event: ev::ClipboardEvent| {
        let data = event.clipboard_data();
        let pasted = data.and_then(|data| data.get_data("text").ok());
        let pasted = pasted.unwrap_or_default();
        event.prevent_default();
        let typed = draft.get_untracked();
        on_add.run(format!("{typed} {pasted}"));
        draft.set(String::new());
    };
    let blur = move |_: ev::FocusEvent| {
        commit_draft();
    };
    let invalid_mark = move || is_invalid.get().then_some("true");
    let field_class = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[CONTROL_RECIPE, FIELD, FIELD_FOCUS, &caller_classes])
    };
    let trailing_view = trailing.map(|trailing| {
        view! { <div class="flex h-7 shrink-0 items-center">{trailing.run()}</div> }
    });
    view! {
        <div role="presentation" on:click=move |_| focus_input() data-invalid=invalid_mark class=field_class>
            <div class=SCROLLER>
                <Show when=has_chips>
                    <ChipList chips=chips on_remove=remove_chip />
                </Show>
                <label for=input_for class="sr-only">
                    {label}
                </label>
                <input
                    node_ref=input_ref
                    id=input_id
                    type="text"
                    inputmode="email"
                    autocomplete="off"
                    spellcheck="false"
                    value=""
                    prop:value=move || draft.get()
                    disabled=move || disabled.get()
                    aria-describedby=move || described_by.get()
                    aria-invalid=invalid_mark
                    placeholder=shown_placeholder
                    on:input=change_draft
                    on:keydown=handle_key_down
                    on:paste=handle_paste
                    on:blur=blur
                    class=INPUT
                />
            </div>
            {trailing_view}
        </div>
    }
    .into_any()
}
