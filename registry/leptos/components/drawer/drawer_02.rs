use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ArrowLeftIcon, MapPinIcon};

use crate::components::lib::words::count_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::drawer::{
    Drawer, DrawerBody, DrawerContent, DrawerDescription, DrawerHeader, DrawerTitle, DrawerTrigger,
};

const FRAME: &str = "bg-card hairline-ring ring-border relative flex h-80 w-full min-w-0 max-w-md flex-col justify-end overflow-hidden rounded-xl p-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const STREETS: &str = "absolute inset-0 h-full w-full";

const PIN: &str = "focus-visible:ring-ring/40 bg-card text-foreground surface-raised absolute flex h-7 -translate-x-1/2 -translate-y-1/2 cursor-pointer items-center gap-1 rounded-full px-2 text-xs font-medium tabular-nums outline-none transition-transform duration-150 focus-visible:ring-[3px] active:scale-[0.97]";

const PIN_ON: &str = "bg-primary text-primary-foreground";

const ROW: &str = "hover:bg-foreground/[0.04] focus-visible:ring-ring/25 flex w-full cursor-pointer items-center gap-3 rounded-lg px-2 py-2 text-left transition-colors duration-150 outline-none focus-visible:ring-[3px]";

const SNAPS: [f64; 3] = [0.34, 0.6, 0.92];

const STREET_PATHS: [&str; 5] = [
    "M-10 70 L420 40",
    "M-10 190 L420 230",
    "M90 -10 L130 340",
    "M250 -10 L230 340",
    "M340 -10 L380 340",
];

#[derive(Clone, Copy, Debug, PartialEq)]
struct Dock {
    name: &'static str,
    street: &'static str,
    minutes: u32,
    bikes: u32,
    places: u32,
    pin: &'static str,
}

const DOCKS: [Dock; 5] = [
    Dock {
        name: "Mill Bridge",
        street: "Weir Lane 4",
        minutes: 2,
        bikes: 7,
        places: 12,
        pin: "left:28%;top:24%",
    },
    Dock {
        name: "Old Tannery",
        street: "Tanner Row 18",
        minutes: 4,
        bikes: 0,
        places: 10,
        pin: "left:62%;top:18%",
    },
    Dock {
        name: "Harbour Steps",
        street: "Quay 2",
        minutes: 5,
        bikes: 3,
        places: 16,
        pin: "left:78%;top:46%",
    },
    Dock {
        name: "Linden Square",
        street: "Linden Square 1",
        minutes: 7,
        bikes: 11,
        places: 14,
        pin: "left:40%;top:52%",
    },
    Dock {
        name: "North Baths",
        street: "Pool Street 33",
        minutes: 9,
        bikes: 1,
        places: 8,
        pin: "left:16%;top:64%",
    },
];

fn dock_of(name: Option<&'static str>) -> Option<Dock> {
    let name = name?;
    DOCKS.into_iter().find(|dock| dock.name == name)
}

fn bikes_text_of(dock: Dock) -> String {
    if dock.bikes == 0 {
        return "No bike now".to_string();
    }
    count_of(dock.bikes as usize, "bike", None)
}

fn tone_of(dock: Dock) -> BadgeVariant {
    match dock.bikes {
        0 => BadgeVariant::Secondary,
        1 | 2 => BadgeVariant::Warning,
        _ => BadgeVariant::Success,
    }
}

fn pin_class_of(is_picked: bool) -> &'static str {
    if is_picked {
        return PIN_ON;
    }
    ""
}

fn reserve_label_of(is_held: bool) -> &'static str {
    if is_held {
        return "Release the bike";
    }
    "Hold a bike for 10 minutes"
}

fn detail_text_of(dock: Dock, is_held: bool) -> String {
    if is_held {
        return format!("One bike is held for you at {}.", dock.name);
    }
    let free = dock.places - dock.bikes;
    let places = count_of(free as usize, "free place", None);
    format!("{}, {places} to leave a bike.", bikes_text_of(dock))
}

