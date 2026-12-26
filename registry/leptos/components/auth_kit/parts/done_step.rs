use leptos::ev;
use leptos::prelude::*;

use crate::components::ui::auth_card::AuthHead;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

#[component]
pub fn DoneStep(
    #[prop(into)] title: Signal<String>,
    #[prop(into)] action: Signal<String>,
    #[prop(into)] on_action: Callback<()>,
    children: Children,
) -> impl IntoView {
    view! {
        <div role="status">
            <AuthHead mark=|| view! { <StatusOrb tone=StatusOrbTone::Success /> } title=title>
                {children()}
            </AuthHead>
        </div>
        <Button
            r#type="button"
            variant=ButtonVariant::Outline
            size=ButtonSize::Lg
            class="w-full"
            on_click=move |_: ev::MouseEvent| on_action.run(())
        >
            {move || action.get()}
        </Button>
    }
}
