use std::future::Future;
use std::pin::Pin;

use leptos::prelude::*;
use leptos::task::spawn_local;
use wasm_split_helpers::SplitLoaderError;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

pub type Demo = fn() -> AnyView;

type Loading = Pin<Box<dyn Future<Output = Result<Demo, SplitLoaderError>>>>;

pub type Load = fn() -> Loading;

#[derive(Clone, Copy)]
enum Shown {
    Waiting,
    Ready(Demo),
    Failed,
}

// NOTE: A page left open while a new version replaces the site asks for parts
// that are gone. Only a reload brings the program that matches the new ones.
fn reload_page() {
    let _ = window().location().reload();
}

#[component]
fn LoadError() -> impl IntoView {
    view! {
        <div
            role="alert"
            class="text-muted-foreground flex flex-col items-center gap-3 p-4 text-center text-[13px]"
        >
            <p>"This part of the page could not load. Check your connection, then try again."</p>
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Sm
                on_click=move |_| reload_page()
            >
                "Try again"
            </Button>
        </div>
    }
}

pub fn lazy_demo(load: Load) -> AnyView {
    let shown = RwSignal::new(Shown::Waiting);
    spawn_local(async move {
        let loaded = load().await;
        let next = loaded.map_or(Shown::Failed, Shown::Ready);
        shown.try_set(next);
    });
    let content = move || match shown.get() {
        Shown::Waiting => view! { <div aria-busy="true" data-part-loading></div> }.into_any(),
        Shown::Ready(demo) => demo(),
        Shown::Failed => view! { <LoadError /> }.into_any(),
    };
    content.into_any()
}
