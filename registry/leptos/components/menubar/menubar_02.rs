use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::ui::menubar::{
    Menubar, MenubarCheckboxItem, MenubarItem, MenubarMenu, MenubarRadioGroup, MenubarRadioItem,
    MenubarSeparator, MenubarShortcut,
};

const FRAME: &str = "bg-background hairline-ring ring-border flex w-full min-w-0 max-w-xl flex-col gap-1 rounded-2xl p-1";

const BOARD: &str = "bg-card hairline-ring ring-border relative flex h-72 items-center justify-center overflow-hidden rounded-xl";

const SHAPE: &str = "focus-visible:ring-ring/40 absolute flex size-20 cursor-pointer items-end justify-start rounded-lg p-1.5 text-xs font-medium outline-none transition-[translate,rotate,scale,opacity] duration-200 ease-(--ease-out-strong) focus-visible:ring-[3px] motion-reduce:transition-none";

const PICKED: &str = "outline-primary outline-2 outline-offset-2";

const STEP: i32 = 24;

const GRID: &str = "background-image:radial-gradient(color-mix(in oklab,var(--foreground) 14%,transparent) 1px,transparent 1px);background-size:16px 16px";

const SERIES: [(&str, &str); 4] = [
    ("1", "First"),
    ("2", "Second"),
    ("3", "Third"),
    ("4", "Fourth"),
];

#[derive(Clone, Debug, PartialEq)]
struct Shape {
    name: &'static str,
    x: i32,
    y: i32,
    turn: i32,
    is_flipped: bool,
    series: String,
}

fn shape_of(name: &'static str, x: i32, y: i32, series: &str) -> Shape {
    Shape {
        name,
        x,
        y,
        turn: 0,
        is_flipped: false,
        series: series.to_string(),
    }
}

fn first_shapes() -> Vec<Shape> {
    vec![
        shape_of("Base", -48, 24, "1"),
        shape_of("Middle", 0, 0, "2"),
        shape_of("Top", 48, -24, "4"),
    ]
}

fn style_of(shape: &Shape) -> String {
    let flip = flip_of(shape.is_flipped);
    format!(
        "translate:{}px {}px;rotate:{}deg;scale:{flip} 1;background:color-mix(in oklab,var(--series-{}) 28%,var(--card))",
        shape.x, shape.y, shape.turn, shape.series
    )
}

fn flip_of(is_flipped: bool) -> i32 {
    match is_flipped {
        true => -1,
        false => 1,
    }
}

fn picked_class_of(is_picked: bool) -> &'static str {
    if is_picked {
        return PICKED;
    }
    ""
}

fn brought_forward(shapes: &mut [Shape], name: &str) {
    let last = shapes.len().saturating_sub(1);
    let place = shapes.iter().position(|shape| shape.name == name);
    let Some(place) = place.filter(|place| *place < last) else {
        return;
    };
    shapes.swap(place, place + 1);
}

fn sent_backward(shapes: &mut [Shape], name: &str) {
    let place = shapes.iter().position(|shape| shape.name == name);
    let Some(place) = place.filter(|place| *place > 0) else {
        return;
    };
    shapes.swap(place, place - 1);
}

fn summary_of(shapes: &[Shape], name: &str) -> String {
    let place = shapes.iter().position(|shape| shape.name == name);
    let place = place.unwrap_or_default() + 1;
    let count = shapes.len();
    format!("{name}, layer {place} of {count}")
}

