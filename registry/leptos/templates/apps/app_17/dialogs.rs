use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::UndoIcon;

use crate::components::ui::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
};
use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::dialog::{
    Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::segments::{Segment, Segments};

use super::data::REASONS;
use super::model::Console;
use super::money::money_of;

fn reason_segments() -> Vec<Segment> {
    let reasons = REASONS.into_iter();
    reasons.map(|reason| Segment::new(reason, reason)).collect()
}

#[component]
pub fn RefundDialog(desk: RwSignal<Console>) -> impl IntoView {
    let payment = Memo::new(move |_| desk.with(Console::current));
    let who = move || payment.with(|payment| payment.as_ref().map_or("", |payment| payment.who));
    let left = move || {
        let left = payment.with(|payment| payment.as_ref().map_or(0, |payment| payment.left()));
        money_of(left)
    };
    let is_open = Signal::derive(move || desk.with(|desk| desk.is_refunding));
    let amount = Signal::derive(move || desk.with(|desk| desk.amount.clone()));
    let error = Signal::derive(move || desk.with(|desk| desk.error.clone()));
    let has_error = Signal::derive(move || error.get().is_some());
    let reason = Signal::derive(move || desk.with(|desk| desk.reason.clone()));
    let send = move |event: ev::SubmitEvent| {
        event.prevent_default();
        desk.update(Console::refund);
    };
    view! {
        <Dialog
            open=is_open
            on_open_change=move |next: bool| desk.update(|desk| desk.is_refunding = next)
        >
            <DialogContent class="max-w-sm">
                <form novalidate=true on:submit=send class="flex flex-col gap-5">
                    <DialogHeader>
                        <DialogTitle>"Refund " {who}</DialogTitle>
                        <DialogDescription>
                            "Up to " {left} " can go back, on the card they paid with."
                        </DialogDescription>
                    </DialogHeader>
                    <Field invalid=has_error class="gap-0">
                        <FieldLabel class="mb-1.5">"Amount in dollars"</FieldLabel>
                        <Input
                            attr:inputmode="decimal"
                            attr:autocomplete="off"
                            value=amount
                            on_value_change=move |text: String| {
                                desk.update(|desk| desk.change_amount(text));
                            }
                            class="tabular-nums"
                        />
                        <ErrorPresence error=error />
                    </Field>
                    <div class="flex flex-col items-start gap-1.5">
                        <span class="text-[13px] font-medium">"Reason"</span>
                        <Segments
                            label="Reason"
                            value=reason
                            segments=reason_segments()
                            on_value_change=move |reason: String| {
                                desk.update(|desk| desk.reason = reason);
                            }
                        />
                    </div>
                    <DialogFooter>
                        <Button
                            variant=ButtonVariant::Outline
                            on_click=move |_| desk.update(|desk| desk.is_refunding = false)
                        >
                            "Keep the payment"
                        </Button>
                        <Button r#type="submit" variant=ButtonVariant::Destructive>
                            <UndoIcon />
                            "Refund"
                        </Button>
                    </DialogFooter>
                </form>
            </DialogContent>
        </Dialog>
    }
}

#[component]
pub fn AcceptDialog(desk: RwSignal<Console>) -> impl IntoView {
    let is_open = Signal::derive(move || desk.with(|desk| desk.is_accepting));
    view! {
        <AlertDialog
            open=is_open
            on_open_change=move |next: bool| desk.update(|desk| desk.is_accepting = next)
        >
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>"Accept this dispute"</AlertDialogTitle>
                    <AlertDialogDescription>
                        "The customer gets the whole amount back, and you can no longer send documents."
                    </AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>"Keep it open"</AlertDialogCancel>
                    <AlertDialogAction
                        variant=ButtonVariant::Destructive
                        on_click=move |_| desk.update(Console::accept_dispute)
                    >
                        <UndoIcon />
                        "Accept and refund"
                    </AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}

#[component]
pub fn PayoutDialog(desk: RwSignal<Console>) -> impl IntoView {
    let is_open = Signal::derive(move || desk.with(|desk| desk.is_paying_out));
    let available = move || desk.with(|desk| money_of(desk.available));
    view! {
        <AlertDialog
            open=is_open
            on_open_change=move |next: bool| desk.update(|desk| desk.is_paying_out = next)
        >
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>"Pay out to account ending 0618"</AlertDialogTitle>
                    <AlertDialogDescription>
                        "The whole balance leaves now and arrives Thursday. Refunds wait until new payments come in."
                    </AlertDialogDescription>
                </AlertDialogHeader>
                <p class="text-2xl font-semibold tabular-nums">{available}</p>
                <AlertDialogFooter>
                    <AlertDialogCancel>"Not now"</AlertDialogCancel>
                    <AlertDialogAction on_click=move |_| desk.update(Console::pay_out)>
                        "Pay out"
                    </AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
