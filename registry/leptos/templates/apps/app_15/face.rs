use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::ui::avatar::Avatar;

use super::model::Status;

const DOT: &str = "ring-card absolute right-0 bottom-0 size-2.5 rounded-full ring-2 transition-colors duration-200";

#[component]
pub fn Face(
    name: &'static str,
    #[prop(into)] status: Signal<Status>,
    #[prop(default = "size-8")] class: &'static str,
) -> impl IntoView {
    view! {
        <span class="relative inline-flex shrink-0">
            <Avatar seed=name class=class />
            <span class=move || cn(&[DOT, status.get().dot()])></span>
        </span>
    }
}
