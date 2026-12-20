use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::ui::chat_motion::Swap;
use crate::components::ui::switch::Switch;

use super::comparison::filter_summary_of;

/// The Only differences switch, with a line that says what it hides.
#[component]
pub fn DifferencesSwitch(
    #[prop(into)] is_on: Signal<bool>,
    on_change: Callback<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let summary = Signal::derive(move || filter_summary_of(is_on.get()));
    let classes = move || {
        let given = class.get();
        let caller = given.unwrap_or_default();
        cn(&["flex flex-col gap-1.5", &caller])
    };
    view! {
        <div class=classes>
            <label class="flex w-fit cursor-pointer items-center gap-2.5 text-[13px] font-medium">
                <Switch checked=is_on on_checked_change=on_change />
                "Only differences"
            </label>
            <p class="text-muted-foreground text-xs text-pretty">
                <Swap swap_key=summary>{move || summary.get()}</Swap>
            </p>
        </div>
    }
}