#[component]
pub fn Menubar02() -> impl IntoView {
    let shapes = RwSignal::new(first_shapes());
    let picked = RwSignal::new("Middle");
    let has_grid = RwSignal::new(true);
    let change = move |edit: fn(&mut Shape)| {
        shapes.update(|shapes| {
            let name = picked.get_untracked();
            let found = shapes.iter_mut().find(|shape| shape.name == name);
            if let Some(shape) = found {
                edit(shape);
            }
        });
    };
    let paint = move |series: String| {
        shapes.update(|shapes| {
            let name = picked.get_untracked();
            let found = shapes.iter_mut().find(|shape| shape.name == name);
            if let Some(shape) = found {
                shape.series = series;
            }
        });
    };
    let series = Memo::new(move |_| {
        let name = picked.get();
        let listed = shapes.get();
        let current = listed.into_iter().find(|shape| shape.name == name);
        current.map(|shape| shape.series)
    });
    let series = MaybeProp::derive(move || series.get());
    let is_front = Signal::derive(move || {
        let name = picked.get();
        shapes.with(|shapes| shapes.last().is_some_and(|shape| shape.name == name))
    });
    let is_back = Signal::derive(move || {
        let name = picked.get();
        shapes.with(|shapes| shapes.first().is_some_and(|shape| shape.name == name))
    });
    let summary = move || shapes.with(|shapes| summary_of(shapes, picked.get()));
    let grid_style = move || has_grid.get().then_some(GRID);
    let row = move |shape: Shape| {
        let name = shape.name;
        let is_picked = move || picked.get() == name;
        let style = move || {
            let listed = shapes.get();
            let current = listed.into_iter().find(|shape| shape.name == name);
            current.map(|shape| style_of(&shape)).unwrap_or_default()
        };
        view! {
            <button
                type="button"
                aria-pressed=move || is_picked().to_string()
                class=move || cn(&[SHAPE, picked_class_of(is_picked())])
                style=style
                on:click=move |_| picked.set(name)
            >
                {name}
            </button>
        }
    };
    view! {
        <div class=FRAME>
            <Menubar label="Shape editor" class="bg-transparent shadow-none ring-0">
                <MenubarMenu value="arrange" label="Arrange">
                    <MenubarItem
                        disabled=is_front
                        on_click=move |_: ev::MouseEvent| {
                            shapes.update(|shapes| brought_forward(shapes, picked.get_untracked()))
                        }
                    >
                        "Bring forward"
                    </MenubarItem>
                    <MenubarItem
                        disabled=is_back
                        on_click=move |_: ev::MouseEvent| {
                            shapes.update(|shapes| sent_backward(shapes, picked.get_untracked()))
                        }
                    >
                        "Send backward"
                    </MenubarItem>
                    <MenubarSeparator />
                    <MenubarItem on_click=move |_: ev::MouseEvent| {
                        change(|shape| shape.x -= STEP)
                    }>"Move left"</MenubarItem>
                    <MenubarItem on_click=move |_: ev::MouseEvent| {
                        change(|shape| shape.x += STEP)
                    }>"Move right"</MenubarItem>
                </MenubarMenu>
                <MenubarMenu value="turn" label="Turn">
                    <MenubarItem on_click=move |_: ev::MouseEvent| change(|shape| shape.turn += 45)>
                        "Turn right"
                        <MenubarShortcut>"45 deg"</MenubarShortcut>
                    </MenubarItem>
                    <MenubarItem on_click=move |_: ev::MouseEvent| change(|shape| shape.turn -= 45)>
                        "Turn left"
                        <MenubarShortcut>"45 deg"</MenubarShortcut>
                    </MenubarItem>
                    <MenubarItem on_click=move |_: ev::MouseEvent| {
                        change(|shape| shape.is_flipped = !shape.is_flipped)
                    }>"Flip"</MenubarItem>
                </MenubarMenu>
                <MenubarMenu value="colour" label="Colour">
                    <MenubarRadioGroup
                        value=series
                        on_value_change=move |next: String| paint(next)
                    >
                        {SERIES
                            .into_iter()
                            .map(|(value, name)| {
                                view! {
                                    <MenubarRadioItem value=value>
                                        <span
                                            class="size-3 rounded-full"
                                            style=format!("background:var(--series-{value})")
                                        ></span>
                                        {name}
                                    </MenubarRadioItem>
                                }
                            })
                            .collect_view()}
                    </MenubarRadioGroup>
                </MenubarMenu>
                <MenubarMenu value="view" label="View">
                    <MenubarCheckboxItem
                        checked=has_grid
                        on_checked_change=move |next: bool| has_grid.set(next)
                    >
                        "Dots"
                    </MenubarCheckboxItem>
                    <MenubarSeparator />
                    <MenubarItem on_click=move |_: ev::MouseEvent| {
                        shapes.set(first_shapes())
                    }>"Reset every shape"</MenubarItem>
                </MenubarMenu>
            </Menubar>
            <div class=BOARD style=grid_style>
                <For each=move || shapes.get() key=|shape| shape.name children=row />
            </div>
            <p aria-live="polite" class="text-muted-foreground px-3 py-1.5 text-xs">
                {summary}
            </p>
        </div>
    }
}
