use ndekoui_gpui::icons::{FolderIcon, FolderOpenIcon, Icon};
use ndekoui_gpui::prelude::*;

fn layer_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .size_4()
        .transition(Moves::OPACITY | Moves::MOVE, 150, Curve::OutStrong)
        .row_start(1)
        .col_start(1)
}

fn gone_when_open_look() -> Look {
    Look::new().in_data("aria-expanded", |look| {
        look.scale(0.6).opacity(0.0).blur(px(2.0))
    })
}

fn gone_when_closed_look() -> Look {
    Look::new().unless_in_data("aria-expanded", |look| {
        look.scale(0.6).opacity(0.0).blur(px(2.0))
    })
}

fn leaf_look() -> Look {
    Look::new().text_color(theme().muted_foreground).size_4()
}

pub fn opening_glyph(closed: Icon, open: Icon) -> AnyElement {
    let closed_look = cn([layer_look(), gone_when_open_look()]);
    let open_look = cn([layer_look(), gone_when_closed_look()]);
    div()
        .look(Look::new().grid().flex_shrink_0())
        .child(closed.draw().look(closed_look).into_any_element())
        .child(open.draw().look(open_look).into_any_element())
        .into_any_element()
}

pub fn folder_glyph() -> AnyElement {
    opening_glyph(FolderIcon, FolderOpenIcon)
}

pub fn entry_glyph(is_folder: bool, leaf: Icon) -> AnyElement {
    if is_folder {
        return folder_glyph();
    }
    leaf.draw().look(leaf_look()).into_any_element()
}
