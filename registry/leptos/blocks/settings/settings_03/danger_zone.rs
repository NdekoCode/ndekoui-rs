use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_leptos::number_format::{NumberFormat, NumberFormatOptions, NumberLocale};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use crate::components::ui::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
};
use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::input::Input;

use super::data::WORKSPACE_FACTS;
use super::settings_kit::SettingsRow;

const HOLD_MS: u64 = 2000;

const HOLD_KEYS: [&str; 2] = [" ", "Enter"];

const HOLD_BUTTON: &str =
    "text-destructive-ink touch-none overflow-hidden select-none [-webkit-touch-callout:none]";

const FILL: &str = "bg-destructive/15 absolute inset-0";

const FADE_FILL: &str = "opacity-0 transition-opacity duration-200";

const FADE_FILL_HOLDING: &str = "opacity-100 duration-[2000ms] ease-linear";

const CLIP_FILL: &str =
    "[clip-path:inset(0_100%_0_0)] transition-[clip-path] duration-200 ease-(--ease-out-strong)";

const CLIP_FILL_HOLDING: &str = "[clip-path:inset(0_0_0_0)] duration-[2000ms] ease-linear";

const CONSEQUENCES: &str =
    "bg-foreground/[0.03] hairline-divide-y divide-border flex flex-col rounded-lg text-[13px]";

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

const LINE_VARIANTS: PresenceMotion = PresenceMotion {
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

fn swap_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SWAP_VARIANTS
}

fn line_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    LINE_VARIANTS
}

fn is_hold_key(event: &ev::KeyboardEvent) -> bool {
    let key = event.key();
    HOLD_KEYS.contains(&key.as_str())
}

/// The resting fill and what holding adds to it. Clip-path moves the fill; with reduced motion
/// the fill fades in over the same two seconds, because the theme drops clip-path transitions
/// in that mode.
fn fill_parts_of(should_reduce_motion: bool) -> [&'static str; 2] {
    if should_reduce_motion {
        return [FADE_FILL, FADE_FILL_HOLDING];
    }
    [CLIP_FILL, CLIP_FILL_HOLDING]
}

fn holding_part_of(is_holding: bool, holding: &'static str) -> &'static str {
    if is_holding {
        return holding;
    }
    ""
}

fn hold_fill_class_of(is_holding: bool, should_reduce_motion: bool) -> String {
    let [resting, holding] = fill_parts_of(should_reduce_motion);
    let shown_holding = holding_part_of(is_holding, holding);
    let fill = cn(&[resting, shown_holding]);
    cn(&[FILL, &fill])
}

fn hold_label_of(is_holding: bool, label: &'static str) -> &'static str {
    if is_holding {
        return "Keep holding";
    }
    label
}

fn label_key_of(label: &&'static str) -> &'static str {
    label
}

fn slot_key_of(slot_key: &bool) -> bool {
    *slot_key
}

fn start_hold(is_holding: RwSignal<bool>) {
    if is_holding.get_untracked() {
        return;
    }
    is_holding.set(true);
}

fn stop_hold(is_holding: RwSignal<bool>) {
    is_holding.set(false);
}

#[component]
fn LabelRow(
    label: &'static str,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span style=move || presence.style() node_ref=presence.node()>
            {label}
        </span>
    }
}

/// A destructive action that asks for intent: the fill crosses the pill while it is pressed and
/// drains on release.
#[component]
fn HoldButton(
    label: &'static str,
    hint: &'static str,
    #[prop(into)] on_complete: Callback<()>,
) -> impl IntoView {
    let is_holding = RwSignal::new(false);
    let hint_id = use_id();
    let described_by = hint_id.clone();
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || swap_variants_of(should_reduce_motion.get()));
    let fill_class = move || hold_fill_class_of(is_holding.get(), should_reduce_motion.get());
    let shown_label = Signal::derive(move || hold_label_of(is_holding.get(), label));
    let labels = use_swap(shown_label, label_key_of);
    // The hold completes after two seconds; letting go earlier, or leaving, clears it.
    Effect::new(move |_| {
        if !is_holding.get() {
            return;
        }
        let complete = move || {
            is_holding.set(false);
            on_complete.run(());
        };
        let timer = start_timeout(complete, HOLD_MS);
        on_cleanup(move || timer.clear());
    });
    let press_pointer = move |_: ev::PointerEvent| start_hold(is_holding);
    let press_key = move |event: ev::KeyboardEvent| {
        if !is_hold_key(&event) {
            return;
        }
        event.prevent_default();
        if !event.repeat() {
            start_hold(is_holding);
        }
    };
    let release_key = move |event: ev::KeyboardEvent| {
        if is_hold_key(&event) {
            stop_hold(is_holding);
        }
    };
    view! {
        <Button
            variant=ButtonVariant::Outline
            class=HOLD_BUTTON
            attr:aria-describedby=described_by
            on_pointer_down=press_pointer
            on_key_down=press_key
            on_key_up=release_key
            on:pointerup=move |_| stop_hold(is_holding)
            on:pointerleave=move |_| stop_hold(is_holding)
            on:pointercancel=move |_| stop_hold(is_holding)
            on:focusout=move |_| stop_hold(is_holding)
        >
            <span aria-hidden="true" class=fill_class />
            <AnimatedSize r#as=AnimatedSizeAs::Span axis=SizeAxis::Width content_class="relative flex">
                <For each=move || labels.rows() key=|row| row.key let:row>
                    <LabelRow label=row.item presence=row.presence motion=motion />
                </For>
            </AnimatedSize>
        </Button>
        <span id=hint_id class="sr-only">
            {hint}
        </span>
    }
}

#[component]
fn LineRow(text: String, presence: PresenceRow, motion: Signal<PresenceMotion>) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span class="block" style=move || presence.style() node_ref=presence.node()>
            {text}
        </span>
    }
}

