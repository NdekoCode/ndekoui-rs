use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ArrowLeftRightIcon, CheckIcon, Trash2Icon};

use crate::components::ui::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::dialog::{
    Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
};
use crate::components::ui::input::Input;

use super::CARD;
use super::model::{Danger, HEIRS, Organization};

const ROW: &str =
    "flex flex-col items-start gap-3 @lg:flex-row @lg:items-center @lg:justify-between";

const HEIR: &str = "focus-visible:ring-ring/25 flex cursor-pointer items-center gap-3 rounded-lg p-2.5 text-left outline-none transition-colors duration-150 focus-visible:ring-[3px]";

fn heir_look_of(is_chosen: bool) -> &'static str {
    if is_chosen {
        return "bg-primary/10";
    }
    "bg-foreground/[0.03] hover:bg-foreground/[0.06]"
}

#[component]
fn HeirRow(
    name: &'static str,
    hint: &'static str,
    organization: RwSignal<Organization>,
) -> impl IntoView {
    let is_chosen = Memo::new(move |_| organization.with(|it| it.heir == Some(name)));
    view! {
        <button
            type="button"
            aria-pressed=move || is_chosen.get().to_string()
            on:click=move |_| organization.update(|it| it.heir = Some(name))
            class=move || cn(&[HEIR, heir_look_of(is_chosen.get())])
        >
            <Avatar seed=name class="size-8" />
            <span class="min-w-0 flex-1">
                <span class="block truncate text-[13px] font-medium">{name}</span>
                <span class="text-muted-foreground block text-xs">{hint}</span>
            </span>
            <Show when=move || is_chosen.get()>
                <CheckIcon class="text-primary-ink size-4" />
            </Show>
        </button>
    }
}

#[component]
fn TransferDialog(organization: RwSignal<Organization>) -> impl IntoView {
    let is_open = Signal::derive(move || organization.with(|it| it.is_asking(Danger::Transfer)));
    let has_no_heir = Signal::derive(move || organization.with(|it| it.heir.is_none()));
    let follow_open = move |next: bool| {
        if !next {
            organization.update(Organization::stop_asking);
        }
    };
    let heirs = move || {
        HEIRS
            .into_iter()
            .map(|(name, hint)| {
                view! { <HeirRow name=name hint=hint organization=organization /> }
            })
            .collect_view()
    };
    view! {
        <Dialog open=is_open on_open_change=follow_open>
            <DialogContent class="max-w-sm">
                <DialogHeader>
                    <DialogTitle>"Choose the next owner"</DialogTitle>
                    <DialogDescription>
                        "You stay in the organization as an admin."
                    </DialogDescription>
                </DialogHeader>
                <div role="group" aria-label="Admins" class="flex flex-col gap-1.5">
                    {heirs()}
                </div>
                <DialogFooter>
                    <Button
                        variant=ButtonVariant::Ghost
                        on_click=move |_| organization.update(Organization::stop_asking)
                    >
                        "Cancel"
                    </Button>
                    <Button
                        disabled=has_no_heir
                        on_click=move |_| organization.update(Organization::transfer)
                    >
                        "Transfer ownership"
                    </Button>
                </DialogFooter>
            </DialogContent>
        </Dialog>
    }
}

#[component]
fn DeleteDialog(organization: RwSignal<Organization>) -> impl IntoView {
    let is_open = Signal::derive(move || organization.with(|it| it.is_asking(Danger::Delete)));
    let name = Signal::derive(move || organization.with(Organization::name));
    let typed = Signal::derive(move || organization.with(|it| it.typed.clone()));
    let is_locked = Signal::derive(move || !organization.with(Organization::can_delete));
    let follow_open = move |next: bool| {
        if !next {
            organization.update(Organization::stop_asking);
        }
    };
    view! {
        <AlertDialog open=is_open on_open_change=follow_open>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>"Delete " {move || name.get()}</AlertDialogTitle>
                    <AlertDialogDescription>
                        "Everyone loses access in 14 days. Until then you can change your mind. Type "
                        {move || name.get()} " to go on."
                    </AlertDialogDescription>
                </AlertDialogHeader>
                <Input
                    attr:aria-label="Type the name of the organization"
                    attr:placeholder=move || name.get()
                    attr:autocomplete="off"
                    value=typed
                    on_value_change=move |text: String| organization.update(|it| it.typed = text)
                />
                <AlertDialogFooter>
                    <AlertDialogCancel>"Keep it"</AlertDialogCancel>
                    <AlertDialogAction
                        variant=ButtonVariant::Destructive
                        disabled=is_locked
                        on_click=move |_| organization.update(Organization::delete)
                    >
                        <Trash2Icon />
                        "Delete organization"
                    </AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}

#[component]
pub fn DangerZone(organization: RwSignal<Organization>) -> impl IntoView {
    let is_deleting = Signal::derive(move || organization.with(|it| it.is_deleting));
    view! {
        <section class=cn(&[CARD, "flex flex-col gap-6 p-5"])>
            <h2 class="text-sm font-medium">"Hard to undo"</h2>
            <div class=ROW>
                <div class="min-w-0">
                    <p class="text-[13px] font-medium">"Give the organization to someone else"</p>
                    <p class="text-muted-foreground text-xs">
                        "Only an admin can become the owner."
                    </p>
                </div>
                <Button
                    variant=ButtonVariant::Outline
                    class="shrink-0"
                    disabled=is_deleting
                    on_click=move |_| organization.update(|it| it.ask(Danger::Transfer))
                >
                    <ArrowLeftRightIcon />
                    "Transfer ownership"
                </Button>
            </div>
            <div class=ROW>
                <div class="min-w-0">
                    <p class="text-[13px] font-medium">"Delete the organization"</p>
                    <p class="text-muted-foreground text-xs">
                        "Projects, files and members go away after 14 days."
                    </p>
                </div>
                <Button
                    variant=ButtonVariant::Outline
                    class="text-destructive-ink shrink-0"
                    disabled=is_deleting
                    on_click=move |_| organization.update(|it| it.ask(Danger::Delete))
                >
                    <Trash2Icon />
                    "Delete organization"
                </Button>
            </div>
            <TransferDialog organization=organization />
            <DeleteDialog organization=organization />
        </section>
    }
}
