use leptos::ev::MouseEvent;
use leptos::prelude::*;
use ndekoui_leptos::icons::IconProps;
use ndekoui_leptos::motion::{CubicBezier, Transition, TravelGroup, use_travel};
use ndekoui_leptos::position::Side;
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::mesh_tile::MeshTile;
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

use super::data::{Entity, NavItem, PageId, Person};

const NAV_ROW: &str = "relative flex h-7 w-full min-w-0 items-center gap-2 rounded-md px-2 text-left text-[13px] font-medium text-foreground outline-none transition-colors duration-150 hover:bg-foreground/5 focus-visible:ring-[3px] focus-visible:ring-ring/25 [&_svg]:pointer-events-none [&_svg]:relative [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-4 [&_svg:not([class*='text-'])]:text-muted-foreground";

const INDICATOR_TRAVEL: Transition =
    Transition::tween(0.25, CubicBezier::new(0.77, 0.0, 0.175, 1.0));

const INSTANT: Transition = Transition::Instant;

/// The spring of the rail morph, the same as the width of the sidebar.
pub const MORPH_SPRING: Transition = Transition::spring(0.3, 0.0);

const COUNT_DOT: &str =
    "bg-primary ring-sidebar absolute -top-0.5 -right-0.5 size-1.5 rounded-full ring-2";

const TILE_XS: &str = "size-4 rounded-[4px]";

fn travel_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return INSTANT;
    }
    INDICATOR_TRAVEL
}

fn label_class_of(is_collapsed: bool) -> &'static str {
    if is_collapsed {
        return "relative min-w-0 flex-1 truncate sr-only";
    }
    "relative min-w-0 flex-1 truncate"
}

fn aria_current_of(is_active: bool) -> Option<&'static str> {
    if is_active {
        return Some("page");
    }
    None
}

/// The one highlight of the active row. It travels from the old row to the new one.
/// Its rounding is inline, as React keeps it on the element it morphs.
#[component]
fn ActiveRowIndicator(group: TravelGroup) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let transition = Signal::derive(move || travel_of(should_reduce_motion.get()));
    let indicator = use_travel(group, transition);
    view! {
        <span
            aria-hidden="true"
            node_ref=indicator.node()
            style="border-radius:6px"
            class="bg-foreground/[0.07] absolute inset-0"
        ></span>
    }
}

/// The picture of a team: a gradient drawn from its name, in its colour.
#[component]
pub fn EntityTile(entity: &'static Entity) -> impl IntoView {
    view! { <MeshTile seed=entity.name color=entity.color class=TILE_XS /> }
}

/// A person's face, drawn from their name.
#[component]
pub fn PersonAvatar(
    person: &'static Person,
    #[prop(optional)] class: &'static str,
) -> impl IntoView {
    view! { <Avatar class=class seed=person.name /> }
}

/// A page of the sidebar: its icon, its name and the count of what waits there. The active
/// row draws the highlight. On the rail only the icon shows, a dot stands for the count, and a
/// tooltip names the page.
#[component]
pub fn NavRow(
    item: &'static NavItem,
    #[prop(into)] is_active: Signal<bool>,
    #[prop(into)] is_collapsed: Signal<bool>,
    indicator: TravelGroup,
    #[prop(into)] count: Signal<usize>,
    on_select: Callback<PageId>,
) -> impl IntoView {
    let has_count = move || count.get() > 0;
    let shows_count = move || has_count() && !is_collapsed.get();
    let shows_count_dot = move || has_count() && is_collapsed.get();
    let is_tooltip_disabled = Signal::derive(move || !is_collapsed.get());
    let count_value = Signal::derive(move || count.get() as f64);
    let count_text = move || format!(", {}", count.get());
    let glyph = (item.icon)(IconProps::builder().build());
    let highlight = move || {
        let is_shown = is_active.get();
        is_shown.then(|| view! { <ActiveRowIndicator group=indicator /> })
    };
    let select_item = move |_: MouseEvent| on_select.run(item.id);
    view! {
        <li>
            <Tooltip disabled=is_tooltip_disabled>
                <TooltipTrigger
                    plain=true
                    attr:aria-current=move || aria_current_of(is_active.get())
                    on_click=select_item
                    class=NAV_ROW
                >
                    {highlight}
                    <span class="relative flex">
                        {glyph}
                        <Show when=shows_count_dot>
                            <span class=COUNT_DOT></span>
                        </Show>
                    </span>
                    <span class=move || label_class_of(is_collapsed.get())>
                        {item.label}
                        <Show when=shows_count_dot>
                            <span>{count_text}</span>
                        </Show>
                    </span>
                    <Show when=shows_count>
                        <MotionNumber
                            value=count_value
                            class="text-muted-foreground text-xs font-normal"
                        />
                    </Show>
                </TooltipTrigger>
                <TooltipContent side=Side::Right class="flex items-center gap-2">
                    {item.label}
                    <Show when=has_count>
                        <span class="text-muted-foreground tabular-nums">{move || count.get()}</span>
                    </Show>
                </TooltipContent>
            </Tooltip>
        </li>
    }
}
