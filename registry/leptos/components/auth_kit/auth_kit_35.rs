use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
    CircleCheckIcon, CreditCardIcon, FolderIcon, Icon, KeyIcon, TriangleAlertIcon, UsersIcon,
};
use ndekoui_leptos::toast::{self, ToastOptions};

use crate::components::auth_kit::parts::account_kit::{
    AccountPanel, ENTER, ICON_TILE, PANEL_FOOT, RowText, glyph,
};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

const DELETE_MS: u64 = 1200;

const PHRASE: &str = "delete my account";

const HEIRS: [&str; 3] = ["Oskar Lindqvist-Moreau", "Priya Sandhill", "Tomas Reyle"];

#[derive(Clone, Copy)]
struct Loss {
    icon: Icon,
    title: &'static str,
    line: &'static str,
}

const LOSSES: [Loss; 3] = [
    Loss {
        icon: FolderIcon,
        title: "12 private projects",
        line: "Shared projects stay with their organisation",
    },
    Loss {
        icon: KeyIcon,
        title: "3 passkeys and 2 API keys",
        line: "Anything that uses these keys stops working",
    },
    Loss {
        icon: CreditCardIcon,
        title: "Your personal plan",
        line: "It ends today and nothing more is charged",
    },
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Editing,
    Deleting,
    Scheduled,
}

fn is_confirmed(typed: &str) -> bool {
    typed.trim().eq_ignore_ascii_case(PHRASE)
}

fn heir_items() -> Vec<ItemLabel> {
    HEIRS
        .iter()
        .map(|name| ItemLabel::new(*name, *name))
        .collect()
}

fn morph_of(phase: Phase) -> MorphState {
    if phase == Phase::Deleting {
        return MorphState::Busy;
    }
    MorphState::Idle
}

fn delete_labels() -> MorphLabels {
    MorphLabels::new("Delete account", "Deleting", "Deleted")
}

fn hint_of(heir: Option<&str>, is_typed: bool) -> &'static str {
    if heir.is_none() {
        return "Hand over Fernhollow first";
    }
    if !is_typed {
        return "Type the phrase to go on";
    }
    "You can change your mind for 14 days"
}

#[component]
fn OwnershipBlock(heir: RwSignal<Option<String>>) -> impl IntoView {
    let picked = RwSignal::new(None::<String>);
    let picked_value = Signal::derive(move || Some(picked.get()));
    let is_unpicked = Signal::derive(move || picked.with(Option::is_none));
    let has_heir = move || heir.with(Option::is_some);
    let transfer = move |_: ev::MouseEvent| {
        let chosen = picked.get_untracked();
        if chosen.is_some() {
            heir.set(chosen);
        }
    };
    let pick = move |name: Option<String>| picked.set(name);
    let options = move || {
        let options = HEIRS
            .iter()
            .map(|name| view! { <SelectItem value=*name>{*name}</SelectItem> });
        options.collect_view()
    };
    let question = move || {
        view! {
            <div class="bg-warning/10 mx-4 flex flex-col gap-3 rounded-lg p-3 sm:mx-5">
                <p class="text-warning-foreground flex items-start gap-2 text-pretty">
                    <TriangleAlertIcon class="mt-px size-4 shrink-0" />
                    "You are the only owner of Fernhollow. Choose who takes over its 14 members."
                </p>
                <div class="flex flex-wrap gap-2">
                    <div class="min-w-0 flex-1 basis-48">
                        <Select items=heir_items() value=picked_value on_value_change=pick>
                            <SelectTrigger attr:aria-label="New owner" class="data-placeholder:text-muted-foreground w-full">
                                <SelectValue placeholder="New owner" />
                            </SelectTrigger>
                            <SelectContent>{options}</SelectContent>
                        </Select>
                    </div>
                    <Button
                        variant=ButtonVariant::Secondary
                        disabled=is_unpicked
                        on_click=transfer
                    >
                        "Hand over"
                    </Button>
                </div>
            </div>
        }
    };
    view! {
        <Show when=has_heir fallback=question>
            <p
                role="status"
                class=cn(
                    &[
                        "bg-success/10 text-success-foreground mx-4 flex items-center gap-2 rounded-lg p-3 text-pretty sm:mx-5",
                        ENTER,
                    ],
                )
            >
                <CircleCheckIcon class="size-4 shrink-0" />
                {move || heir.get()}
                " now owns Fernhollow"
            </p>
        </Show>
    }
}

