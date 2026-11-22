use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::Trash2Icon;
use ndekoui_leptos::use_id;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dialog::{
    Dialog, DialogClose, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
    DialogTrigger,
};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

const PROJECT_NAME: &str = "Atlas Redesign";

/// Deleting a project asks for its name before the button turns on.
#[component]
pub fn Dialog08() -> impl IntoView {
    let typed_name = RwSignal::new("".to_string());
    let id = use_id();
    let is_confirmed = move || typed_name.get() == PROJECT_NAME;
    let class = button_variants(ButtonVariant::Outline, ButtonSize::Default);
    let value = Signal::derive(move || typed_name.get());
    let class_2 = StoredValue::new(cn(&[
        &button_variants(ButtonVariant::Outline, ButtonSize::Lg),
        "flex-1",
    ]));
    let disabled = Signal::derive(move || !is_confirmed());
    let class_3 = StoredValue::new(cn(&[
        &button_variants(ButtonVariant::Destructive, ButtonSize::Lg),
        "flex-1",
    ]));
    let clear_on_open = move |open: bool| {
        if open {
            typed_name.set("".to_string());
        }
    };
    let update_typed_name = move |value: String| typed_name.set(value.clone());
    view! {
        <Dialog on_open_change=clear_on_open>
            <DialogTrigger class=class>"Delete project"</DialogTrigger>
            <DialogContent class="max-w-md">
                <div class="flex flex-col items-center gap-4">
                    <StatusOrb
                        tone=StatusOrbTone::Error
                        glyph=|| view! { <Trash2Icon stroke_width=2.25 /> }
                    />
                    <DialogHeader class="px-8 text-center">
                        <DialogTitle>"Delete " {PROJECT_NAME} "?"</DialogTitle>
                        <DialogDescription>
                            "The project, its 48 tasks and every file attached to them are removed for good. To confirm, type"
                            {" "}
                            <span class="text-foreground font-medium">{PROJECT_NAME}</span>
                            "."
                        </DialogDescription>
                    </DialogHeader>
                </div>
                <div class="grid gap-2">
                    <Label attr:r#for=id.clone()>"Project name"</Label>
                    <Input
                        id=id.clone()
                        attr:autocomplete="off"
                        attr:placeholder=PROJECT_NAME
                        value=value
                        on_value_change=update_typed_name
                    />
                </div>
                <DialogFooter>
                    <DialogClose class=class_2.get_value()>"Cancel"</DialogClose>
                    <DialogClose disabled=disabled class=class_3.get_value()>
                        "Delete project"
                    </DialogClose>
                </DialogFooter>
            </DialogContent>
        </Dialog>
    }
}
