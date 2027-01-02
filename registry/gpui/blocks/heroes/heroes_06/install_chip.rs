use ndekoui_gpui::prelude::*;

use crate::components::ui::copy_button::CopyButton;

pub struct InstallChip {
    key: Key,
    command: &'static str,
}

component!(InstallChip);
ndekoui_gpui::default_new!(InstallChip);

#[allow(dead_code)]
impl InstallChip {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            command: "",
        }
    }

    pub fn command(mut self, command: &'static str) -> Self {
        self.command = command;
        self
    }
}

impl RenderOnce for InstallChip {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { command, .. } = self;

        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.04))
                    .flex()
                    .h_9()
                    .max_w_full()
                    .items_center()
                    .gap_2()
                    .rounded_full()
                    .pl_3p5()
                    .pr_1p5()
                    .font_family(MONO)
                    .text_size(px(13.0)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .select_none(),
                    )
                    .data("aria-hidden", true)
                    .child("$"),
            )
            .child(
                div()
                    .look(cn([
                        Look::new().font_family(MONO),
                        Look::new().min_w_0().truncate(),
                    ]))
                    .child(command),
            )
            .child(
                CopyButton::new()
                    .look(Look::new().rounded_full())
                    .text(command)
                    .label("Copy the install command"),
            )
    }
}