#[component]
pub fn AuthKit35() -> impl IntoView {
    let heir = RwSignal::new(None::<String>);
    let typed = RwSignal::new(String::new());
    let phase = RwSignal::new(Phase::Editing);
    let timeouts = use_timeouts();
    let is_typed = Memo::new(move |_| typed.with(|typed| is_confirmed(typed)));
    let has_no_heir = move || heir.with(Option::is_none);
    let hint = move || heir.with(|heir| hint_of(heir.as_deref(), is_typed.get()));
    let is_blocked = Signal::derive(move || has_no_heir() || !is_typed.get());
    let morph = Signal::derive(move || morph_of(phase.get()));
    let is_scheduled = Memo::new(move |_| phase.get() == Phase::Scheduled);
    let delete = move |_: ev::MouseEvent| {
        phase.set(Phase::Deleting);
        timeouts.schedule(move || phase.set(Phase::Scheduled), DELETE_MS);
    };
    let keep = move |_: ev::MouseEvent| {
        typed.set(String::new());
        phase.set(Phase::Editing);
        toast::success("Your account stays", ToastOptions::new());
    };
    let change_typed = move |value: String| typed.set(value);

    let form = move || {
        let losses = LOSSES.iter().map(|loss| {
            view! {
                <li class="flex items-center gap-3">
                    <span class=ICON_TILE>{glyph(loss.icon, "size-4")}</span>
                    <RowText title=loss.title line=loss.line />
                </li>
            }
        });
        view! {
            <AccountPanel
                class="max-w-xl"
                title="Delete your account"
                line="You have 14 days to change your mind, then this is lost"
            >
                <ul class="flex flex-col gap-3 px-4 pt-1 pb-5 sm:px-5">{losses.collect_view()}</ul>
                <OwnershipBlock heir=heir />
                <div class="px-4 py-5 sm:px-5">
                    <Field class="gap-1.5">
                        <FieldLabel>
                            <span class="text-muted-foreground font-normal">
                                "Type "
                                <span class="text-foreground font-medium">{PHRASE}</span>
                                " to confirm"
                            </span>
                        </FieldLabel>
                        <Input
                            attr:autocomplete="off"
                            attr:spellcheck="false"
                            value=typed
                            on_value_change=change_typed
                        />
                    </Field>
                </div>
                <div class=PANEL_FOOT>
                    <span aria-live="polite" class="flex items-center gap-1.5">
                        <Show when=has_no_heir>
                            <UsersIcon class="size-3.5" />
                        </Show>
                        {hint}
                    </span>
                    <MorphButton
                        state=morph
                        labels=delete_labels()
                        variant=ButtonVariant::Destructive
                        disabled=is_blocked
                        on_click=delete
                    />
                </div>
            </AccountPanel>
        }
    };

    view! {
        <Show when=move || is_scheduled.get() fallback=form>
            <AccountPanel
                class="max-w-xl"
                title="Your account will be deleted on 6 January"
                line="Until then nothing is lost. After that, nobody can bring it back."
            >
                <div
                    role="status"
                    class=cn(
                        &[
                            "flex flex-wrap items-center justify-between gap-3 px-4 pt-2 pb-5 sm:px-5",
                            ENTER,
                        ],
                    )
                >
                    <p class="text-muted-foreground max-w-72 text-pretty">
                        "We sent a reminder to ines@fernhollow.example with a link to stop this."
                    </p>
                    <Button on_click=keep>"Keep my account"</Button>
                </div>
            </AccountPanel>
        </Show>
    }
}
