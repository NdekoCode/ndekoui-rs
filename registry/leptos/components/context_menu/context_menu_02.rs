use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::ui::context_menu::{
    ContextMenu, ContextMenuCheckboxItem, ContextMenuContent, ContextMenuGroup,
    ContextMenuGroupLabel, ContextMenuItem, ContextMenuRadioGroup, ContextMenuRadioItem,
    ContextMenuSeparator, ContextMenuShortcut, ContextMenuTrigger,
};

const FRAME: &str =
    "bg-background hairline-ring ring-border w-full min-w-0 max-w-2xl rounded-2xl p-1";

const PLAN: &str = "bg-card hairline-ring ring-border relative h-72 overflow-hidden rounded-xl";

const GRID_LINES: &str = "background-image:linear-gradient(to right,color-mix(in oklab,var(--foreground) 9%,transparent) 1px,transparent 1px),linear-gradient(to bottom,color-mix(in oklab,var(--foreground) 9%,transparent) 1px,transparent 1px);background-size:24px 24px";

const DRAWING: &str = "absolute inset-0 transition-[scale] duration-200 ease-(--ease-out-strong) motion-reduce:transition-none";

const ROOM: &str = "border-foreground/40 absolute flex flex-col items-center justify-center rounded-sm border text-center";

const ZOOMS: [(&str, &str); 4] = [
    ("0.75", "75%"),
    ("1", "100%"),
    ("1.25", "125%"),
    ("1.5", "150%"),
];

const DEFAULT_ZOOM: &str = "1";

#[derive(Clone, Copy, PartialEq)]
struct Room {
    name: &'static str,
    area: &'static str,
    place: &'static str,
}

const ROOMS: [Room; 5] = [
    Room {
        name: "Kitchen",
        area: "14 m2",
        place: "left:12%;top:14%;width:30%;height:36%",
    },
    Room {
        name: "Living room",
        area: "26 m2",
        place: "left:42%;top:14%;width:44%;height:46%",
    },
    Room {
        name: "Bath",
        area: "5 m2",
        place: "left:12%;top:50%;width:16%;height:36%",
    },
    Room {
        name: "Hall",
        area: "7 m2",
        place: "left:28%;top:50%;width:14%;height:36%",
    },
    Room {
        name: "Bedroom",
        area: "17 m2",
        place: "left:42%;top:60%;width:44%;height:26%",
    },
];

fn zoom_text_of(zoom: &str) -> &'static str {
    let found = ZOOMS.iter().find(|(value, _)| *value == zoom);
    found.map(|(_, label)| *label).unwrap_or("100%")
}

fn summary_of(zoom: &str, has_grid: bool, has_areas: bool) -> String {
    let mut parts = vec![format!("Zoom {}", zoom_text_of(zoom))];
    if has_grid {
        parts.push("grid shown".to_string());
    }
    if has_areas {
        parts.push("areas shown".to_string());
    }
    parts.join(", ")
}

fn faded_unless(is_shown: bool) -> &'static str {
    if is_shown {
        return "opacity-100";
    }
    "opacity-0"
}

#[component]
pub fn ContextMenu02() -> impl IntoView {
    let zoom = RwSignal::new(DEFAULT_ZOOM.to_string());
    let has_grid = RwSignal::new(true);
    let has_names = RwSignal::new(true);
    let has_areas = RwSignal::new(false);
    let reset = move |_: ev::MouseEvent| {
        zoom.set(DEFAULT_ZOOM.to_string());
        has_grid.set(true);
        has_names.set(true);
        has_areas.set(false);
    };
    let summary = move || summary_of(&zoom.get(), has_grid.get(), has_areas.get());
    let grid_class = move || {
        cn(&[
            "absolute inset-0 transition-opacity duration-200",
            faded_unless(has_grid.get()),
        ])
    };
    let name_class = move || {
        cn(&[
            "max-w-full truncate px-1 text-xs font-medium transition-opacity duration-150",
            faded_unless(has_names.get()),
        ])
    };
    let rooms = ROOMS.into_iter().map(move |room| {
        view! {
            <div class=ROOM style=room.place>
                <span class=name_class>{room.name}</span>
                <Show when=move || has_areas.get()>
                    <span class="text-muted-foreground text-[11px] tabular-nums transition-opacity duration-150 starting:opacity-0">
                        {room.area}
                    </span>
                </Show>
            </div>
        }
    });
    let plan_class = cn(&[
        PLAN,
        "focus-visible:ring-ring/25 outline-none focus-visible:ring-[3px]",
    ]);
    view! {
        <div class=FRAME>
            <ContextMenu>
                <ContextMenuTrigger>
                    <div
                        role="img"
                        tabindex="0"
                        aria-label="Floor plan of a two room flat"
                        class=plan_class
                    >
                        <div aria-hidden="true" style=GRID_LINES class=grid_class></div>
                        <div class=DRAWING style=move || format!("scale:{}", zoom.get())>
                            {rooms.collect_view()}
                        </div>
                    </div>
                </ContextMenuTrigger>
                <ContextMenuContent label="Plan view" class="min-w-56">
                    <ContextMenuCheckboxItem
                        checked=has_grid
                        on_checked_change=move |next: bool| has_grid.set(next)
                    >
                        "Grid"
                    </ContextMenuCheckboxItem>
                    <ContextMenuCheckboxItem
                        checked=has_names
                        on_checked_change=move |next: bool| has_names.set(next)
                    >
                        "Room names"
                    </ContextMenuCheckboxItem>
                    <ContextMenuCheckboxItem
                        checked=has_areas
                        on_checked_change=move |next: bool| has_areas.set(next)
                    >
                        "Room areas"
                    </ContextMenuCheckboxItem>
                    <ContextMenuSeparator />
                    <ContextMenuGroup>
                        <ContextMenuGroupLabel>"Zoom"</ContextMenuGroupLabel>
                        <ContextMenuRadioGroup
                            value=zoom
                            on_value_change=move |next: String| zoom.set(next)
                        >
                            {ZOOMS
                                .into_iter()
                                .map(|(value, label)| {
                                    view! {
                                        <ContextMenuRadioItem value=value>
                                            {label}
                                        </ContextMenuRadioItem>
                                    }
                                })
                                .collect_view()}
                        </ContextMenuRadioGroup>
                    </ContextMenuGroup>
                    <ContextMenuSeparator />
                    <ContextMenuItem on_click=reset>
                        "Reset the view"
                        <ContextMenuShortcut>"0"</ContextMenuShortcut>
                    </ContextMenuItem>
                </ContextMenuContent>
            </ContextMenu>
            <div class="text-muted-foreground flex flex-wrap items-center justify-between gap-x-4 gap-y-1 px-3 py-2 text-xs">
                <p>"Right press or hold the plan to change the view."</p>
                <p aria-live="polite" class="tabular-nums">
                    {summary}
                </p>
            </div>
        </div>
    }
}
