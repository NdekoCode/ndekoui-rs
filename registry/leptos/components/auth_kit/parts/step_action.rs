use leptos::ev;
use leptos::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

fn variant_of(is_quiet: bool) -> ButtonVariant {
    if is_quiet {
        return ButtonVariant::Ghost;
    }
    ButtonVariant::Outline
}

#[component]
pub fn StepAction(
    #[prop(optional)] is_quiet: bool,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into)] on_action: Callback<()>,
    children: Children,
) -> impl IntoView {
    view! {
        <Button
            r#type="button"
            variant=variant_of(is_quiet)
            size=ButtonSize::Lg
            disabled=disabled
            class="w-full"
            on_click=move |_: ev::MouseEvent| on_action.run(())
        >
            {children()}
        </Button>
    }
}
