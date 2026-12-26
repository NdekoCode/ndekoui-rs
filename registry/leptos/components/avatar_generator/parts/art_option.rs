use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::ui::avatar_art::{ArtOptions, AvatarArt};

pub const CARD: &str =
    "bg-card hairline-ring ring-border rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

pub const ENTER: &str = "transition-[opacity,scale] duration-200 ease-(--ease-out-strong) starting:scale-95 starting:opacity-0 motion-reduce:transition-opacity motion-reduce:starting:scale-100";

const OPTION: &str = "group focus-visible:ring-ring/30 flex cursor-pointer flex-col items-center gap-1.5 rounded-lg p-1.5 text-xs outline-none transition-[background-color,scale] duration-150 hover:bg-foreground/[0.04] focus-visible:ring-[3px] active:scale-[0.97] aria-pressed:bg-primary/10 aria-pressed:text-primary-ink motion-reduce:active:scale-100";

#[component]
pub fn ArtOption(
    #[prop(into)] options: Signal<ArtOptions>,
    #[prop(into)] label: String,
    #[prop(into)] is_selected: Signal<bool>,
    #[prop(into)] on_pick: Callback<()>,
    #[prop(default = true)] shows_label: bool,
    #[prop(into, optional)] class: Option<String>,
) -> impl IntoView {
    let caller_classes = class.unwrap_or_default();
    let shown_label = shows_label.then(|| label.clone());
    let label_view =
        shown_label.map(|label| view! { <span class="max-w-full truncate">{label}</span> });
    view! {
        <button
            type="button"
            aria-pressed=move || is_selected.get().to_string()
            aria-label=label
            class=OPTION
            on:click=move |_| on_pick.run(())
        >
            <AvatarArt options=options class=cn(&["size-12", &caller_classes]) />
            {label_view}
        </button>
    }
}
