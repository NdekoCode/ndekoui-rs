//! The selected mark demo, as `app/kit/_demos/data-display-live.tsx` draws
//! it in ndekoui.

use dioxus::prelude::*;

use crate::components::ui::selected_mark::SelectedMark;

const APPEARANCE_ROW: &str = "flex h-8 w-full cursor-pointer items-center gap-2.5 rounded-md px-2 text-start text-[13px] outline-none transition-colors hover:bg-foreground/5 focus-visible:ring-[3px] focus-visible:ring-ring/25";

/// The looks a reader can pick for the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Appearance {
    Light,
    Dark,
    System,
}

/// One look and the words of its row.
#[derive(Clone, Copy)]
struct AppearanceOption {
    value: Appearance,
    label: &'static str,
}

const APPEARANCES: [AppearanceOption; 3] = [
    AppearanceOption {
        value: Appearance::Light,
        label: "Light",
    },
    AppearanceOption {
        value: Appearance::Dark,
        label: "Dark",
    },
    AppearanceOption {
        value: Appearance::System,
        label: "Match the system",
    },
];

/// The value of `aria-pressed`: the chosen row is pressed.
fn pressed_of(is_selected: bool) -> &'static str {
    if is_selected {
        return "true";
    }
    "false"
}

/// One row of the group: a look, marked once chosen.
#[component]
fn AppearanceRow(label: &'static str, is_selected: bool, onchoose: EventHandler) -> Element {
    let pressed = pressed_of(is_selected);

    rsx! {
        button {
            r#type: "button",
            "aria-pressed": pressed,
            onclick: move |_| onchoose.call(()),
            class: APPEARANCE_ROW,
            "{label}"
            if is_selected {
                SelectedMark { class: "ms-auto" }
            }
        }
    }
}

/// A group of looks to pick from, the chosen one marked.
#[component]
pub fn SelectedMarkDemo() -> Element {
    let mut appearance = use_signal(|| Appearance::System);
    let chosen = *appearance.read();

    rsx! {
        div {
            role: "group",
            "aria-label": "Appearance",
            class: "surface-raised flex w-56 flex-col rounded-xl p-1",
            for option in APPEARANCES {
                AppearanceRow {
                    key: "{option.label}",
                    label: option.label,
                    is_selected: option.value == chosen,
                    onchoose: move |_| appearance.set(option.value),
                }
            }
        }
    }
}

/// The demo, as the catalogue draws it.
pub fn render() -> Element {
    rsx! {
        SelectedMarkDemo {}
    }
}