#[component]
pub fn Drawer02() -> impl IntoView {
    let is_open = RwSignal::new(false);
    let picked = RwSignal::new(None::<&'static str>);
    let held = RwSignal::new(None::<&'static str>);
    let hold = move |name: &'static str| {
        let is_held = held.get_untracked() == Some(name);
        if is_held {
            held.set(None);
            return;
        }
        held.set(Some(name));
    };
    let streets = STREET_PATHS.into_iter().map(|path| {
        view! {
            <path
                d=path
                fill="none"
                stroke="var(--foreground)"
                stroke-opacity="0.08"
                stroke-width="14"
            ></path>
        }
    });
    let pins = DOCKS.into_iter().map(move |dock| {
        let open_dock = move |_: ev::MouseEvent| {
            picked.set(Some(dock.name));
            is_open.set(true);
        };
        view! {
            <button
                type="button"
                aria-label=format!("{}, {}", dock.name, bikes_text_of(dock))
                class=move || cn(&[PIN, pin_class_of(held.get() == Some(dock.name))])
                style=dock.pin
                on:click=open_dock
            >
                <MapPinIcon class="size-3.5" />
                {dock.bikes}
            </button>
        }
    });
    let detail = move |dock: Dock| {
        let is_held = move || held.get() == Some(dock.name);
        let has_no_bike = dock.bikes == 0;
        view! {
            <DrawerHeader>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    class="-ms-2 w-fit"
                    on_click=move |_: ev::MouseEvent| picked.set(None)
                >
                    <ArrowLeftIcon />
                    "All docks"
                </Button>
                <DrawerTitle>{dock.name}</DrawerTitle>
                <DrawerDescription>
                    {format!("{}, {} min on foot", dock.street, dock.minutes)}
                </DrawerDescription>
            </DrawerHeader>
            <DrawerBody class="flex flex-col gap-4">
                <p aria-live="polite" class="text-[13px]">
                    {move || detail_text_of(dock, is_held())}
                </p>
                <Button
                    disabled=has_no_bike
                    on_click=move |_: ev::MouseEvent| hold(dock.name)
                >
                    {move || reserve_label_of(is_held())}
                </Button>
            </DrawerBody>
        }
        .into_any()
    };
    let list = move || {
        let rows = DOCKS.into_iter().map(move |dock| {
            view! {
                <li>
                    <button
                        type="button"
                        class=ROW
                        on:click=move |_| picked.set(Some(dock.name))
                    >
                        <span class="min-w-0 flex-1">
                            <span class="block truncate text-[13px] font-medium">{dock.name}</span>
                            <span class="text-muted-foreground block truncate text-xs">
                                {dock.street}
                            </span>
                        </span>
                        <Badge variant=tone_of(dock)>{bikes_text_of(dock)}</Badge>
                        <span class="text-muted-foreground w-10 text-right text-xs tabular-nums">
                            {format!("{} min", dock.minutes)}
                        </span>
                    </button>
                </li>
            }
        });
        view! {
            <DrawerHeader>
                <DrawerTitle>"Docks nearby"</DrawerTitle>
                <DrawerDescription>"Drag the sheet up to see them all."</DrawerDescription>
            </DrawerHeader>
            <DrawerBody class="px-3">
                <ul>{rows.collect_view()}</ul>
            </DrawerBody>
        }
        .into_any()
    };
    let content = move || {
        let Some(dock) = dock_of(picked.get()) else {
            return list();
        };
        detail(dock)
    };
    let trigger = cn(&[
        &button_variants(ButtonVariant::Default, ButtonSize::Default),
        "relative",
    ]);
    view! {
        <div class=FRAME>
            <svg
                aria-hidden="true"
                viewBox="0 0 400 320"
                preserveAspectRatio="none"
                class=STREETS
            >
                {streets.collect_view()}
            </svg>
            {pins.collect_view()}
            <Drawer open=is_open on_open_change=move |next: bool| is_open.set(next)>
                <DrawerTrigger class=trigger>"List the docks nearby"</DrawerTrigger>
                <DrawerContent class="max-w-md" snap_points=SNAPS.to_vec() default_snap=1>
                    {content}
                </DrawerContent>
            </Drawer>
        </div>
    }
}
