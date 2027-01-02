use ndekoui_gpui::prelude::*;

use crate::components::ui::skeleton::Skeleton;

pub struct SkeletonDemo {
    key: Key,
}

component!(SkeletonDemo);
ndekoui_gpui::default_new!(SkeletonDemo);

#[allow(dead_code)]
impl SkeletonDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for SkeletonDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_4())
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_3())
                    .child(Skeleton::new().look(Look::new().size_10().rounded_full()))
                    .child(
                        div()
                            .look(Look::new().flex().flex_1().flex_col().gap_2())
                            .child(Skeleton::new().look(Look::new().h_3().w_3_4()))
                            .child(Skeleton::new().look(Look::new().h_3().w_1_2())),
                    ),
            )
            .child(Skeleton::new().look(Look::new().h_20().w_full().rounded(theme().radius_xl)))
    }
}
