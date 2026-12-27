use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::IconProps;

use super::glyphs::icon_of;
use super::model::Category;

pub const CARD: &str =
    "bg-card hairline-ring ring-border rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const FILL: &str = "block h-full origin-left rounded-full transition-transform duration-300 ease-(--ease-out-strong) motion-reduce:transition-none rtl:origin-right";

fn fill_look_of(is_over: bool) -> &'static str {
    if is_over {
        return "bg-destructive";
    }
    "bg-foreground/70"
}

fn fill_style_of(share: f64) -> String {
    format!("transform:scaleX({share:.3})")
}

#[component]
pub fn Meter(share: f64, #[prop(optional)] is_over: bool) -> impl IntoView {
    view! {
        <div aria-hidden="true" class="bg-foreground/10 h-1.5 overflow-hidden rounded-full">
            <span class=cn(&[FILL, fill_look_of(is_over)]) style=fill_style_of(share)></span>
        </div>
    }
}

#[component]
pub fn CategoryTile(category: Category) -> impl IntoView {
    view! {
        <span
            aria-hidden="true"
            class="keycap-3d text-muted-foreground flex size-8 shrink-0 items-center justify-center rounded-lg [&>svg]:size-4"
        >
            {icon_of(category)(IconProps::builder().build())}
        </span>
    }
}

#[component]
pub fn PageTitle(
    #[prop(into)] title: Signal<String>,
    #[prop(into)] line: Signal<String>,
) -> impl IntoView {
    view! {
        <div class="flex min-w-0 flex-col gap-1">
            <h1 class="text-lg font-semibold text-balance">{move || title.get()}</h1>
            <p class="text-muted-foreground text-[13px] tabular-nums">{move || line.get()}</p>
        </div>
    }
}
