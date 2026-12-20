//! Eight primitives to press, slide and open, as
//! `app/_home/primitives-showcase.tsx` draws them. ndekoui's save button
//! morphs with code of its own; the morph button of the registry plays the
//! same swap.

use leptos::prelude::*;
use ndekoui_leptos::icons::UserIcon;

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
fn MorphingSave() -> impl IntoView {
    let state = RwSignal::new(MorphState::Idle);
    let timeouts = use_timeouts();
    let labels = MorphLabels::new("Save changes", "Saving", "Saved");
    let save = move |_| {
        state.set(MorphState::Busy);
        timeouts.schedule(move || state.set(MorphState::Done), SAVE_MS);
        let reset_delay = SAVE_MS + SAVED_HOLD_MS;
        timeouts.schedule(move || state.set(MorphState::Idle), reset_delay);
    };
    view! { <MorphButton state=state labels=labels on_click=save attr:aria-live="polite" /> }
}

fn first_value_of(values: &[f64]) -> f64 {
    values.first().copied().unwrap_or_default()
}

#[component]
fn VolumeSlider() -> impl IntoView {
    let volume = RwSignal::new(vec![40.0]);
    let change_volume = Callback::new(move |next: Vec<f64>| volume.set(next));
    let shown_volume = move || volume.with(|values| first_value_of(values));
    let bubble = Callback::new(move |_: usize| {
        view! { <SliderThumbValue>{shown_volume}</SliderThumbValue> }.into_any()
    });
    view! {
        <Slider
            value=volume
            on_value_change=change_volume
            thumb_labels=vec!["Volume".to_string()]
            class="w-48"
            thumb_content=bubble
        />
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

fn priority_items() -> impl IntoView {
    let items = PRIORITIES.iter().map(|priority| {
        view! { <SelectItem value=priority.value>{priority.label}</SelectItem> }
    });
    items.collect_view()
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

fn role_items() -> impl IntoView {
    let items = INVITE_ROLES.iter().map(|role| {
        view! {
            <Label class="items-start">
                <RadioGroupItem value=role.value />
                <span class="flex flex-col gap-0.5">
                    <span>{role.label}</span>
                    <span class="text-muted-foreground text-xs font-normal">{role.detail}</span>
                </span>
            </Label>
        }
    });
    items.collect_view()
}

#[component]
fn InviteDialog() -> impl IntoView {
    let is_email_step = RwSignal::new(true);
    let trigger_class = button_variants(ButtonVariant::Outline, ButtonSize::Default);
    let send_variant = button_variants(ButtonVariant::Default, ButtonSize::Lg);
    let send_class = Signal::stored(send_variant);
    let reset_on_close = Callback::new(move |is_open: bool| {
        if !is_open {
            is_email_step.set(true);
        }
    });
    let choose_role = Callback::new(move |_| is_email_step.set(false));
    view! {
        <Dialog on_open_change=reset_on_close>
            <DialogTrigger class=trigger_class>
                <UserIcon />
                "Invite people"
            </DialogTrigger>
            <DialogContent>
                <DialogHeader>
                    <DialogTitle>"Invite people"</DialogTitle>
                    <DialogDescription>"The dialog grows to fit each step."</DialogDescription>
                </DialogHeader>
                <Show when=move || is_email_step.get()>
                    <Field>
                        <FieldLabel>"Email"</FieldLabel>
                        <Input attr:placeholder="amara@lumen.example" size=ControlSize::Lg />
                    </Field>
                </Show>
                <Show when=move || !is_email_step.get()>
                    <RadioGroup default_value="member" attr:aria-label="Role">
                        {role_items()}
                    </RadioGroup>
                </Show>
                <DialogFooter>
                    <Show when=move || is_email_step.get()>
                        <Button size=ButtonSize::Lg on_click=choose_role>
                            "Choose a role"
                        </Button>
                    </Show>
                    <Show when=move || !is_email_step.get()>
                        <DialogClose class=send_class>"Send invite"</DialogClose>
                    </Show>
                </DialogFooter>
            </DialogContent>
        </Dialog>
    }
}

#[component]
fn PeriodTabs() -> impl IntoView {
    view! {
        <Tabs default_value="week">
            <TabsList variant=TabsListVariant::Segmented attr:aria-label="Period">
                <TabsTab value="day">"Day"</TabsTab>
                <TabsTab value="week">"Week"</TabsTab>
                <TabsTab value="month">"Month"</TabsTab>
            </TabsList>
        </Tabs>
    }
}

#[component]
fn DigestSwitch() -> impl IntoView {
    view! {
        <Label>
            <Switch default_checked=true />
            "Email digest"
        </Label>
    }
}

#[component]
fn NotifyCheckboxes() -> impl IntoView {
    view! {
        <div class="flex flex-col gap-3">
            <Label>
                <Checkbox default_checked=true />
                "Notify assignees"
            </Label>
            <Label>
                <Checkbox />
                "Notify watchers"
            </Label>
        </div>
    }
}

#[component]
fn PrioritySelect() -> impl IntoView {
    view! {
        <Select items=priority_labels() default_value="medium">
            <SelectTrigger attr:aria-label="Priority" class="w-40">
                <SelectValue placeholder="Pick a priority" />
            </SelectTrigger>
            <SelectContent>{priority_items()}</SelectContent>
        </Select>
    }
}

#[component]
fn DigestRadios() -> impl IntoView {
    view! {
        <RadioGroup default_value="weekly" attr:aria-label="Digest frequency">
            <Label>
                <RadioGroupItem value="daily" />
                "Daily digest"
            </Label>
            <Label>
                <RadioGroupItem value="weekly" />
                "Weekly digest"
            </Label>
        </RadioGroup>
    }
}

/// One primitive on its stage, with what moves in it.
#[component]
fn Cell(name: &'static str, motion: &'static str, children: Children) -> impl IntoView {
    view! {
        <li class="flex flex-col gap-3">
            <div class="bg-foreground/[0.025] flex h-44 items-center justify-center rounded-2xl px-4">
                {children()}
            </div>
            <div class="flex flex-col gap-0.5 px-1">
                <p class="text-[13px] font-medium">{name}</p>
                <p class="text-muted-foreground text-xs">{motion}</p>
            </div>
        </li>
    }
}

#[component]
pub fn PrimitivesShowcase() -> impl IntoView {
    view! {
        <ul class="grid gap-x-4 gap-y-8 sm:grid-cols-2 lg:grid-cols-4">
            <Cell name="Button" motion="Gives on press, then its label morphs">
                <MorphingSave />
            </Cell>
            <Cell name="Dialog" motion="Resizes to the content of each step">
                <InviteDialog />
            </Cell>
            <Cell name="Tabs" motion="The thumb travels to the new choice">
                <PeriodTabs />
            </Cell>
            <Cell name="Slider" motion="A bubble follows the thumb while it moves">
                <VolumeSlider />
            </Cell>
            <Cell name="Switch" motion="The thumb slides to its new side">
                <DigestSwitch />
            </Cell>
            <Cell name="Checkbox" motion="The mark swaps in when checked">
                <NotifyCheckboxes />
            </Cell>
            <Cell name="Select" motion="The list grows from its trigger">
                <PrioritySelect />
            </Cell>
            <Cell name="Radio group" motion="The dot swaps in when picked">
                <DigestRadios />
            </Cell>
        </ul>
    }
}
