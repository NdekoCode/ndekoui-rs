use std::future::Future;
use std::pin::Pin;

use dioxus::prelude::*;
use wasm_split_helpers::SplitLoaderError;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

pub type Demo = fn() -> Element;

type Loading = Pin<Box<dyn Future<Output = Result<Demo, SplitLoaderError>>>>;

pub type Load = fn() -> Loading;

// NOTE: A page left open while a new version replaces the site asks for parts
// that are gone. Only a reload brings the program that matches the new ones.
fn reload_page() {
    document::eval("window.location.reload();");
}

pub fn lazy_demo(load: Load) -> Element {
    rsx! {
        LazyDemo { load: Callback::new(move |()| load()) }
    }
}

#[component]
fn LoadError() -> Element {
    rsx! {
        div {
            role: "alert",
            class: "text-muted-foreground flex flex-col items-center gap-3 p-4 text-center text-[13px]",
            p { "This part of the page could not load. Check your connection, then try again." }
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Sm,
                onclick: move |_| reload_page(),
                "Try again"
            }
        }
    }
}

#[component]
fn LazyDemo(load: Callback<(), Loading>) -> Element {
    let part = use_resource(move || async move {
        let loaded = load.call(()).await;
        loaded.ok()
    });
    match part() {
        None => rsx! {
            div { aria_busy: "true", "data-part-loading": true }
        },
        Some(Some(demo)) => demo(),
        Some(None) => rsx! {
            LoadError {}
        },
    }
}
