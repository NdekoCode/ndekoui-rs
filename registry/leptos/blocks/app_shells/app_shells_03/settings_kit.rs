use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::CheckIcon;
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use crate::components::lib::recipes::ControlSize;
use crate::components::ui::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};
use crate::components::ui::switch::Switch;

pub const SETTINGS_SURFACE: &str = "bg-card hairline-ring ring-border hairline-divide-y divide-border overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const ROW: &str = "flex min-h-14 flex-col gap-3 px-4 py-3 sm:flex-row sm:items-center sm:justify-between sm:gap-6";

const CHOICE: &str =
    "flex cursor-pointer items-start gap-3 px-4 py-3 transition-colors duration-150";

const PICKED_CHOICE: &str = "bg-primary/[0.06]";

const CONSEQUENCES: &str =
    "bg-foreground/[0.03] hairline-divide-y divide-border flex flex-col rounded-lg";

const ESCAPE_KEY: &str = "Escape";

const SAVED_NOTICE_MS: u64 = 1600;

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

const VIEW_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        y: Some(4.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        y: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        y: Some(-4.0),
        ..Target::NONE
    },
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

/// One value of a select.
#[derive(Clone, Copy, PartialEq)]
pub struct SelectOption {
    pub value: &'static str,
    pub label: &'static str,
}

/// One value of a choice, with the line that explains it.
#[derive(Clone, Copy, PartialEq)]
pub struct ChoiceOption {
    pub value: &'static str,
    pub label: &'static str,
    pub line: &'static str,
}

fn swap_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SWAP_VARIANTS
}

fn view_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    VIEW_VARIANTS
}

/// The id a control points to with `aria-describedby`, while its error shows.
pub fn described_by_of(has_error: bool, error_id: &str) -> Option<String> {
    if has_error {
        return Some(error_id.to_string());
    }
    None
}

/// A settings page: its title, the line under it, then its sections in one scrolling column.
#[component]
pub fn SettingsPage(
    title: &'static str,
    #[prop(into)] line: Signal<String>,
    children: Children,
) -> impl IntoView {
    view! {
        <div class="min-h-0 flex-1 overflow-y-auto">
            <div class="mx-auto flex w-full max-w-[42rem] flex-col gap-8 px-4 py-8 md:py-10">
                <div class="flex flex-col gap-1">
                    <h1 class="text-2xl font-semibold text-balance">{title}</h1>
                    <p class="text-muted-foreground text-[13px]">{move || line.get()}</p>
                </div>
                {children()}
            </div>
        </div>
    }
}

/// A titled group of rows on one surface. `line` explains the group under its title.
#[component]
pub fn SettingsSection(
    #[prop(into)] title: String,
    #[prop(into, optional)] line: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let heading_id = use_id();
    let labelled_by = heading_id.clone();
    let line_view = move || {
        let text = line.get()?;
        let paragraph = view! { <p class="text-muted-foreground text-xs">{text}</p> };
        Some(paragraph)
    };
    view! {
        <section aria-labelledby=labelled_by class="flex flex-col gap-3">
            <div class="flex flex-col gap-0.5">
                <h2 id=heading_id class="text-sm font-medium">
                    {title}
                </h2>
                {line_view}
            </div>
            <div class=SETTINGS_SURFACE>{children()}</div>
        </section>
    }
}

/// A row of a section: its label and line on the left, its control on the right.
#[component]
fn SettingsRow(
    label: &'static str,
    line: &'static str,
    #[prop(optional, into)] label_id: Option<String>,
    #[prop(optional, into)] line_id: Option<String>,
    children: Children,
) -> impl IntoView {
    view! {
        <div class=ROW>
            <div class="flex min-w-0 flex-col gap-0.5">
                <p id=label_id class="text-[13px] font-medium">
                    {label}
                </p>
                <p id=line_id class="text-muted-foreground text-xs">
                    {line}
                </p>
            </div>
            <div class="flex shrink-0 items-center gap-2">{children()}</div>
        </div>
    }
}

fn flag_key_of(flag: &bool) -> bool {
    *flag
}

fn edit_text_of(is_saved: bool) -> &'static str {
    if is_saved {
        return "Saved";
    }
    "Edit"
}

