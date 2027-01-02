use ndekoui_gpui::prelude::*;

use crate::components::ui::copy_button::CopyButton;

const INSTALL_COMMAND: &str = "npx shadcn@latest add https://ui.ndekocode.dev/r/run-01.json";

pub struct CopyButtonDemo {
    key: Key,
}

component!(CopyButtonDemo);
ndekoui_gpui::default_new!(CopyButtonDemo);

#[allow(dead_code)]
impl CopyButtonDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CopyButtonDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.04))
                    .flex()
                    .w_full()
                    .max_w_80()
                    .items_center()
                    .gap_2()
                    .rounded(theme().radius_md)
                    .py_1()
                    .pl_3()
                    .pr_1(),
            )
            .child(
                div()
                    .look(cn([
                        Look::new().font_family(MONO),
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .min_w_0()
                            .flex_1()
                            .truncate()
                            .font_family(MONO)
                            .text_xs()
                            .line_height(rems(1.0)),
                    ]))
                    .child(INSTALL_COMMAND),
            )
            .child(
                CopyButton::new()
                    .text(INSTALL_COMMAND)
                    .label("Copy the install command"),
            )
    }
}
