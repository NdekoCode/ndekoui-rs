use dioxus::prelude::*;

use super::data::ShapeId;

fn shape_of(shape: ShapeId) -> Element {
    match shape {
        ShapeId::Orbit => rsx! {
            OrbitShape {}
        },
        ShapeId::Peaks => rsx! {
            PeaksShape {}
        },
        ShapeId::Stack => rsx! {
            StackShape {}
        },
        ShapeId::Petals => rsx! {
            PetalsShape {}
        },
        ShapeId::Arch => rsx! {
            ArchShape {}
        },
        ShapeId::Hexagon => rsx! {
            HexagonShape {}
        },
        ShapeId::Split => rsx! {
            SplitShape {}
        },
        ShapeId::Tiles => rsx! {
            TilesShape {}
        },
    }
}

#[component]
fn OrbitShape() -> Element {
    rsx! {
        circle {
            "cx": "12",
            "cy": "12",
            "r": "7.5",
            "fill": "none",
            "stroke-width": "2.5",
            class: "stroke-current",
        }
        circle {
            "cx": "18.5",
            "cy": "6",
            "r": "2.5",
            class: "fill-current",
        }
    }
}

#[component]
fn PeaksShape() -> Element {
    rsx! {
        path { "d": "M2 19 9 6l7 13Z", class: "fill-current" }
        path { "d": "m11 19 5.5-9 5.5 9Z", class: "fill-current" }
    }
}

#[component]
fn StackShape() -> Element {
    rsx! {
        rect {
            "x": "3",
            "y": "4",
            width: "18",
            height: "4",
            "rx": "2",
            class: "fill-current",
        }
        rect {
            "x": "5",
            "y": "10",
            width: "14",
            height: "4",
            "rx": "2",
            class: "fill-current",
        }
        rect {
            "x": "7",
            "y": "16",
            width: "10",
            height: "4",
            "rx": "2",
            class: "fill-current",
        }
    }
}

#[component]
fn PetalsShape() -> Element {
    rsx! {
        circle {
            "cx": "12",
            "cy": "7",
            "r": "4.5",
            class: "fill-current",
        }
        circle {
            "cx": "12",
            "cy": "17",
            "r": "4.5",
            class: "fill-current",
        }
        circle {
            "cx": "7",
            "cy": "12",
            "r": "4.5",
            class: "fill-current",
        }
        circle {
            "cx": "17",
            "cy": "12",
            "r": "4.5",
            class: "fill-current",
        }
    }
}

#[component]
fn ArchShape() -> Element {
    rsx! {
        path {
            "d": "M4 20V12a8 8 0 0 1 16 0v8h-4.5v-8a3.5 3.5 0 0 0-7 0v8Z",
            class: "fill-current",
        }
    }
}

#[component]
fn HexagonShape() -> Element {
    rsx! {
        path {
            "d": "M12 2.5 20.5 7.25v9.5L12 21.5l-8.5-4.75v-9.5Z",
            class: "fill-current",
        }
        path { "d": "M12 8 15.5 10v4L12 16l-3.5-2v-4Z", class: "fill-background" }
    }
}

#[component]
fn SplitShape() -> Element {
    rsx! {
        circle {
            "cx": "12",
            "cy": "12",
            "r": "8.5",
            "fill": "none",
            "stroke-width": "2",
            class: "stroke-current",
        }
        path { "d": "M12 3.5a8.5 8.5 0 0 1 0 17Z", class: "fill-current" }
    }
}

#[component]
fn TilesShape() -> Element {
    rsx! {
        rect {
            "x": "3",
            "y": "3",
            width: "8",
            height: "8",
            "rx": "2",
            class: "fill-current",
        }
        rect {
            "x": "13",
            "y": "3",
            width: "8",
            height: "8",
            "rx": "4",
            class: "fill-current",
        }
        rect {
            "x": "3",
            "y": "13",
            width: "8",
            height: "8",
            "rx": "4",
            class: "fill-current",
        }
        rect {
            "x": "13",
            "y": "13",
            width: "8",
            height: "8",
            "rx": "2",
            class: "fill-current",
        }
    }
}

#[component]
pub fn MarkShape(shape: ShapeId) -> Element {
    rsx! {
        svg {
            "viewBox": "0 0 24 24",
            "aria-hidden": "true",
            class: "size-6 shrink-0",
            {shape_of(shape)}
        }
    }
}
