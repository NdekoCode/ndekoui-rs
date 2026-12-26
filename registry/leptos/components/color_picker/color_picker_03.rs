use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::RotateCcwIcon;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::color_picker::{Color, ColorPicker};
use crate::components::ui::copy_button::CopyButton;

use super::parts::surface::{CARD, fill_style_of, owned};

const SWATCHES: [&str; 7] = [
    "#1E293B", "#2563EB", "#0D9488", "#65A30D", "#EAB308", "#EA580C", "#DB2777",
];

const COMPARE: &str = "hairline-ring ring-foreground/10 flex h-14 overflow-hidden rounded-lg";

const HALF: &str = "flex flex-1 items-end p-1.5 text-[11px]";

const HALF_NAME: &str = "rounded-md bg-black/60 px-1.5 py-0.5 text-white";

fn first_color() -> Color {
    Color::from_rgb(13, 148, 136).with_alpha(0.85)
}

#[component]
pub fn ColorPicker03() -> impl IntoView {
    let color = RwSignal::new(first_color());
    let is_same = Signal::derive(move || color.get() == first_color());
    let css = Signal::derive(move || color.get().css());
    view! {
        <section
            aria-label="Color panel"
            class=cn(&[CARD, "flex w-full max-w-xs flex-col gap-4 p-4"])
        >
            <div class="flex h-7 items-center justify-between">
                <h3 class="text-sm font-medium">"Fill"</h3>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    class="text-muted-foreground"
                    disabled=is_same
                    on_click=move |_: ev::MouseEvent| color.set(first_color())
                >
                    <RotateCcwIcon />
                    "Reset"
                </Button>
            </div>
            <div class=COMPARE>
                <span class=HALF style=fill_style_of(first_color())>
                    <span class=HALF_NAME>"Before"</span>
                </span>
                <span class=HALF style=move || fill_style_of(color.get())>
                    <span class=HALF_NAME>"Now"</span>
                </span>
            </div>
            <ColorPicker
                value=color
                on_value_change=move |next: Color| color.set(next)
                swatches=Signal::stored(owned(&SWATCHES))
            />
            <div class="bg-foreground/[0.03] flex items-center gap-2 rounded-md py-1 pr-1 pl-2.5">
                <code class="min-w-0 flex-1 truncate font-mono text-xs">{move || css.get()}</code>
                <CopyButton text=css label="Copy the CSS value" />
            </div>
        </section>
    }
}
