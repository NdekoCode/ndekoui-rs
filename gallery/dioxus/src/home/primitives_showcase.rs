//! Eight primitives to press, slide and open, as
//! `app/_home/primitives-showcase.tsx` draws them. ndekoui's save button
//! morphs with code of its own; the morph button of the registry plays the
//! same swap.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::UserIcon;

use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::recipes::ControlSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::dialog::{
    Dialog, DialogClose, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
    DialogTrigger,
};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};
use crate::components::ui::slider::{Slider, SliderThumbValue};
use crate::components::ui::switch::Switch;
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsTab};

const SAVE_MS: u64 = 800;

const SAVED_HOLD_MS: u64 = 1400;

#[component]
fn MorphingSave() -> Element {
    let mut state = use_signal(|| MorphState::Idle);
    let timeouts = use_timeouts();
    let labels = MorphLabels::new("Save changes", "Saving", "Saved");
    let save = move |_| {
        state.set(MorphState::Busy);
        timeouts.schedule(move || state.set(MorphState::Done), SAVE_MS);
        let reset_delay = SAVE_MS + SAVED_HOLD_MS;
        timeouts.schedule(move || state.set(MorphState::Idle), reset_delay);
    };
    rsx! {
        MorphButton { state: state(), labels, onclick: save, "aria-live": "polite" }
    }
}

fn first_value_of(values: &[f64]) -> f64 {
    values.first().copied().unwrap_or_default()
}

#[component]
fn VolumeSlider() -> Element {
    let mut volume = use_signal(|| vec![40.0]);
    let bubble = use_callback(move |_: usize| {
        let shown_volume = first_value_of(&volume.read());
        rsx! {
            SliderThumbValue { "{shown_volume}" }
        }
    });
    rsx! {
        Slider {
            value: volume(),
            on_value_change: move |next: Vec<f64>| volume.set(next),
            thumb_labels: vec!["Volume".to_string()],
            class: "w-48",
            thumb_content: bubble,
        }
    }
}

struct Choice {
    value: &'static str,
    label: &'static str,
}

const PRIORITIES: [Choice; 3] = [
    Choice {
        value: "low",
        label: "Low",
    },
    Choice {
        value: "medium",
        label: "Medium",
    },
    Choice {
        value: "high",
        label: "High",
    },
];

fn priority_labels() -> Vec<ItemLabel> {
    let labels = PRIORITIES
        .iter()
        .map(|priority| ItemLabel::new(priority.value, priority.label));
    labels.collect()
}

struct InviteRole {
    value: &'static str,
    label: &'static str,
    detail: &'static str,
}

const INVITE_ROLES: [InviteRole; 2] = [
    InviteRole {
        value: "member",
        label: "Member",
        detail: "Creates and edits tasks in every project",
    },
    InviteRole {
        value: "guest",
        label: "Guest",
        detail: "Sees only the projects they are invited to",
    },
];

fn role_item_of(role: &'static InviteRole) -> Element {
    let label = role.label;
    let detail = role.detail;
    rsx! {
        Label { class: "items-start",
            RadioGroupItem { value: role.value }
            span { class: "flex flex-col gap-0.5",
                span { "{label}" }
                span { class: "text-muted-foreground text-xs font-normal", "{detail}" }
            }
        }
    }
}

