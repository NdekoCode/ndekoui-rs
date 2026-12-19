use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use super::data::{Direction, ShapeKind};

const TRIANGLE: &str = "polygon(50% 0, 100% 100%, 0 100%)";

const FRAME: &str = "@container relative block aspect-[4/3] w-full overflow-hidden";

fn shape_class_of(kind: ShapeKind) -> &'static str {
    match kind {
        ShapeKind::Circle => "rounded-full",
        ShapeKind::Square => "rounded-[12%]",
        ShapeKind::Triangle => "",
        ShapeKind::Arch => "rounded-t-full",
    }
}

fn background_of(color: &str) -> String {
    format!("background-color:{color}")
}

fn shape_style_of(kind: ShapeKind, color: &str) -> String {
    let background = background_of(color);
    if kind != ShapeKind::Triangle {
        return background;
    }
    format!("{background};clip-path:{TRIANGLE}")
}

#[component]
fn Shape(kind: ShapeKind, color: &'static str, class: &'static str) -> Element {
    let style = shape_style_of(kind, color);
    let classes = cn(&["absolute", shape_class_of(kind), class]);
    rsx! {
        span { "aria-hidden": "true", style, class: classes }
    }
}

/// A small composition of one direction: its type, two shapes and its four
/// colours. Sizes are in container units, so the same drawing holds at any
/// size and can grow from a tile into a brief.
#[component]
pub fn DirectionArt(direction: &'static Direction) -> Element {
    let [paper, ink, accent, soft] = &direction.swatches;
    let paper_style = background_of(paper.color);
    let ink_style = format!("color:{}", ink.color);
    let type_class = cn(&[
        "absolute start-[8cqw] top-[6cqw] text-[30cqw] leading-none font-semibold",
        direction.display.class(),
    ]);
    rsx! {
        span { "aria-hidden": "true", style: paper_style, class: FRAME,
            span { style: ink_style, class: type_class, "Aa" }
            Shape {
                kind: direction.shapes[0],
                color: accent.color,
                class: "end-[24cqw] top-[10cqw] size-[22cqw]",
            }
            Shape {
                kind: direction.shapes[1],
                color: soft.color,
                class: "end-[7cqw] top-[22cqw] size-[16cqw]",
            }
            span { class: "absolute inset-x-[8cqw] bottom-[8cqw] flex h-[11cqw] gap-[2cqw]",
                for swatch in direction.swatches.iter() {
                    span {
                        key: "{swatch.name}",
                        style: background_of(swatch.color),
                        class: "hairline-ring flex-1 rounded-[2cqw] ring-black/10",
                    }
                }
            }
        }
    }
}

#[component]
fn ResultFrame(direction: &'static Direction, children: Element) -> Element {
    let [paper, ..] = &direction.swatches;
    let style = background_of(paper.color);
    rsx! {
        span { "aria-hidden": "true", style, class: FRAME, {children} }
    }
}

#[component]
fn SplitResult(direction: &'static Direction) -> Element {
    let [_, _, accent, soft] = &direction.swatches;
    rsx! {
        ResultFrame { direction,
            span {
                style: background_of(accent.color),
                class: "absolute inset-y-0 end-0 w-[46%]",
            }
            Shape {
                kind: direction.shapes[0],
                color: soft.color,
                class: "end-[10cqw] top-[22cqw] size-[28cqw]",
            }
        }
    }
}

#[component]
fn TypeResult(direction: &'static Direction) -> Element {
    let [_, ink, accent, _] = &direction.swatches;
    let ink_style = format!("color:{}", ink.color);
    let type_class = cn(&[
        "absolute start-[10cqw] top-[12cqw] text-[40cqw] leading-none font-semibold",
        direction.display.class(),
    ]);
    rsx! {
        ResultFrame { direction,
            span { style: ink_style, class: type_class, "Ab" }
            span {
                style: background_of(accent.color),
                class: "absolute inset-x-[10cqw] bottom-[12cqw] h-[5cqw] rounded-full",
            }
        }
    }
}

#[component]
fn PosterResult(direction: &'static Direction) -> Element {
    let [_, ink, accent, soft] = &direction.swatches;
    rsx! {
        ResultFrame { direction,
            span {
                style: background_of(accent.color),
                class: "absolute inset-x-[14cqw] top-[10cqw] bottom-0 rounded-t-full",
            }
            span {
                style: background_of(soft.color),
                class: "absolute start-[26cqw] top-[34cqw] size-[22cqw] rounded-full",
            }
            span {
                style: background_of(ink.color),
                class: "absolute inset-x-0 bottom-0 h-[10cqw]",
            }
        }
    }
}

#[component]
fn GridResult(direction: &'static Direction) -> Element {
    let [_, ink, accent, soft] = &direction.swatches;
    let colors = [accent.color, ink.color, soft.color, accent.color];
    rsx! {
        ResultFrame { direction,
            span { class: "absolute inset-[10cqw] grid grid-cols-2 gap-[3cqw]",
                for (index, color) in colors.iter().enumerate() {
                    span {
                        key: "{index}",
                        style: background_of(color),
                        class: "rounded-[4cqw]",
                    }
                }
            }
        }
    }
}

#[component]
fn BarsResult(direction: &'static Direction) -> Element {
    let [_, ink, accent, soft] = &direction.swatches;
    rsx! {
        ResultFrame { direction,
            span { class: "absolute inset-x-[10cqw] bottom-[10cqw] flex h-[50cqw] items-end gap-[3cqw]",
                span {
                    style: background_of(soft.color),
                    class: "h-[40%] flex-1 rounded-[2cqw]",
                }
                span {
                    style: background_of(accent.color),
                    class: "h-[100%] flex-1 rounded-[2cqw]",
                }
                span {
                    style: background_of(ink.color),
                    class: "h-[65%] flex-1 rounded-[2cqw]",
                }
            }
        }
    }
}

#[component]
fn RingResult(direction: &'static Direction) -> Element {
    let [_, ink, accent, _] = &direction.swatches;
    let ring_style = format!("border-color:{}", accent.color);
    rsx! {
        ResultFrame { direction,
            span {
                style: ring_style,
                class: "absolute start-[28cqw] top-[10cqw] size-[44cqw] rounded-full border-[7cqw]",
            }
            span {
                style: background_of(ink.color),
                class: "absolute start-[50cqw] top-[32cqw] size-[10cqw] rounded-full",
            }
        }
    }
}

/// The number of result drawings; the options take them in turn.
const RESULT_ARTS: usize = 6;

/// One generated option: the drawing at `index`, in the direction's
/// colours.
#[component]
pub fn ResultDrawing(direction: &'static Direction, index: usize) -> Element {
    let art = index % RESULT_ARTS;
    match art {
        0 => rsx! {
            SplitResult { direction }
        },
        1 => rsx! {
            TypeResult { direction }
        },
        2 => rsx! {
            PosterResult { direction }
        },
        3 => rsx! {
            GridResult { direction }
        },
        4 => rsx! {
            BarsResult { direction }
        },
        _ => rsx! {
            RingResult { direction }
        },
    }
}
