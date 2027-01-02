use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::switch::Switch;

fn small_switch_look() -> Look {
    Look::new()
        .h_4()
        .w_6()
        .active(|look| {
            look.descendants("slot=switch-thumb", |look| {
                look.w_4()
                    .when_data("checked", |look| look.translate_x(rems(0.25)))
            })
        })
        .descendants("slot=switch-thumb", |look| {
            look.size_3()
                .when_data("checked", |look| look.translate_x(rems(0.5)))
        })
}

pub struct Switch02 {
    key: Key,
}

component!(Switch02);
ndekoui_gpui::default_new!(Switch02);

#[allow(dead_code)]
impl Switch02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Switch02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        div()
            .look(Look::new().flex().items_center().gap_2())
            .child(Switch::new().look(small_switch_look()).id(id.clone()))
            .child(
                Label::new()
                    .look(Look::new().sr_only())
                    .r#for(id)
                    .child("Compact mode"),
            )
    }
}
