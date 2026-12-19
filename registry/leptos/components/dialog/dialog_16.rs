use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::WalletIcon;
use ndekoui_leptos::payment_inputs::use_payment_inputs;
use ndekoui_leptos::use_id;

use super::parts::card_mark::CardMark;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::dialog::{
    Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle, DialogTrigger,
};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;

const ICON_TILE: &str =
    "keycap-3d text-muted-foreground flex size-10 shrink-0 items-center justify-center rounded-lg";

/// Card number, expiry and CVC that format as you type.
#[component]
pub fn Dialog16() -> impl IntoView {
    let id = use_id();
    let name_id = format!("{id}-name");
    let number_id = format!("{id}-number");
    let expiry_id = format!("{id}-expiry");
    let cvc_id = format!("{id}-cvc");
    let default_id = format!("{id}-default");
    let payment = use_payment_inputs();
    let card_type = Signal::derive(move || payment.card_type());
    let class = cn(&[&button_variants(
        ButtonVariant::Outline,
        ButtonSize::Default,
    )]);
    view! {
        <Dialog>
            <DialogTrigger class=class>"Update card"</DialogTrigger>
            <DialogContent class="max-w-md">
                <div class="flex flex-col gap-4">
                    <span aria-hidden="true" class=ICON_TILE>
                        <WalletIcon class="size-5" />
                    </span>
                    <DialogHeader>
                        <DialogTitle>"Update your card"</DialogTitle>
                        <DialogDescription>
                            "The new card replaces the Visa ending in 4242 for the next invoices."
                        </DialogDescription>
                    </DialogHeader>
                </div>
                <form class="flex flex-col gap-5">
                    <div class="flex flex-col gap-4">
                        <div class="grid gap-2">
                            <Label attr:r#for=name_id.clone()>"Name on card"</Label>
                            <Input
                                id=name_id.clone()
                                attr:autocomplete="cc-name"
                                attr:placeholder="Amara Okafor"
                                attr:required=true
                            />
                        </div>
                        <div class="grid gap-2">
                            <Label attr:r#for=number_id.clone()>"Card number"</Label>
                            <div class="relative">
                                <Input
                                    {..payment.card_number_props()}
                                    id=number_id.clone()
                                    class="peer pe-9 [direction:inherit]"
                                />
                                <CardMark card_type=card_type />
                            </div>
                        </div>
                        <div class="flex gap-4">
                            <div class="grid flex-1 gap-2">
                                <Label attr:r#for=expiry_id.clone()>"Expiry date"</Label>
                                <Input
                                    {..payment.expiry_date_props()}
                                    id=expiry_id.clone()
                                    class="[direction:inherit]"
                                />
                            </div>
                            <div class="grid flex-1 gap-2">
                                <Label attr:r#for=cvc_id.clone()>"CVC"</Label>
                                <Input
                                    {..payment.cvc_props()}
                                    id=cvc_id.clone()
                                    class="[direction:inherit]"
                                />
                            </div>
                        </div>
                    </div>
                    <div class="flex items-center gap-2">
                        <Checkbox id=default_id.clone() />
                        <Label
                            attr:r#for=default_id.clone()
                            class="text-muted-foreground font-normal"
                        >
                            "Use it as the default payment method"
                        </Label>
                    </div>
                    <Button r#type="button" size=ButtonSize::Lg class="w-full">"Update card"</Button>
                </form>
            </DialogContent>
        </Dialog>
    }
}