#[component]
fn SwappingLine(#[prop(into)] text: Signal<String>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || line_variants_of(should_reduce_motion.get()));
    let lines = use_swap(text, String::clone);
    view! {
        <span class="relative block">
            <For each=move || lines.rows() key=|row| row.key.clone() let:row>
                <LineRow text=row.item presence=row.presence motion=motion />
            </For>
        </span>
    }
}

#[component]
fn SlotRow(
    slot_key: bool,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    content: Callback<bool, AnyView>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span class="flex" style=move || presence.style() node_ref=presence.node()>
            {content.run(slot_key)}
        </span>
    }
}

/// The control of a row, swapped as a whole when its state flips. `content` draws the control
/// for a state, so the leaving one keeps its look.
#[component]
fn SwapSlot(
    #[prop(into)] slot_key: Signal<bool>,
    content: Callback<bool, AnyView>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || swap_variants_of(should_reduce_motion.get()));
    let slots = use_swap(slot_key, slot_key_of);
    view! {
        <AnimatedSize axis=SizeAxis::Width content_class="relative flex justify-end">
            <For each=move || slots.rows() key=|row| row.key let:row>
                <SlotRow slot_key=row.item presence=row.presence motion=motion content=content />
            </For>
        </AnimatedSize>
    }
}

fn grouped_of(value: u32) -> String {
    let options = NumberFormatOptions::new();
    let format = NumberFormat::new(NumberLocale::EnUs, &options);
    let Ok(format) = format else {
        return value.to_string();
    };
    format.format(f64::from(value))
}

fn count_of(count: u32, singular: &str, plural: &str) -> String {
    if count == 1 {
        return format!("1 {singular}");
    }
    let digits = grouped_of(count);
    format!("{digits} {plural}")
}

fn members_label() -> String {
    count_of(WORKSPACE_FACTS.members, "member", "members")
}

fn projects_label() -> String {
    count_of(WORKSPACE_FACTS.projects, "project", "projects")
}

fn tasks_label() -> String {
    count_of(WORKSPACE_FACTS.tasks, "task", "tasks")
}

fn grace_label() -> String {
    count_of(WORKSPACE_FACTS.grace_days, "day", "days")
}

fn access_line_of(members: u32) -> String {
    if members == 1 {
        return "1 member loses access".to_string();
    }
    format!("{} lose access", members_label())
}

fn archive_line_of(is_archived: bool) -> &'static str {
    if is_archived {
        return "Archived just now. Everyone can read, nobody can edit or track time";
    }
    "Everyone keeps read access; nobody can edit or track time until you restore it"
}

fn delete_line_of(is_scheduled: bool) -> String {
    if is_scheduled {
        return format!(
            "Deletion scheduled for {}. Until then you can cancel it",
            WORKSPACE_FACTS.deletion_date
        );
    }
    format!(
        "After {}, removes {}, {} and {}",
        grace_label(),
        members_label(),
        projects_label(),
        tasks_label()
    )
}

fn archive_control_of(
    is_archived: bool,
    on_restore: Callback<()>,
    on_archive: Callback<()>,
) -> AnyView {
    if is_archived {
        let restore = move |_: ev::MouseEvent| on_restore.run(());
        return view! {
            <Button variant=ButtonVariant::Outline on_click=restore>
                "Restore workspace"
            </Button>
        }
        .into_any();
    }
    view! {
        <HoldButton
            label="Hold to archive"
            hint="Press and hold for two seconds to archive the workspace"
            on_complete=on_archive
        />
    }
    .into_any()
}

