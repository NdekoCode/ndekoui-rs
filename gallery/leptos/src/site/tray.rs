use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{Icon, IconProps};

use super::tray_style::{
    CORNER_FIELD, CORNER_ICON, CORNER_SQUARES, CORNER_TILES, TRAY, TRAY_CELL, TRAY_GRID,
};

#[component]
pub fn Tray(#[prop(optional)] class: &'static str, children: Children) -> impl IntoView {
    let classes = cn(&[TRAY, TRAY_GRID, class]);
    view! { <div class=classes>{children()}</div> }
}

#[component]
pub fn TrayCell(#[prop(optional)] class: &'static str, children: Children) -> impl IntoView {
    let classes = cn(&[TRAY_CELL, class]);
    view! { <div class=classes>{children()}</div> }
}

#[component]
pub fn CornerTiles(icon: Icon, #[prop(optional)] class: &'static str) -> impl IntoView {
    let classes = cn(&[CORNER_TILES, class]);
    let props = IconProps::builder().class("size-5").build();
    let glyph = icon(props);
    let square_of = |square: &'static str| view! { <span class=square></span> };
    let squares = CORNER_SQUARES.into_iter().map(square_of);
    view! {
        <span aria-hidden="true" class=classes>
            <span class=CORNER_FIELD>{squares.collect_view()}</span>
            <span class=CORNER_ICON>{glyph}</span>
        </span>
    }
}
