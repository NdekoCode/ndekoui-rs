//! The dialog's demo, as `app/kit/_demos/overlays-live.tsx` draws it in
//! ndekoui.

use leptos::prelude::*;
use ndekoui_leptos::icons::UserRoundPlusIcon;

use crate::components::lib::recipes::ControlSize;
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dialog::{
    Dialog, DialogClose, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
    DialogTrigger,
};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;
use crate::components::ui::switch::Switch;
use crate::components::ui::textarea::Textarea;

/// An invitation to a workspace, with an optional personal note.
#[component]
pub fn DialogDemo() -> impl IntoView {
    let has_note = RwSignal::new(false);
    let trigger_class = button_variants(ButtonVariant::Outline, ButtonSize::Default);
    let cancel_variant = button_variants(ButtonVariant::Outline, ButtonSize::Lg);
    let cancel_class = Signal::stored(cancel_variant);
    let send_variant = button_variants(ButtonVariant::Default, ButtonSize::Lg);
    let send_class = Signal::stored(send_variant);
    let set_has_note = Callback::new(move |checked: bool| has_note.set(checked));
    view! {
        <Dialog>
            <DialogTrigger class=trigger_class>
                <UserRoundPlusIcon />
                "Invite people"
            </DialogTrigger>
            <DialogContent>
                <DialogHeader>
                    <DialogTitle>"Invite people to Atlas"</DialogTitle>
                    <DialogDescription>
                        "They get an email with a link to join the workspace."
                    </DialogDescription>
                </DialogHeader>
                <Field>
                    <FieldLabel>"Email addresses"</FieldLabel>
                    <Input
                        attr:placeholder="omar@example.com, priya@example.com"
                        size=ControlSize::Lg
                    />
                </Field>
                <Label>
                    <Switch checked=has_note on_checked_change=set_has_note />
                    "Add a personal note"
                </Label>
                <Show when=move || has_note.get()>
                    <Field>
                        <FieldLabel>"Note"</FieldLabel>
                        <Textarea attr:placeholder="The roadmap is in Docs, start there" />
                    </Field>
                </Show>
                <DialogFooter>
                    <DialogClose class=cancel_class>"Cancel"</DialogClose>
                    <DialogClose class=send_class>"Send invites"</DialogClose>
                </DialogFooter>
            </DialogContent>
        </Dialog>
    }
}

/// The demo, for its tile on the kit page.
pub fn render() -> AnyView {
    view! { <DialogDemo /> }.into_any()
}