fn delete_control_of(
    is_scheduled: bool,
    on_cancel: Callback<()>,
    on_open: Callback<()>,
) -> AnyView {
    if is_scheduled {
        let cancel = move |_: ev::MouseEvent| on_cancel.run(());
        return view! {
            <Button variant=ButtonVariant::Outline on_click=cancel>
                "Cancel deletion"
            </Button>
        }
        .into_any();
    }
    let open = move |_: ev::MouseEvent| on_open.run(());
    view! {
        <Button variant=ButtonVariant::Outline on_click=open class="text-destructive-ink">
            "Delete workspace"
        </Button>
    }
    .into_any()
}

/// Destructive rows apply at once: archive asks for a two-second hold, delete asks for the name.
#[component]
pub fn DangerZone(#[prop(into)] workspace_name: Signal<String>) -> impl IntoView {
    let is_archived = RwSignal::new(false);
    let is_deletion_scheduled = RwSignal::new(false);
    let is_dialog_open = RwSignal::new(false);
    let typed_name = RwSignal::new(String::new());
    let confirm_field_id = use_id();
    let is_name_missing = Signal::derive(move || {
        let name = workspace_name.get();
        let is_name_typed = typed_name.with(|typed| typed.trim() == name);
        !is_name_typed
    });
    let archive_line = Signal::derive(move || {
        let line = archive_line_of(is_archived.get());
        line.to_string()
    });
    let delete_line = Signal::derive(move || delete_line_of(is_deletion_scheduled.get()));
    let archive = Callback::new(move |()| is_archived.set(true));
    let restore = Callback::new(move |()| is_archived.set(false));
    let open_deletion = Callback::new(move |()| {
        typed_name.set(String::new());
        is_dialog_open.set(true);
    });
    let cancel_deletion = Callback::new(move |()| is_deletion_scheduled.set(false));
    let schedule_deletion = move |_: ev::MouseEvent| is_deletion_scheduled.set(true);
    let change_dialog_open = move |is_open: bool| is_dialog_open.set(is_open);
    let change_typed_name = move |name: String| typed_name.set(name);
    let archive_content =
        Callback::new(move |is_archived: bool| archive_control_of(is_archived, restore, archive));
    let delete_content = Callback::new(move |is_scheduled: bool| {
        delete_control_of(is_scheduled, cancel_deletion, open_deletion)
    });
    let title = move || format!("Delete {}?", workspace_name.get());
    let shown_name = move || workspace_name.get();
    let grace_text = format!(
        "Nothing is removed for {}. After that it cannot be undone.",
        grace_label()
    );
    let grace_note = StoredValue::new(grace_text);
    let access_line = access_line_of(WORKSPACE_FACTS.members);
    let loss_line = format!("{} and {} are deleted", projects_label(), tasks_label());
    view! {
        <SettingsRow
            label="Archive workspace"
            line=move || view! { <SwappingLine text=archive_line /> }
        >
            <SwapSlot slot_key=is_archived content=archive_content />
        </SettingsRow>
        <SettingsRow
            label="Delete workspace"
            line=move || view! { <SwappingLine text=delete_line /> }
        >
            <SwapSlot slot_key=is_deletion_scheduled content=delete_content />
        </SettingsRow>
        <AlertDialog open=is_dialog_open on_open_change=change_dialog_open>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>{title}</AlertDialogTitle>
                    <AlertDialogDescription>{grace_note.get_value()}</AlertDialogDescription>
                </AlertDialogHeader>
                <ul class=CONSEQUENCES>
                    <li class="px-3 py-2">{access_line.clone()}</li>
                    <li class="px-3 py-2">{loss_line.clone()}</li>
                    <li class="px-3 py-2">"Timesheets stay downloadable until the end"</li>
                </ul>
                <div class="flex flex-col gap-1.5">
                    <label for=confirm_field_id.clone() class="text-muted-foreground text-xs">
                        "Type "
                        <span class="text-foreground font-medium">{shown_name}</span>
                        " to confirm"
                    </label>
                    <Input
                        id=confirm_field_id.clone()
                        value=typed_name
                        on_value_change=change_typed_name
                        attr:autocomplete="off"
                        attr:spellcheck="false"
                    />
                </div>
                <AlertDialogFooter>
                    <AlertDialogCancel>"Keep workspace"</AlertDialogCancel>
                    <AlertDialogAction
                        variant=ButtonVariant::Destructive
                        disabled=is_name_missing
                        on_click=schedule_deletion
                    >
                        "Delete workspace"
                    </AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
