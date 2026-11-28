use std::rc::Rc;

use dioxus::document::{Eval, EvalError};
use dioxus::prelude::*;
use ndekoui_dioxus::toast::{
    ToastClassNames, ToastDefaults, ToastIcons, ToastPosition, ToastView, Toaster as Sonner,
    ToasterTheme,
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

/// Sends whether the page is dark, as the `dark` class on `<html>` says,
/// then again each time the class changes, until it receives anything.
const FOLLOW_THEME: &str = r#"
const root = document.documentElement;
const send = () => {
  dioxus.send(root.classList.contains("dark"));
};
send();
const observer = new MutationObserver(send);
observer.observe(root, { attributes: true, attributeFilter: ["class"] });
await dioxus.recv();
observer.disconnect();
"#;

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

fn orb(tone: StatusOrbTone) -> Option<ToastView> {
    let view: ToastView = Rc::new(move || {
        rsx! {
            StatusOrb { tone }
        }
    });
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
/// theme: show them with `ndekoui_dioxus::toast`, such as
/// `toast::success("Changes saved", ToastOptions::new())`.
#[component]
pub fn Toaster() -> Element {
    let theme = use_page_theme();
    let icons = use_hook(toast_icons);
    let toast_options = ToastDefaults {
        unstyled: Some(true),
        class_names: Some(toast_class_names()),
        ..ToastDefaults::default()
    };

    rsx! {
        Sonner {
            theme,
            position: ToastPosition::BottomRight,
            visible_toasts: 3,
            gap: 8.0,
            icons,
            style: TOAST_WIDTH,
            toast_options,
        }
    }
}

fn theme_of(is_dark: bool) -> ToasterTheme {
    if is_dark {
        return ToasterTheme::Dark;
    }
    ToasterTheme::Light
}

/// Reads whether the page is dark for as long as the toaster lives.
async fn follow_theme(mut is_dark: Signal<bool>, mut page: Eval) {
    loop {
        let received = page.recv::<bool>().await;
        match received {
            Ok(dark) => is_dark.set(dark),
            Err(EvalError::Finished | EvalError::Unsupported) => return,
            Err(_) => continue,
        }
    }
}

/// The page's theme, as the `dark` class on `<html>` gives it: light until
/// the page has loaded, then following the class as the theme changes.
fn use_page_theme() -> ToasterTheme {
    let is_dark = use_signal(|| false);
    let mut page = use_hook(|| CopyValue::new(None::<Eval>));
    // Effects run once the page has the render, and never on the server.
    use_effect(move || {
        let follow = document::eval(FOLLOW_THEME);
        page.set(Some(follow));
        spawn(follow_theme(is_dark, follow));
    });
    use_drop(move || {
        let follow = page.try_peek().map(|follow| *follow);
        if let Ok(Some(follow)) = follow {
            let _ = follow.send(false);
        }
    });
    theme_of(is_dark())
}
