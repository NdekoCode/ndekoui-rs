use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::copy_button::CopyButton;

pub fn code_tray_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.04))
        .rounded(theme().radius_lg)
}

fn code_look() -> Look {
    Look::new()
        .relative()
        .overflow_x_scroll()
        .py_2p5()
        .pl_3()
        .pr_10()
        .font_family(MONO)
        .text_size(px(12.5))
        .line_height(relative(1.625))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

pub struct CodeBlock {
    key: Key,
    code: &'static str,
}

component!(CodeBlock);
ndekoui_gpui::default_new!(CodeBlock);

#[allow(dead_code)]
impl CodeBlock {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            code: "",
        }
    }

    pub fn code(mut self, code: &'static str) -> Self {
        self.code = code;
        self
    }
}

impl RenderOnce for CodeBlock {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { code, .. } = self;

        let look = cn([code_tray_look(), code_look()]);
        div()
            .look(Look::new().relative())
            .child(
                html::tag()
                    .look(cn([Look::new().font_family(MONO), look]))
                    .tabindex(0)
                    .child(
                        div()
                            .look(Look::new().font_family(MONO).whitespace_nowrap())
                            .child(code),
                    ),
            )
            .child(
                CopyButton::new()
                    .look(Look::new().absolute().right_1p5().top_1p5())
                    .text(code)
                    .label("Copy the code"),
            )
    }
}
