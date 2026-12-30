use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{Icon, IconProps};

use super::tray_style::{
    CORNER_FIELD, CORNER_ICON, CORNER_SQUARES, CORNER_TILES, TRAY, TRAY_CELL, TRAY_GRID,
};

#[component]
pub fn Tray(#[props(default)] class: &'static str, children: Element) -> Element {
    let classes = cn(&[TRAY, TRAY_GRID, class]);
    rsx! {
        div { class: classes, {children} }
    }
}

#[component]
pub fn TrayCell(#[props(default)] class: &'static str, children: Element) -> Element {
    let classes = cn(&[TRAY_CELL, class]);
    rsx! {
        div { class: classes, {children} }
    }
}

pub fn corner_tiles_of(icon: Icon, class: &'static str) -> Element {
    let classes = cn(&[CORNER_TILES, class]);
    let props = IconProps {
        class: Some("size-5".to_string()),
        ..Default::default()
    };
    let glyph = icon(props);
    rsx! {
        span { aria_hidden: "true", class: classes,
            span { class: CORNER_FIELD,
                for square in CORNER_SQUARES {
                    span { key: "{square}", class: square }
                }
            }
            span { class: CORNER_ICON, {glyph} }
        }
    }
}
