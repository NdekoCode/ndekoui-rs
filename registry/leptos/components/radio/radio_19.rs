use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CheckIcon, MinusIcon};
use ndekoui_leptos::use_id;

use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

#[derive(Clone, Copy, PartialEq, Eq)]
enum ThemeName {
    Light,
    Dark,
    System,
}

struct Theme {
    value: ThemeName,
    label: &'static str,
}

const THEMES: &[Theme] = &[
    Theme {
        value: ThemeName::Light,
        label: "Light",
    },
    Theme {
        value: ThemeName::Dark,
        label: "Dark",
    },
    Theme {
        value: ThemeName::System,
        label: "System",
    },
];

const PREVIEW: &str = concat!(
    "relative block h-18 w-22 overflow-hidden rounded-lg shadow-[0_1px_2px_rgb(0_0_0/0.04)] hairline-ring ring-border transition-[box-shadow] duration-150 ",
    "peer-data-checked:shadow-[0_1px_2px_rgb(0_0_0/0.04),0_6px_16px_-8px_color-mix(in_oklab,var(--primary)_35%,transparent)] peer-data-checked:ring-primary/45 ",
    "peer-focus-visible:ring-[3px] peer-focus-visible:ring-ring/25",
);

const STATE_GLYPH: &str = "col-start-1 row-start-1 size-4 transition-[opacity,scale,filter] duration-150 ease-(--ease-out-strong)";

const CHECKED_GLYPH: &str = concat!(
    "scale-60 opacity-0 blur-[2px] ",
    "group-has-data-checked/theme:scale-100 group-has-data-checked/theme:opacity-100 group-has-data-checked/theme:blur-[0px]",
);

const UNCHECKED_GLYPH: &str = "group-has-data-checked/theme:scale-60 group-has-data-checked/theme:opacity-0 group-has-data-checked/theme:blur-[2px]";

const LIGHT_WINDOW: &str = "bg-white text-black/10";

const DARK_WINDOW: &str = "dark bg-background text-foreground/15";

fn theme_name_text(theme_name: ThemeName) -> &'static str {
    match theme_name {
        ThemeName::Light => "light",
        ThemeName::Dark => "dark",
        ThemeName::System => "system",
    }
}

fn theme_of(theme: &'static Theme) -> impl IntoView + use<> {
    let value = theme_name_text(theme.value);
    let theme_2 = theme.value;
    let icon_class = cn(&[STATE_GLYPH, CHECKED_GLYPH]);
    let icon_class_2 = cn(&[STATE_GLYPH, UNCHECKED_GLYPH]);
    view! {
        <label class="group/theme flex cursor-pointer flex-col">
            <RadioGroupItem value=value class="sr-only" />
            <span class=PREVIEW>
                <ThemeSketch theme=theme_2 />
            </span>
            <span
                class="text-muted-foreground group-has-data-checked/theme:text-foreground mt-2 flex items-center gap-1 transition-colors duration-150"
            >
                <span class="grid">
                    <CheckIcon class=icon_class />
                    <MinusIcon class=icon_class_2 />
                </span>
                <span class="text-xs font-medium">{theme.label}</span>
            </span>
        </label>
    }
}

#[component]
fn WindowSketch(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    let caller_classes = move || {
        let caller_class = class.get();
        caller_class.unwrap_or_default()
    };
    view! {
        <span class=move || cn(&["absolute inset-0 flex gap-1.5 p-2", &caller_classes()])>
            <span class="flex w-4 flex-col gap-1">
                <span class="h-1 rounded-full bg-current" />
                <span class="h-1 rounded-full bg-current" />
                <span class="h-1 rounded-full bg-current" />
            </span>
            <span class="flex flex-1 flex-col gap-1">
                <span class="h-1.5 w-2/3 rounded-full bg-current" />
                <span class="h-1 rounded-full bg-current" />
                <span class="h-1 w-4/5 rounded-full bg-current" />
                <span class="bg-primary mt-auto h-2.5 w-6 rounded-full" />
            </span>
        </span>
    }
}

#[component]
fn ThemeSketch(theme: ThemeName) -> impl IntoView {
    let class = cn(&[DARK_WINDOW, "[clip-path:inset(0_0_0_50%)]"]);
    if theme == ThemeName::Light {
        return view! { <WindowSketch class=LIGHT_WINDOW /> }.into_any();
    }
    if theme == ThemeName::Dark {
        return view! { <WindowSketch class=DARK_WINDOW /> }.into_any();
    }
    view! {
        <WindowSketch class=LIGHT_WINDOW />
        <WindowSketch class=class />
    }
    .into_any()
}

/// Small sketches of the light, dark and system themes to pick from.
#[component]
pub fn Radio19() -> impl IntoView {
    let caption_id = use_id();
    let themes = move || {
        let themes = THEMES.iter().map(theme_of);
        themes.collect_view()
    };
    view! {
        <div class="flex flex-col gap-3">
            <span
                id=caption_id.clone()
                class="text-foreground text-[13px] leading-none font-medium"
            >
                "Theme"
            </span>
            <RadioGroup
                default_value="light"
                attr:aria-labelledby=caption_id.clone()
                class="flex gap-3"
            >
                {themes}
            </RadioGroup>
        </div>
    }
}