/// One label of the edit button, entering and leaving as the other one takes its place.
#[component]
fn EditLabelRow(
    is_saved: bool,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let check = is_saved.then(|| view! { <CheckIcon class="text-success-foreground size-3.5" /> });
    let text = edit_text_of(is_saved);
    view! {
        <span
            class="flex items-center gap-1.5"
            style=move || presence.style()
            node_ref=presence.node()
        >
            {check}
            {text}
        </span>
    }
}

/// The label of the edit button: Edit, or Saved with a check for a moment after a save.
#[component]
fn EditLabel(is_saved: RwSignal<bool>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || swap_variants_of(should_reduce_motion.get()));
    let labels = use_swap(is_saved, flag_key_of);
    view! {
        <For each=move || labels.rows() key=|row| row.key let:row>
            <EditLabelRow is_saved=row.item presence=row.presence motion=motion />
        </For>
    }
}

/// One view of an inline row, the value or its form, swapped as a whole.
#[component]
fn InlineView(
    is_editing: bool,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    content: Callback<bool, AnyView>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <div
            class="flex min-w-0 flex-col gap-1.5 sm:items-end"
            style=move || presence.style()
            node_ref=presence.node()
        >
            {content.run(is_editing)}
        </div>
    }
}

/// A value edited in place: Edit opens a small form, Save checks the draft and closes it, and
/// the button says Saved for a moment. Escape cancels.
#[component]
pub fn InlineTextRow(
    label: &'static str,
    line: &'static str,
    #[prop(into)] value: Signal<String>,
    #[prop(default = "text")] input_type: &'static str,
    validate: fn(&str) -> Option<&'static str>,
    #[prop(into)] on_save: Callback<String>,
) -> impl IntoView {
    let is_editing = RwSignal::new(false);
    let draft = RwSignal::new(value.get_untracked());
    let error = RwSignal::new(None::<&'static str>);
    let is_saved = RwSignal::new(false);
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || view_variants_of(should_reduce_motion.get()));
    let error_id = StoredValue::new(use_id());
    let has_error = Signal::derive(move || error.with(Option::is_some));
    let described_by = Signal::derive(move || {
        let id = error_id.get_value();
        described_by_of(has_error.get(), &id)
    });
    let is_invalid = move || has_error.get().to_string();
    let views = use_swap(is_editing, flag_key_of);
    let field = NodeRef::<html::Input>::new();
    // The form's field takes the focus once it is in the page, as React's `autoFocus`.
    Effect::new(move |_| {
        let Some(input) = field.get() else {
            return;
        };
        let _ = input.focus();
    });
    // The saved notice reads for a moment, then the button says Edit again.
    Effect::new(move |_| {
        if !is_saved.get() {
            return;
        }
        let timer = start_timeout(move || is_saved.set(false), SAVED_NOTICE_MS);
        on_cleanup(move || timer.clear());
    });
    let start_editing = move |_: ev::MouseEvent| {
        draft.set(value.get_untracked());
        error.set(None);
        is_saved.set(false);
        is_editing.set(true);
    };
    let cancel_editing = move || {
        error.set(None);
        is_editing.set(false);
    };
    let change_draft = move |next: String| {
        draft.set(next);
        error.set(None);
    };
    let handle_key_down = move |event: ev::KeyboardEvent| {
        if event.key() == ESCAPE_KEY {
            event.prevent_default();
            cancel_editing();
        }
    };
    let save = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let trimmed = draft.with_untracked(|text| text.trim().to_string());
        if let Some(problem) = validate(&trimmed) {
            error.set(Some(problem));
            return;
        }
        on_save.run(trimmed);
        is_editing.set(false);
        is_saved.set(true);
    };
    let content = Callback::new(move |is_editing_view: bool| {
        if is_editing_view {
            let form = view! {
                <form on:submit=save class="flex items-center gap-2">
                    <Input
                        node_ref=field
                        size=ControlSize::Sm
                        value=draft
                        on_value_change=change_draft
                        aria_describedby=described_by
                        class="w-full sm:w-56"
                        attr:r#type=input_type
                        attr:aria-label=label
                        attr:aria-invalid=is_invalid
                        on:keydown=handle_key_down
                    />
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        on_click=move |_: ev::MouseEvent| cancel_editing()
                    >
                        "Cancel"
                    </Button>
                    <Button r#type="submit" size=ButtonSize::Sm>
                        "Save"
                    </Button>
                </form>
                <Show when=move || has_error.get()>
                    <p id=error_id.get_value() class="text-destructive-ink text-xs">
                        {move || error.get()}
                    </p>
                </Show>
            };
            return form.into_any();
        }
        let lower_label = label.to_lowercase();
        let edit_label = format!("Edit {lower_label}");
        let shown = view! {
            <div class="flex min-w-0 items-center gap-2">
                <span class="min-w-0 truncate text-[13px]">{move || value.get()}</span>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    on_click=start_editing
                    class="text-muted-foreground"
                    attr:aria-label=edit_label
                >
                    <EditLabel is_saved=is_saved />
                </Button>
            </div>
        };
        shown.into_any()
    });
    view! {
        <div class=ROW>
            <div class="flex min-w-0 shrink-0 flex-col gap-0.5">
                <p class="text-[13px] font-medium">{label}</p>
                <p class="text-muted-foreground text-xs">{line}</p>
            </div>
            <For each=move || views.rows() key=|row| row.key let:row>
                <InlineView
                    is_editing=row.item
                    presence=row.presence
                    motion=motion
                    content=content
                />
            </For>
        </div>
    }
}

