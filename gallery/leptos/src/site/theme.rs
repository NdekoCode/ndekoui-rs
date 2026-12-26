use std::time::Duration;

use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{Document, Element, HtmlElement, StorageEvent};

const STORAGE_KEY: &str = "theme";

const DARK_QUERY: &str = "(prefers-color-scheme: dark)";

const NO_TRANSITIONS: &str = "*,*::before,*::after{-webkit-transition:none!important;-moz-transition:none!important;-o-transition:none!important;-ms-transition:none!important;transition:none!important}";

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Theme {
    Light,
    Dark,
}

impl Theme {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }

    pub fn opposite(self) -> Self {
        match self {
            Self::Light => Self::Dark,
            Self::Dark => Self::Light,
        }
    }

    fn from_name(name: &str) -> Option<Self> {
        match name {
            "light" => Some(Self::Light),
            "dark" => Some(Self::Dark),
            _ => None,
        }
    }
}

fn stored_theme() -> Option<Theme> {
    let storage = window().local_storage().ok().flatten()?;
    let stored = storage.get_item(STORAGE_KEY).ok().flatten()?;
    Theme::from_name(&stored)
}

fn store_theme(theme: Theme) {
    let storage = window().local_storage().ok().flatten();
    let Some(storage) = storage else {
        return;
    };
    let _ = storage.set_item(STORAGE_KEY, theme.as_str());
}

fn system_theme() -> Theme {
    let query = window().match_media(DARK_QUERY).ok().flatten();
    let prefers_dark = query.is_some_and(|query| query.matches());
    if prefers_dark {
        return Theme::Dark;
    }
    Theme::Light
}

fn resolved_theme() -> Theme {
    stored_theme().unwrap_or_else(system_theme)
}

fn has_dark_class(root: &Element) -> bool {
    let classes = root.class_list();
    classes.contains("dark")
}

fn theme_on_page() -> Theme {
    let root = document().document_element();
    let is_dark = root.as_ref().is_some_and(has_dark_class);
    if is_dark {
        return Theme::Dark;
    }
    Theme::Light
}

fn pause_transitions(document: &Document) -> Option<Element> {
    let style = document.create_element("style").ok()?;
    style.set_text_content(Some(NO_TRANSITIONS));
    let head = document.head()?;
    head.append_child(&style).ok()?;
    Some(style)
}

fn resume_transitions(style: Element) {
    let body = document().body();
    if let Some(body) = body {
        let computed = window().get_computed_style(&body).ok().flatten();
        if let Some(computed) = computed {
            let _ = computed.get_property_value("opacity");
        }
    }
    let give_back = move || style.remove();
    set_timeout(give_back, Duration::from_millis(1));
}

pub fn apply_theme(theme: Theme) {
    let document = document();
    let Some(root) = document.document_element() else {
        return;
    };
    let pause = pause_transitions(&document);
    let classes = root.class_list();
    let _ = classes.remove_2("light", "dark");
    let _ = classes.add_1(theme.as_str());
    let root_style = root.unchecked_ref::<HtmlElement>().style();
    let _ = root_style.set_property("color-scheme", theme.as_str());
    if let Some(pause) = pause {
        resume_transitions(pause);
    }
}

pub fn choose_theme(page_theme: RwSignal<Theme>, theme: Theme) {
    store_theme(theme);
    apply_theme(theme);
    page_theme.set(theme);
}

fn follow_system(page_theme: RwSignal<Theme>) {
    let query = window().match_media(DARK_QUERY).ok().flatten();
    let Some(query) = query else {
        return;
    };
    let on_change = Closure::<dyn Fn()>::new(move || {
        let has_choice = stored_theme().is_some();
        if has_choice {
            return;
        }
        let theme = system_theme();
        apply_theme(theme);
        page_theme.set(theme);
    });
    let listener = on_change.as_ref().unchecked_ref();
    let _ = query.add_event_listener_with_callback("change", listener);
    on_change.forget();
}

fn follow_other_tabs(page_theme: RwSignal<Theme>) {
    let on_storage = move |event: web_sys::Event| {
        let Some(event) = event.dyn_ref::<StorageEvent>() else {
            return;
        };
        let key = event.key();
        let is_theme = key.as_deref() == Some(STORAGE_KEY);
        if !is_theme {
            return;
        }
        let theme = resolved_theme();
        apply_theme(theme);
        page_theme.set(theme);
    };
    let _listener = window_event_listener_untyped("storage", on_storage);
}

pub fn provide_theme() {
    let page_theme = RwSignal::new(theme_on_page());
    provide_context(page_theme);
    follow_system(page_theme);
    follow_other_tabs(page_theme);
}

pub fn use_theme() -> RwSignal<Theme> {
    expect_context::<RwSignal<Theme>>()
}
