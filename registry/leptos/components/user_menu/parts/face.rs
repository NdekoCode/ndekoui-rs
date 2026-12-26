use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::toast::{self, ToastOptions};

use crate::components::ui::avatar::Avatar;

const STAGE: &str = "bg-card hairline-ring ring-border w-full min-w-0 max-w-64 rounded-xl p-1.5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

pub const FACE_TRIGGER: &str = "hover:bg-foreground/5 data-popup-open:bg-foreground/5 focus-visible:ring-ring/25 flex h-11 w-full min-w-0 items-center gap-2.5 rounded-md px-1.5 text-left outline-none transition-colors duration-150 focus-visible:ring-[3px]";

pub const FACE_CHEVRON: &str = "text-muted-foreground size-3.5 shrink-0";

pub fn notice(text: &'static str) -> impl Fn(ev::MouseEvent) + Copy + Send + Sync + 'static {
    move |_| {
        toast::message(text, ToastOptions::new());
    }
}

#[component]
pub fn FaceStage(children: Children) -> impl IntoView {
    view! { <div class=STAGE>{children()}</div> }
}

#[component]
pub fn Face(
    #[prop(into)] name: Signal<String>,
    #[prop(into)] hint: Signal<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let mark = children.map(|children| children());
    view! {
        <span class="relative flex shrink-0">
            <Avatar class="size-7" seed=name />
            {mark}
        </span>
        <span class="flex min-w-0 flex-1 flex-col">
            <span class="truncate text-[13px] font-medium">{move || name.get()}</span>
            <span class="text-muted-foreground truncate text-xs">{move || hint.get()}</span>
        </span>
    }
}
