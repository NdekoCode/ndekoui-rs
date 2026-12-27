use leptos::prelude::*;
use ndekoui_leptos::icons::{CheckIcon, UnlinkIcon};

use crate::components::ui::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
};
use crate::components::ui::brand_tile::BrandTile;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::dialog::{
    Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
};

use super::model::{Hub, service_named};

fn allow_label_of(is_working: bool) -> &'static str {
    if is_working {
        return "Connecting";
    }
    "Allow and connect"
}

#[component]
pub fn ConsentDialog(hub: RwSignal<Hub>) -> impl IntoView {
    let is_open = Signal::derive(move || hub.with(|hub| hub.consent.is_some()));
    let is_working = Signal::derive(move || hub.with(|hub| hub.working.is_some()));
    let service = Signal::derive(move || service_named(hub.with(|hub| hub.asked)));
    let brand = Signal::derive(move || service.get().brand);
    let follow_open = move |next: bool| {
        if !next {
            hub.update(Hub::stop_asking);
        }
    };
    let rights = move || {
        let rights = service.get().rights.iter();
        rights
            .map(|right| {
                view! {
                    <li class="flex items-center gap-2 text-[13px]">
                        <CheckIcon class="text-success-foreground size-4 shrink-0" />
                        {*right}
                    </li>
                }
            })
            .collect_view()
    };
    view! {
        <Dialog open=is_open on_open_change=follow_open>
            <DialogContent class="max-w-sm">
                <DialogHeader>
                    <BrandTile brand=brand />
                    <DialogTitle>"Connect " {move || service.get().name}</DialogTitle>
                    <DialogDescription>
                        "Loom will be able to do this, and nothing else."
                    </DialogDescription>
                </DialogHeader>
                <ul class="flex flex-col gap-2">{rights}</ul>
                <DialogFooter>
                    <Button
                        variant=ButtonVariant::Ghost
                        disabled=is_working
                        on_click=move |_| hub.update(Hub::stop_asking)
                    >
                        "Not now"
                    </Button>
                    <Button
                        disabled=is_working
                        attr:aria-busy=move || is_working.get().to_string()
                        on_click=move |_| hub.update(Hub::allow)
                    >
                        {move || allow_label_of(is_working.get())}
                    </Button>
                </DialogFooter>
            </DialogContent>
        </Dialog>
    }
}

#[component]
pub fn DisconnectDialog(hub: RwSignal<Hub>) -> impl IntoView {
    let is_open = Signal::derive(move || hub.with(|hub| hub.leaving.is_some()));
    let name = move || hub.with(|hub| hub.asked);
    let follow_open = move |next: bool| {
        if !next {
            hub.update(|hub| hub.leaving = None);
        }
    };
    view! {
        <AlertDialog open=is_open on_open_change=follow_open>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>"Disconnect " {name}</AlertDialogTitle>
                    <AlertDialogDescription>
                        "Links already in your tasks stay, but they stop updating for everyone."
                    </AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>"Stay connected"</AlertDialogCancel>
                    <AlertDialogAction
                        variant=ButtonVariant::Destructive
                        on_click=move |_| hub.update(Hub::disconnect)
                    >
                        <UnlinkIcon />
                        "Disconnect"
                    </AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
