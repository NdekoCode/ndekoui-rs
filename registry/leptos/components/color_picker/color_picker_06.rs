use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{RotateCcwIcon, TriangleAlertIcon};

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::color_picker::{Color, ColorPicker};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::popover::{Popover, PopoverContent, PopoverTrigger};
use crate::components::ui::segments::{Segment, Segments};

use super::parts::surface::{CARD, CHIP, color_of, fill_style_of};

const TOKEN_ROW: &str = "hover:bg-foreground/[0.04] focus-visible:ring-ring/30 flex w-full cursor-pointer items-center gap-2.5 rounded-md px-2 py-1.5 text-left text-[13px] outline-none transition-colors duration-150 focus-visible:ring-[3px]";

const PREVIEW: &str = "flex flex-col gap-4 rounded-lg bg-(--t-background) p-5 text-(--t-foreground) transition-colors duration-150";

struct Token {
    name: &'static str,
    label: &'static str,
    light: &'static str,
    dark: &'static str,
}

static TOKENS: [Token; 6] = [
    Token {
        name: "background",
        label: "Page",
        light: "#FAFAF9",
        dark: "#171717",
    },
    Token {
        name: "card",
        label: "Card",
        light: "#FFFFFF",
        dark: "#232323",
    },
    Token {
        name: "foreground",
        label: "Text",
        light: "#1C1917",
        dark: "#F5F5F4",
    },
    Token {
        name: "muted",
        label: "Quiet text",
        light: "#6B6560",
        dark: "#A8A29E",
    },
    Token {
        name: "primary",
        label: "Accent",
        light: "#4338CA",
        dark: "#A5B4FC",
    },
    Token {
        name: "on-primary",
        label: "Text on accent",
        light: "#FFFFFF",
        dark: "#1E1B4B",
    },
];

const PAIRS: [(usize, usize); 4] = [(2, 0), (3, 1), (2, 1), (5, 4)];

const TOKEN_COUNT: usize = 6;

type Theme = [Color; TOKEN_COUNT];

fn light_theme() -> Theme {
    std::array::from_fn(|index| color_of(TOKENS[index].light))
}

fn dark_theme() -> Theme {
    std::array::from_fn(|index| color_of(TOKENS[index].dark))
}

fn first_theme_of(mode: &str) -> Theme {
    match mode {
        "dark" => dark_theme(),
        _ => light_theme(),
    }
}

fn preview_style_of(theme: &Theme) -> String {
    let mut style = String::new();
    for (token, color) in TOKENS.iter().zip(theme) {
        let name = token.name;
        let css = color.css();
        style.push_str(&format!("--t-{name}:{css};"));
    }
    style
}

fn block_of(selector: &str, theme: &Theme) -> String {
    let lines: Vec<String> = TOKENS
        .iter()
        .zip(theme)
        .map(|(token, color)| {
            let name = token.name;
            let css = color.css();
            format!("  --{name}: {css};")
        })
        .collect();
    let body = lines.join("\n");
    [selector, " {\n", body.as_str(), "\n}"].concat()
}

fn css_of(light: &Theme, dark: &Theme) -> String {
    let light_block = block_of(":root", light);
    let dark_block = block_of(".dark", dark);
    [light_block, dark_block].join("\n\n")
}

fn weak_pairs_of(theme: &Theme) -> Vec<String> {
    let mut weak = Vec::new();
    for (ink, ground) in PAIRS {
        let ratio = theme[ink].contrast_with(theme[ground]);
        if ratio >= 4.5 {
            continue;
        }
        let ink_label = TOKENS[ink].label;
        let ground_label = TOKENS[ground].label.to_lowercase();
        weak.push(format!("{ink_label} on {ground_label}: {ratio:.1} to 1"));
    }
    weak
}

fn verdict_of(weak: &[String]) -> String {
    if weak.is_empty() {
        return "Every text pair reaches 4.5 to 1".to_string();
    }
    let pairs = count_of(weak.len(), "pair", None);
    format!("{pairs} under 4.5 to 1")
}

fn mode_segments() -> Vec<Segment> {
    vec![Segment::new("light", "Light"), Segment::new("dark", "Dark")]
}

