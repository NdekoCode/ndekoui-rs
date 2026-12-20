use leptos::prelude::*;
use ndekoui_leptos::icons::PlusIcon;

use crate::components::ui::popover::{
    Align, OpenChangeReason, Popover, PopoverContent, PopoverTrigger, Side,
};

use super::capitalized::capitalized;
use super::catalog::PaletteEntry;
use super::palette::Palette;

const TRIGGER: &str = "bg-card text-muted-foreground ring-foreground/15 hover:text-foreground hover:ring-foreground/30 focus-visible:ring-ring data-popup-open:bg-primary data-popup-open:text-primary-foreground data-popup-open:ring-primary hairline-ring absolute -top-2 -left-2 flex size-4 cursor-pointer items-center justify-center rounded-full shadow-[0_1px_2px_rgb(0_0_0/0.05)] transition-[color,background-color,box-shadow] duration-150 outline-none after:absolute after:-inset-2 focus-visible:ring-2";

/// A small plus on an edge. It opens the palette beside it, and a pick adds the step right there.
/// The point sits on a zero-size anchor, so centring it never widens the plane.
#[component]
pub fn InsertButton(
    /// Where the point sits, from the corner of the step it follows.
    #[prop(into)]
    x: Signal<f64>,
    #[prop(into)] y: Signal<f64>,
    /// Where a step added here goes, in words that follow "Add a step": after Track the parcel.
    #[prop(into)]
    placement: Signal<String>,
    on_pick: Callback<PaletteEntry>,
) -> impl IntoView {
    let is_open = RwSignal::new(false);
    let anchor_style = move || format!("translate:{}px {}px", x.get(), y.get());
    let label = move || format!("Add a step {}", placement.get());
    let palette_placement =
        Signal::derive(move || placement.with(|placement| capitalized(placement)));
    let change_open = Callback::new(move |(next, _): (bool, OpenChangeReason)| is_open.set(next));
    let pick = Callback::new(move |entry: PaletteEntry| {
        is_open.set(false);
        on_pick.run(entry);
    });
    view! {
        <span class="absolute top-0 left-0 size-0" style=anchor_style>
            <Popover open=is_open on_open_change=change_open>
                <PopoverTrigger attr:aria-label=label class=TRIGGER>
                    <PlusIcon class="size-2.5" stroke_width=2.5 />
                </PopoverTrigger>
                <PopoverContent
                    side=Side::Right
                    align=Align::Start
                    side_offset=10.0
                    class="flex max-h-80 w-64 flex-col p-2"
                >
                    <Palette placement=palette_placement pressed=Signal::stored(None) on_pick=pick />
                </PopoverContent>
            </Popover>
        </span>
    }
}
