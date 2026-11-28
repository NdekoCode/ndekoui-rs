use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::closure::Closure;
use leptos::web_sys::{MutationObserver, MutationObserverInit};
use ndekoui_leptos::toast::{
    ToastClassNames, ToastDefaults, ToastIcons, ToastPosition, Toaster as Sonner, ToasterTheme,
};

use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

const TOAST_BUTTON_PRESS: &str =
    "transition-[background-color,scale] duration-150 ease-(--ease-out-strong) active:scale-[0.97]";

const TOAST_CLASS: &str = "surface-raised group/toast flex w-[var(--width)] items-start gap-3 rounded-2xl p-4 text-[13px] text-popover-foreground";

const TITLE_CLASS: &str = "font-medium text-foreground";

const DESCRIPTION_CLASS: &str = "mt-0.5 text-[13px] text-muted-foreground";

const CONTENT_CLASS: &str = "flex min-w-0 flex-1 flex-col";

const ICON_CLASS: &str = "flex shrink-0 [&>*]:shrink-0";

const ACTION_BUTTON_CLASS: &str = "ms-auto inline-flex h-7 shrink-0 cursor-pointer items-center rounded-full bg-primary px-3 text-xs font-medium text-primary-foreground shadow-[0_1px_2px_rgb(0_0_0/0.14),inset_0_1px_0_rgb(255_255_255/0.12)] outline-none hover:bg-primary/90 focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2";

const CANCEL_BUTTON_CLASS: &str = "inline-flex h-7 shrink-0 cursor-pointer items-center rounded-full bg-card px-3 text-xs font-medium text-foreground hairline-ring ring-foreground/12 outline-none hover:bg-foreground/[0.03]";

const CLOSE_BUTTON_CLASS: &str = "absolute -top-1.5 -left-1.5 flex size-5 items-center justify-center rounded-full bg-popover text-muted-foreground hairline-ring ring-border hover:text-foreground";

const TOAST_WIDTH: &str = "--width:22rem";

fn toast_class_names() -> ToastClassNames {
    ToastClassNames {
        toast: Some(TOAST_CLASS.into()),
        title: Some(TITLE_CLASS.into()),
        description: Some(DESCRIPTION_CLASS.into()),
        content: Some(CONTENT_CLASS.into()),
        icon: Some(ICON_CLASS.into()),
        action_button: Some(format!("{ACTION_BUTTON_CLASS} {TOAST_BUTTON_PRESS}")),
        cancel_button: Some(format!("{CANCEL_BUTTON_CLASS} {TOAST_BUTTON_PRESS}")),
        close_button: Some(CLOSE_BUTTON_CLASS.into()),
        ..ToastClassNames::default()
    }
}

fn orb(tone: StatusOrbTone) -> Option<ViewFn> {
    let view = ViewFn::from(move || view! { <StatusOrb tone=tone /> });
    Some(view)
}

fn toast_icons() -> ToastIcons {
    ToastIcons {
        success: orb(StatusOrbTone::Success),
        error: orb(StatusOrbTone::Error),
        warning: orb(StatusOrbTone::Warning),
        info: orb(StatusOrbTone::Info),
        loading: orb(StatusOrbTone::Loading),
        close: None,
    }
}

/// The page's toasts, at its bottom right, in the page's light or dark
/// theme: show them with `ndekoui_leptos::toast`, such as
/// `toast::success("Changes saved", ToastOptions::new())`.
#[component]
pub fn Toaster() -> impl IntoView {
    let theme = use_page_theme();
    let toast_options = ToastDefaults {
        unstyled: Some(true),
        class_names: Some(toast_class_names()),
        ..ToastDefaults::default()
    };

    view! {
        <Sonner
            theme=theme
            position=ToastPosition::BottomRight
            visible_toasts=3
            gap=8.0
            icons=toast_icons()
            style=TOAST_WIDTH
            toast_options=toast_options
        />
    }
}

fn is_page_dark() -> bool {
    let root = document().document_element();
    let Some(root) = root else {
        return false;
    };
    root.class_list().contains("dark")
}

fn theme_of(is_dark: bool) -> ToasterTheme {
    if is_dark {
        return ToasterTheme::Dark;
    }
    ToasterTheme::Light
}

/// Watches the page's `dark` class.
struct ThemeObserver {
    observer: MutationObserver,
    _callback: Closure<dyn FnMut()>,
}

impl Drop for ThemeObserver {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

/// The page's theme, as the `dark` class on `<html>` gives it: light until
/// the page has loaded, then following the class as the theme changes.
fn use_page_theme() -> Signal<ToasterTheme> {
    let is_dark = RwSignal::new(false);
    let observer = StoredValue::new_local(None::<ThemeObserver>);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        is_dark.set(is_page_dark());
        let callback = Closure::<dyn FnMut()>::new(move || is_dark.set(is_page_dark()));
        let function = callback.as_ref().unchecked_ref();
        let Ok(watcher) = MutationObserver::new(function) else {
            return;
        };
        let options = MutationObserverInit::new();
        options.set_attributes(true);
        let Some(root) = document().document_element() else {
            return;
        };
        let _ = watcher.observe_with_options(&root, &options);
        let watched = ThemeObserver {
            observer: watcher,
            _callback: callback,
        };
        observer.set_value(Some(watched));
    });
    on_cleanup(move || {
        let _ = observer.try_update_value(Option::take);
    });
    Signal::derive(move || theme_of(is_dark.get()))
}
