use leptos::prelude::*;
use ndekoui_leptos::icons::EyeIcon;
use ndekoui_leptos::number_format::{NumberFormat, NumberFormatOptions, NumberLocale};

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::button::{Button, ButtonVariant};

const BASE_WATCHERS: i32 = 1099;

fn watchers_label_of(count: i32) -> String {
    let formatted = locale_text(f64::from(count), NumberLocale::EnUs);
    if count == 1 {
        return "1 person watching".to_string();
    }
    format!("{formatted} people watching")
}

fn locale_text(value: f64, locale: NumberLocale) -> String {
    let options = NumberFormatOptions::new();
    let format = NumberFormat::new(locale, &options);
    let Ok(format) = format else {
        return value.to_string();
    };
    format.format(value)
}

/// Only the digits that change roll, in the direction of the change, when the
/// watch count goes up or down.
#[component]
pub fn Button62() -> impl IntoView {
    let is_watching = RwSignal::new(false);
    let own_watch = move || i32::from(is_watching.get());
    let watcher_count = move || BASE_WATCHERS + own_watch();
    let watcher_count_value = Signal::derive(move || f64::from(watcher_count()));
    let toggle_watch = move |_| is_watching.update(|current| *current = !*current);
    view! {
        <Button
            variant=ButtonVariant::Outline
            class="py-0 pe-0"
            attr:aria-pressed=move || is_watching.get().to_string()
            on_click=toggle_watch
        >
            <EyeIcon
                class="group-aria-pressed/button:text-primary-ink opacity-60 transition-[opacity,color] duration-150 group-aria-pressed/button:opacity-100"
            />
            "Watch"
            <span
                class="hairline-l border-foreground/12 text-muted-foreground dark:border-foreground/15 ms-1 inline-flex h-full items-center px-3 text-xs font-medium tabular-nums"
            >
                <span class="flex" aria-hidden="true">
                    <MotionNumber value=watcher_count_value locale=NumberLocale::EnUs />
                </span>
                <span class="sr-only">{move || watchers_label_of(watcher_count())}</span>
            </span>
        </Button>
    }
}