#[component]
fn ThemePreview(theme: Signal<Theme>) -> impl IntoView {
    view! {
        <div class=PREVIEW style=move || theme.with(preview_style_of)>
            <div class="flex flex-col gap-3 rounded-lg bg-(--t-card) p-4 shadow-sm">
                <p class="text-sm font-medium">"Saturday workshop"</p>
                <p class="text-[13px] text-(--t-muted)">
                    "Twelve places, eight taken. Bring gloves."
                </p>
                <span class="flex h-8 w-fit items-center rounded-md bg-(--t-primary) px-3 text-[13px] font-medium text-(--t-on-primary)">
                    "Book a place"
                </span>
            </div>
            <p class="text-[13px]">
                "Doors open at nine. "
                <span class="text-(--t-primary) underline underline-offset-4">"See the map"</span>
            </p>
        </div>
    }
}

#[component]
pub fn ColorPicker06() -> impl IntoView {
    let mode = RwSignal::new("light".to_string());
    let light = RwSignal::new(light_theme());
    let dark = RwSignal::new(dark_theme());
    let shown = move || match mode.with(|mode| mode == "dark") {
        true => dark,
        false => light,
    };
    let theme = Signal::derive(move || shown().get());
    let is_untouched =
        Signal::derive(move || theme.get() == mode.with(|mode| first_theme_of(mode)));
    let weak = Memo::new(move |_| theme.with(weak_pairs_of));
    let css = Signal::derive(move || light.with(|light| css_of(light, &dark.get())));
    let reset = move |_: ev::MouseEvent| {
        let first = mode.with_untracked(|mode| first_theme_of(mode));
        untrack(shown).set(first);
    };
    let token_view = move |(index, token): (usize, &'static Token)| {
        let color = Signal::derive(move || theme.get()[index]);
        let paint = move |next: Color| {
            untrack(shown).update(|theme| theme[index] = next);
        };
        view! {
            <Popover>
                <PopoverTrigger class=TOKEN_ROW>
                    <span
                        class=cn(&[CHIP, "size-5"])
                        style=move || fill_style_of(color.get())
                    ></span>
                    <span class="min-w-0 flex-1 truncate">{token.label}</span>
                    <span class="text-muted-foreground text-xs tabular-nums">
                        {move || color.get().hex()}
                    </span>
                </PopoverTrigger>
                <PopoverContent class="w-72 p-3">
                    <ColorPicker value=color show_alpha=false on_value_change=paint />
                </PopoverContent>
            </Popover>
        }
    };
    let tokens = TOKENS.iter().enumerate().map(token_view).collect_view();
    let weak_lines = move || {
        let lines = weak.get().into_iter();
        lines
            .map(|line| view! { <p class="text-muted-foreground">{line}</p> })
            .collect_view()
    };
    view! {
        <section
            aria-label="Theme tokens"
            class=cn(
                &[CARD, "grid w-full max-w-2xl gap-1.5 p-1.5 sm:grid-cols-[16rem_1fr]"],
            )
        >
            <div class="flex flex-col gap-3 p-2.5">
                <Segments
                    label="Mode"
                    value=mode
                    segments=mode_segments()
                    on_value_change=move |next: String| mode.set(next)
                />
                <div class="flex flex-col">{tokens}</div>
                <div class="mt-auto flex items-center justify-between">
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        disabled=is_untouched
                        on_click=reset
                    >
                        <RotateCcwIcon />
                        "Reset"
                    </Button>
                    <CopyButton text=css label="Copy both modes as CSS" />
                </div>
            </div>
            <div class="bg-foreground/[0.03] flex min-w-0 flex-col gap-3 rounded-lg p-3">
                <ThemePreview theme=theme />
                <div role="status" class="flex flex-col gap-1 px-1 text-xs tabular-nums">
                    <p class="flex items-center gap-1.5">
                        <Show when=move || weak.with(|weak| !weak.is_empty())>
                            <TriangleAlertIcon class="text-warning-foreground size-3.5" />
                        </Show>
                        {move || weak.with(|weak| verdict_of(weak))}
                    </p>
                    {weak_lines}
                </div>
            </div>
        </section>
    }
}
