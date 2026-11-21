//! The selected mark demo, as `app/kit/_demos/data-display-live.tsx` draws
//! it in ndekoui.

use leptos::prelude::*;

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

/// A group of looks to pick from, the chosen one marked.
#[component]
pub fn SelectedMarkDemo() -> impl IntoView {
    let appearance = RwSignal::new(Appearance::System);

    let row_of = move |option: AppearanceOption| {
        let is_selected = move || {
            let chosen = appearance.get();
            chosen == option.value
        };
        let pressed = move || {
            let selected = is_selected();
            pressed_of(selected)
        };
        let choose = move |_| appearance.set(option.value);
        let mark = move || {
            let selected = is_selected();
            if !selected {
                return None;
            }
            let chosen_mark = view! { <SelectedMark class="ms-auto" /> };
            Some(chosen_mark)
        };
        view! {
            <button type="button" aria-pressed=pressed on:click=choose class=APPEARANCE_ROW>
                {option.label}
                {mark}
            </button>
        }
    };
    let rows = APPEARANCES.into_iter().map(row_of);
    let rows = rows.collect_view();

    view! {
        <div
            role="group"
            aria-label="Appearance"
            class="surface-raised flex w-56 flex-col rounded-xl p-1"
        >
            {rows}
        </div>
    }
}

/// The demo, as the catalogue draws it.
pub fn render() -> AnyView {
    view! { <SelectedMarkDemo /> }.into_any()
}
