use ndekoui_gpui::prelude::*;

use crate::components::core::iphone::{Iphone, IphoneFinish, IphoneStatusBar};

#[derive(Clone)]
struct FinishOption {
    finish: IphoneFinish,
    label: &'static str,
    src: &'static str,
}

const FINISHES: [FinishOption; 3] = [
    FinishOption {
        finish: IphoneFinish::Natural,
        label: "Natural titanium",
        src: "/images/scenes/scene-03.svg",
    },
    FinishOption {
        finish: IphoneFinish::Black,
        label: "Black titanium",
        src: "/images/scenes/scene-04.svg",
    },
    FinishOption {
        finish: IphoneFinish::White,
        label: "White titanium",
        src: "/images/scenes/scene-06.svg",
    },
];

fn label_of(option: &FinishOption) -> String {
    let name = option.label.to_lowercase();
    format!("Phone in {name}")
}

pub struct IphoneFinishes {
    key: Key,
}

component!(IphoneFinishes);
ndekoui_gpui::default_new!(IphoneFinishes);

#[allow(dead_code)]
impl IphoneFinishes {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for IphoneFinishes {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .grid()
                    .w_full()
                    .max_w(rems(42.0))
                    .grid_cols(3)
                    .gap_4()
                    .px_4()
                    .py_10()
                    .sm(|look| look.gap_8()),
            )
            .children(FINISHES.iter().map(|option| {
                div()
                    .id(option.label)
                    .look(Look::new().flex().flex_col().items_center().gap_3())
                    .child(
                        Iphone::new()
                            .finish(option.finish)
                            .image_src(option.src)
                            .status_bar(IphoneStatusBar::Dark)
                            .label(label_of(option)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(option.label),
                    )
            }))
    }
}
