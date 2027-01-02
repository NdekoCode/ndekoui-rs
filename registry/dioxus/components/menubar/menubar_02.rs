use dioxus::prelude::*;
use ndekoui_dioxus::cn;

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
        "translate:{}px {}px;rotate:{}deg;scale:{flip} 1;background-color:color-mix(in oklab,var(--series-{}) 28%,var(--card))",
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
pub fn Menubar02() -> Element {
    let mut shapes = use_signal(first_shapes);
    let mut picked = use_signal(|| "Middle");
    let mut has_grid = use_signal(|| true);
    let mut change = move |edit: fn(&mut Shape)| {
        let mut listed = shapes.write();
        let found = listed.iter_mut().find(|shape| shape.name == picked());
        if let Some(shape) = found {
            edit(shape);
        }
    };
    let mut paint = move |series: String| {
        let mut listed = shapes.write();
        let found = listed.iter_mut().find(|shape| shape.name == picked());
        if let Some(shape) = found {
            shape.series = series;
        }
    };
    let listed = shapes.cloned();
    let current = listed.iter().find(|shape| shape.name == picked());
    let series = current
        .map(|shape| shape.series.clone())
        .unwrap_or_default();
    let is_front = listed.last().is_some_and(|shape| shape.name == picked());
    let is_back = listed.first().is_some_and(|shape| shape.name == picked());
    let summary = summary_of(&listed, picked());
    let grid_style = has_grid().then_some(GRID);
    rsx! {
        div { class: FRAME,
            Menubar { label: "Shape editor", class: "bg-transparent shadow-none ring-0",
                MenubarMenu { value: "arrange", label: "Arrange",
                    MenubarItem {
                        disabled: is_front,
                        onclick: move |_| brought_forward(&mut shapes.write(), picked()),
                        "Bring forward"
                    }
                    MenubarItem {
                        disabled: is_back,
                        onclick: move |_| sent_backward(&mut shapes.write(), picked()),
                        "Send backward"
                    }
                    MenubarSeparator {}
                    MenubarItem { onclick: move |_| change(|shape| shape.x -= STEP), "Move left" }
                    MenubarItem { onclick: move |_| change(|shape| shape.x += STEP), "Move right" }
                }
                MenubarMenu { value: "turn", label: "Turn",
                    MenubarItem { onclick: move |_| change(|shape| shape.turn += 45),
                        "Turn right"
                        MenubarShortcut { "45 deg" }
                    }
                    MenubarItem { onclick: move |_| change(|shape| shape.turn -= 45),
                        "Turn left"
                        MenubarShortcut { "45 deg" }
                    }
                    MenubarItem { onclick: move |_| change(|shape| shape.is_flipped = !shape.is_flipped),
                        "Flip"
                    }
                }
                MenubarMenu { value: "colour", label: "Colour",
                    MenubarRadioGroup {
                        value: series,
                        on_value_change: move |next: String| paint(next),
                        for (value , name) in SERIES {
                            MenubarRadioItem { key: "{value}", value,
                                span {
                                    class: "size-3 rounded-full",
                                    style: "background:var(--series-{value})",
                                }
                                "{name}"
                            }
                        }
                    }
                }
                MenubarMenu { value: "view", label: "View",
                    MenubarCheckboxItem {
                        checked: has_grid(),
                        on_checked_change: move |next: bool| has_grid.set(next),
                        "Dots"
                    }
                    MenubarSeparator {}
                    MenubarItem { onclick: move |_| shapes.set(first_shapes()), "Reset every shape" }
                }
            }
            div { class: BOARD, style: grid_style,
                for shape in listed {
                    button {
                        key: "{shape.name}",
                        r#type: "button",
                        aria_pressed: "{shape.name == picked()}",
                        class: cn(&[SHAPE, picked_class_of(shape.name == picked())]),
                        style: style_of(&shape),
                        onclick: move |_| picked.set(shape.name),
                        "{shape.name}"
                    }
                }
            }
            p { "aria-live": "polite", class: "text-muted-foreground px-3 py-1.5 text-xs", "{summary}" }
        }
    }
}