/// A setting turned on or off by a switch named by its row.
#[component]
pub fn SwitchRow(
    label: &'static str,
    line: &'static str,
    #[prop(into)] checked: Signal<bool>,
    #[prop(into)] on_checked_change: Callback<bool>,
) -> impl IntoView {
    let label_id = use_id();
    let line_id = use_id();
    let labelled_by = label_id.clone();
    let described_by = line_id.clone();
    view! {
        <SettingsRow label=label line=line label_id=label_id line_id=line_id>
            <Switch
                checked=checked
                on_checked_change=on_checked_change
                attr:aria-labelledby=labelled_by
                attr:aria-describedby=described_by
            />
        </SettingsRow>
    }
}

pub fn select_labels_of(options: &'static [SelectOption]) -> Vec<ItemLabel> {
    let labels = options
        .iter()
        .map(|option| ItemLabel::new(option.value.to_string(), option.label));
    labels.collect()
}

pub fn select_item_of(option: &'static SelectOption) -> impl IntoView + use<> {
    view! { <SelectItem value=option.value>{option.label}</SelectItem> }
}

/// A setting picked from a short list, named by its row.
#[component]
pub fn SelectRow(
    label: &'static str,
    line: &'static str,
    #[prop(into)] value: Signal<&'static str>,
    options: &'static [SelectOption],
    #[prop(into)] on_value_change: Callback<&'static str>,
) -> impl IntoView {
    let label_id = use_id();
    let labelled_by = label_id.clone();
    let picked = Signal::derive(move || Some(value.get().to_string()));
    let change_value = move |next: Option<String>| {
        let Some(next) = next else {
            return;
        };
        let found = options.iter().find(|option| option.value == next);
        if let Some(option) = found {
            on_value_change.run(option.value);
        }
    };
    // The list draws its items again each time it opens.
    let items = move || {
        let items = options.iter().map(select_item_of);
        items.collect_view()
    };
    view! {
        <SettingsRow label=label line=line label_id=label_id>
            <Select items=select_labels_of(options) value=picked on_value_change=change_value>
                <SelectTrigger attr:aria-labelledby=labelled_by class="w-full sm:w-48">
                    <SelectValue />
                </SelectTrigger>
                <SelectContent>{items}</SelectContent>
            </Select>
        </SettingsRow>
    }
}

fn choice_class_of(is_picked: bool) -> String {
    if is_picked {
        return cn(&[CHOICE, PICKED_CHOICE]);
    }
    CHOICE.to_string()
}

fn choice_of(option: &'static ChoiceOption, value: Signal<&'static str>) -> impl IntoView + use<> {
    let class = move || {
        let is_picked = value.get() == option.value;
        choice_class_of(is_picked)
    };
    view! {
        <label class=class>
            <RadioGroupItem value=option.value class="mt-0.5" />
            <span class="flex min-w-0 flex-col gap-0.5">
                <span class="text-[13px] font-medium">{option.label}</span>
                <span class="text-muted-foreground text-xs">{option.line}</span>
            </span>
        </label>
    }
}

