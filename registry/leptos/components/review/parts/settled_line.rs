//! What a card becomes once it is settled: one line that says what
//! happened, and the way back.

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

/// One line that says what happened, with an action to undo it. The action
/// is the focus hand-off stop of the settled card.
#[component]
pub fn SettledLine(
    #[prop(into)] icon: ViewFn,
    action_label: &'static str,
    #[prop(into)] action_icon: ViewFn,
    on_action: Callback<()>,
    /// Shows the action held down, for a demonstration that presses it.
    #[prop(into, optional)]
    is_action_pressed: Signal<bool>,
    #[prop(optional)] class: &'static str,
    children: Children,
) -> impl IntoView {
    let classes = cn(&[
        "flex items-start gap-2.5 py-2.5 ps-3.5 pe-2.5 text-[13px]",
        class,
    ]);
    let action_class = Signal::derive(move || {
        let pressed = pressed_quiet_of(is_action_pressed.get());
        cn(&["text-muted-foreground shrink-0", pressed])
    });
    let act = Callback::new(move |_: ev::MouseEvent| on_action.run(()));
    view! {
        <div class=classes>
            <span class="mt-1 flex shrink-0 items-center">{icon.run()}</span>
            <p class="min-w-0 flex-1 py-1 leading-5">{children()}</p>
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                size=ButtonSize::Sm
                attr:data-hand-off=""
                on_click=act
                class=action_class
            >
                {action_icon.run()}
                {action_label}
            </Button>
        </div>
    }
}
