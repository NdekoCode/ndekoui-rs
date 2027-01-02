use ndekoui_gpui::prelude::*;

pub fn marker_row_look() -> Look {
    Look::new().group_data("timeline", "orientation=vertical", |look| {
        look.using(|look, vars| look.ml(vars.px("marker") + px(16.0)))
    })
}

pub fn marker_look() -> Look {
    Look::new()
        .flex()
        .using(|look, vars| look.size(vars.px("marker")))
        .items_center()
        .justify_center()
        .group_data("timeline", "orientation=vertical", |look| {
            look.using(|look, vars| look.left(-(vars.px("marker") * 0.5) + px(-16.0)))
        })
}

pub fn marker_rail_look() -> Look {
    Look::new().group_data("timeline", "orientation=vertical", |look| {
        look.using(|look, vars| {
            look.left(-(vars.px("marker") * 0.5) + px(-16.0))
                .h_calc(1.0, -vars.px("marker") + px(-4.0))
                .translate_y(vars.px("marker") + px(2.0))
        })
    })
}
