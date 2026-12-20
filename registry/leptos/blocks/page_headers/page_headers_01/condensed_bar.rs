use leptos::ev::MouseEvent;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::PencilIcon;

use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::chip::Chip;

const BAR: &str = "bg-background hairline-b border-border absolute inset-x-0 top-0 transition-[translate,opacity] duration-200 ease-(--ease-out-strong)";

const SHOWN: &str = "translate-y-0 opacity-100";

const HIDDEN: &str = "-translate-y-full opacity-0";

fn place_of(is_shown: bool) -> &'static str {
    if is_shown {
        return SHOWN;
    }
    HIDDEN
}

/// `aria-hidden` as React writes it: `"true"` while the bar is away, or no attribute.
fn hidden_of(is_shown: bool) -> Option<&'static str> {
    if is_shown {
        return None;
    }
    Some("true")
}

/// The bar that takes the header's place once the title has scrolled under it: the title, the
/// status, Edit and a line for the tasks done. Away, it leaves the tab order.
#[component]
pub fn CondensedBar(
    #[prop(into)] is_shown: Signal<bool>,
    #[prop(into)] title: Signal<String>,
    #[prop(into)] status_label: Signal<String>,
    #[prop(into)] status_color: Signal<String>,
    progress: f64,
    on_edit: Callback<()>,
) -> impl IntoView {
    let progress_style = format!("transform:scaleX({progress})");
    let bar_class = move || {
        let place = place_of(is_shown.get());
        cn(&[BAR, place])
    };
    let is_away = move || !is_shown.get();
    let hidden = move || hidden_of(is_shown.get());
    let edit = move |_: MouseEvent| on_edit.run(());
    view! {
        <div inert=is_away aria-hidden=hidden class=bar_class>
            <div class="mx-auto flex h-12 max-w-5xl items-center gap-3 px-4 @2xl:px-8">
                <p class="min-w-0 truncate text-sm font-semibold">{move || title.get()}</p>
                <Chip color=status_color>{move || status_label.get()}</Chip>
                <span class="flex-1"></span>
                <Button r#type="button" size=ButtonSize::Sm on_click=edit>
                    <PencilIcon />
                    "Edit"
                </Button>
            </div>
            <span
                aria-hidden="true"
                style=progress_style
                class="bg-primary absolute inset-x-0 bottom-0 h-0.5 origin-left"
            ></span>
        </div>
    }
}
