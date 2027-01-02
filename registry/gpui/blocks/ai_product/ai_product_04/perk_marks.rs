use ndekoui_gpui::paint;
use ndekoui_gpui::prelude::*;

use super::data::PerkId;

pub struct PerkMark {
    key: Key,
    perk: PerkId,
    look: Look,
}

component!(PerkMark);

#[allow(dead_code)]
impl PerkMark {
    #[track_caller]
    pub fn new(perk: PerkId) -> Self {
        Self {
            key: Key::here(),
            perk,
            look: Look::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for PerkMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { perk, look, .. } = self;

        match perk {
            PerkId::Price => {
                paint::vector(24.0, 24.0)
                    .look(look)
                    .data("aria-hidden", true)
                    .shape(
                        paint::path(
                                "M3.5 12.2V5.5a2 2 0 0 1 2-2h6.7a2 2 0 0 1 1.4.6l6.3 6.3a2 2 0 0 1 0 2.8l-6.7 6.7a2 2 0 0 1-2.8 0l-6.3-6.3a2 2 0 0 1-.6-1.4Z",
                            )
                            .look(
                                cn([
                                    Look::new().stroke_width(px(1.75)),
                                    Look::new().using(|look, vars| look.stroke(vars.current())),
                                ]),
                            )
                            .attribute("fill", "none")
                            .attribute("stroke-linecap", "round")
                            .attribute("stroke-linejoin", "round"),
                    )
                    .shape(
                        paint::circle(8.2, 8.2, 1.3)
                            .look(
                                cn([
                                    Look::new().stroke_width(px(1.75)),
                                    Look::new().using(|look, vars| look.stroke(vars.current())),
                                ]),
                            )
                            .attribute("fill", "none")
                            .attribute("stroke-linecap", "round")
                            .attribute("stroke-linejoin", "round"),
                    )
                    .shape(
                        paint::path("m11 14 3-3")
                            .look(
                                cn([
                                    Look::new().stroke_width(px(1.75)),
                                    Look::new().using(|look, vars| look.stroke(vars.current())),
                                ]),
                            )
                            .attribute("fill", "none")
                            .attribute("stroke-linecap", "round")
                            .attribute("stroke-linejoin", "round"),
                    )
                    .into_any_element()
            }
            PerkId::Call => {
                paint::vector(24.0, 24.0)
                    .look(look)
                    .data("aria-hidden", true)
                    .shape(
                        paint::path(
                                "M20 11.5a7.5 7.5 0 0 1-11 6.6L4 19.5l1.4-4.4A7.5 7.5 0 1 1 20 11.5Z",
                            )
                            .look(
                                cn([
                                    Look::new().stroke_width(px(1.75)),
                                    Look::new().using(|look, vars| look.stroke(vars.current())),
                                ]),
                            )
                            .attribute("fill", "none")
                            .attribute("stroke-linecap", "round")
                            .attribute("stroke-linejoin", "round"),
                    )
                    .shape(
                        paint::path("M9 11.5h.01M12.5 11.5h.01M16 11.5h.01")
                            .look(
                                cn([
                                    Look::new().stroke_width(px(1.75)),
                                    Look::new().using(|look, vars| look.stroke(vars.current())),
                                ]),
                            )
                            .attribute("fill", "none")
                            .attribute("stroke-linecap", "round")
                            .attribute("stroke-linejoin", "round"),
                    )
                    .into_any_element()
            }
            PerkId::Credits => {
                paint::vector(24.0, 24.0)
                    .look(look)
                    .data("aria-hidden", true)
                    .shape(
                        paint::ellipse(12.0, 6.5, 6.5, 2.8)
                            .look(
                                cn([
                                    Look::new().stroke_width(px(1.75)),
                                    Look::new().using(|look, vars| look.stroke(vars.current())),
                                ]),
                            )
                            .attribute("fill", "none")
                            .attribute("stroke-linecap", "round")
                            .attribute("stroke-linejoin", "round"),
                    )
                    .shape(
                        paint::path(
                                "M5.5 6.5v5.2c0 1.5 2.9 2.8 6.5 2.8s6.5-1.3 6.5-2.8V6.5",
                            )
                            .look(
                                cn([
                                    Look::new().stroke_width(px(1.75)),
                                    Look::new().using(|look, vars| look.stroke(vars.current())),
                                ]),
                            )
                            .attribute("fill", "none")
                            .attribute("stroke-linecap", "round")
                            .attribute("stroke-linejoin", "round"),
                    )
                    .shape(
                        paint::path(
                                "M5.5 11.7v5.1c0 1.5 2.9 2.7 6.5 2.7s6.5-1.2 6.5-2.7v-5.1",
                            )
                            .look(
                                cn([
                                    Look::new().stroke_width(px(1.75)),
                                    Look::new().using(|look, vars| look.stroke(vars.current())),
                                ]),
                            )
                            .attribute("fill", "none")
                            .attribute("stroke-linecap", "round")
                            .attribute("stroke-linejoin", "round"),
                    )
                    .into_any_element()
            }
        }
    }
}
