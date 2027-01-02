use ndekoui_gpui::prelude::*;

pub fn settling_days_look() -> Look {
    Look::new().descendants("td", |look| {
        look.descendants("div", |look| {
            look.transition(
                Moves::COLORS | Moves::SIZE | Moves::SHADOW | Moves::MOVE,
                150,
                Curve::OutStrong,
            )
        })
        .descendants("pressed", |look| look.scale(0.9))
    })
}