/// A setting with a few values as cards of one radio group, each with the line that explains it.
#[component]
pub fn ChoiceCards(
    label: &'static str,
    #[prop(into)] value: Signal<&'static str>,
    options: &'static [ChoiceOption],
    #[prop(into)] on_value_change: Callback<&'static str>,
) -> impl IntoView {
    let change_value = move |next: String| {
        let found = options.iter().find(|option| option.value == next);
        if let Some(option) = found {
            on_value_change.run(option.value);
        }
    };
    let group_value = Signal::derive(move || value.get().to_string());
    let classes = cn(&[SETTINGS_SURFACE, "gap-0"]);
    // Drawn inside the group, so each radio reads its context.
    let choices = move || {
        let choices = options.iter().map(|option| choice_of(option, value));
        choices.collect_view()
    };
    view! {
        <RadioGroup
            value=group_value
            on_value_change=change_value
            class=classes
            attr:aria-label=label
        >
            {choices}
        </RadioGroup>
    }
}

fn consequence_items_of(consequences: &'static [&'static str]) -> impl IntoView + use<> {
    let items = consequences
        .iter()
        .map(|consequence| view! { <li class="px-3 py-2 text-[13px]">{*consequence}</li> });
    items.collect_view()
}

/// A destructive action that asks for the name of what it removes, then schedules the removal
/// with a way to cancel it.
#[component]
pub fn DangerRow(
    label: &'static str,
    line: &'static str,
    #[prop(into)] dialog_title: Signal<String>,
    action_label: &'static str,
    #[prop(into)] object_name: Signal<String>,
    consequences: &'static [&'static str],
    scheduled_line: &'static str,
) -> impl IntoView {
    let is_open = RwSignal::new(false);
    let typed_name = RwSignal::new(String::new());
    let is_scheduled = RwSignal::new(false);
    let confirm_field_id = StoredValue::new(use_id());
    let is_name_missing = Signal::derive(move || {
        let name = object_name.get();
        let is_name_typed = typed_name.with(|typed| typed.trim() == name);
        !is_name_typed
    });
    let open_confirmation = move |_: ev::MouseEvent| {
        typed_name.set(String::new());
        is_open.set(true);
    };
    let change_open = move |next: bool| is_open.set(next);
    let change_typed_name = move |name: String| typed_name.set(name);
    let confirm_deletion = move |_: ev::MouseEvent| is_scheduled.set(true);
    let cancel_deletion = move |_: ev::MouseEvent| is_scheduled.set(false);
    let pending_row = move || {
        let row = view! {
            <SettingsRow label=label line=line>
                <Button
                    variant=ButtonVariant::Outline
                    on_click=open_confirmation
                    class="text-destructive-ink"
                >
                    {action_label}
                </Button>
                <AlertDialog open=is_open on_open_change=change_open>
                    <AlertDialogContent>
                        <AlertDialogHeader>
                            <AlertDialogTitle>{move || dialog_title.get()}</AlertDialogTitle>
                            <AlertDialogDescription>
                                "This cannot be undone once the grace period ends"
                            </AlertDialogDescription>
                        </AlertDialogHeader>
                        <ul class=CONSEQUENCES>{consequence_items_of(consequences)}</ul>
                        <div class="flex flex-col gap-1.5">
                            <label
                                for=confirm_field_id.get_value()
                                class="text-muted-foreground text-xs"
                            >
                                "Type "
                                <span class="text-foreground font-medium">
                                    {move || object_name.get()}
                                </span>
                                " to confirm"
                            </label>
                            <Input
                                id=confirm_field_id.get_value()
                                value=typed_name
                                on_value_change=change_typed_name
                                attr:autocomplete="off"
                            />
                        </div>
                        <AlertDialogFooter>
                            <AlertDialogCancel>"Keep it"</AlertDialogCancel>
                            <AlertDialogAction
                                variant=ButtonVariant::Destructive
                                disabled=is_name_missing
                                on_click=confirm_deletion
                            >
                                {action_label}
                            </AlertDialogAction>
                        </AlertDialogFooter>
                    </AlertDialogContent>
                </AlertDialog>
            </SettingsRow>
        };
        row.into_any()
    };
    view! {
        <Show when=move || is_scheduled.get() fallback=pending_row>
            <SettingsRow label=label line=scheduled_line>
                <Button variant=ButtonVariant::Outline on_click=cancel_deletion>
                    "Cancel deletion"
                </Button>
            </SettingsRow>
        </Show>
    }
}