#[component]
fn InviteDialog() -> Element {
    let mut is_email_step = use_signal(|| true);
    let trigger_class = button_variants(ButtonVariant::Outline, ButtonSize::Default);
    let send_class = button_variants(ButtonVariant::Default, ButtonSize::Lg);
    let reset_on_close = move |is_open: bool| {
        if !is_open {
            is_email_step.set(true);
        }
    };
    rsx! {
        Dialog { on_open_change: reset_on_close,
            DialogTrigger { class: trigger_class,
                UserIcon {}
                "Invite people"
            }
            DialogContent {
                DialogHeader {
                    DialogTitle { "Invite people" }
                    DialogDescription { "The dialog grows to fit each step." }
                }
                if is_email_step() {
                    Field {
                        FieldLabel { "Email" }
                        Input { placeholder: "amara@lumen.example", size: ControlSize::Lg }
                    }
                } else {
                    RadioGroup { default_value: "member", "aria-label": "Role",
                        {INVITE_ROLES.iter().map(role_item_of)}
                    }
                }
                DialogFooter {
                    if is_email_step() {
                        Button {
                            size: ButtonSize::Lg,
                            onclick: move |_| is_email_step.set(false),
                            "Choose a role"
                        }
                    } else {
                        DialogClose { class: send_class, "Send invite" }
                    }
                }
            }
        }
    }
}

#[component]
fn PeriodTabs() -> Element {
    rsx! {
        Tabs { default_value: "week",
            TabsList { variant: TabsListVariant::Segmented, "aria-label": "Period",
                TabsTab { value: "day", "Day" }
                TabsTab { value: "week", "Week" }
                TabsTab { value: "month", "Month" }
            }
        }
    }
}

#[component]
fn DigestSwitch() -> Element {
    rsx! {
        Label {
            Switch { default_checked: true }
            "Email digest"
        }
    }
}

#[component]
fn NotifyCheckboxes() -> Element {
    rsx! {
        div { class: "flex flex-col gap-3",
            Label {
                Checkbox { default_checked: true }
                "Notify assignees"
            }
            Label {
                Checkbox {}
                "Notify watchers"
            }
        }
    }
}

#[component]
fn PrioritySelect() -> Element {
    rsx! {
        Select { items: priority_labels(), default_value: "medium",
            SelectTrigger { "aria-label": "Priority", class: "w-40",
                SelectValue { placeholder: "Pick a priority" }
            }
            SelectContent {
                for priority in PRIORITIES {
                    SelectItem { value: priority.value, {priority.label} }
                }
            }
        }
    }
}

#[component]
fn DigestRadios() -> Element {
    rsx! {
        RadioGroup { default_value: "weekly", "aria-label": "Digest frequency",
            Label {
                RadioGroupItem { value: "daily" }
                "Daily digest"
            }
            Label {
                RadioGroupItem { value: "weekly" }
                "Weekly digest"
            }
        }
    }
}

/// One primitive on its stage, with what moves in it.
#[component]
fn Cell(name: &'static str, motion: &'static str, children: Element) -> Element {
    rsx! {
        li { class: "flex flex-col gap-3",
            div { class: "bg-foreground/[0.025] flex h-44 items-center justify-center rounded-2xl px-4",
                {children}
            }
            div { class: "flex flex-col gap-0.5 px-1",
                p { class: "text-[13px] font-medium", "{name}" }
                p { class: "text-muted-foreground text-xs", "{motion}" }
            }
        }
    }
}

#[component]
pub fn PrimitivesShowcase() -> Element {
    rsx! {
        ul { class: "grid gap-x-4 gap-y-8 sm:grid-cols-2 lg:grid-cols-4",
            Cell { name: "Button", motion: "Gives on press, then its label morphs", MorphingSave {} }
            Cell { name: "Dialog", motion: "Resizes to the content of each step", InviteDialog {} }
            Cell { name: "Tabs", motion: "The thumb travels to the new choice", PeriodTabs {} }
            Cell { name: "Slider", motion: "A bubble follows the thumb while it moves", VolumeSlider {} }
            Cell { name: "Switch", motion: "The thumb slides to its new side", DigestSwitch {} }
            Cell { name: "Checkbox", motion: "The mark swaps in when checked", NotifyCheckboxes {} }
            Cell { name: "Select", motion: "The list grows from its trigger", PrioritySelect {} }
            Cell { name: "Radio group", motion: "The dot swaps in when picked", DigestRadios {} }
        }
    }
}
