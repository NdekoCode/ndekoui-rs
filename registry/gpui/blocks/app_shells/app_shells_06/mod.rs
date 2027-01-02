pub mod data;
pub mod inspector;
pub mod layers;
pub mod model;
pub mod stage;

use gpui::Role;
use ndekoui_gpui::icons::{SendIcon, UndoIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::toast;
use ndekoui_gpui::toast::ToastOptions;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::sidebar::{SidebarInset, SidebarProvider, SidebarSide, SidebarTrigger};

use self::inspector::Inspector;
use self::layers::LayersSidebar;
use self::model::Editor;
use self::stage::Stage;

struct StageBar {
    key: Key,
    editor: Signal<Editor>,
}

component!(StageBar);

impl StageBar {
    #[track_caller]
    pub fn new(editor: Signal<Editor>) -> Self {
        Self {
            key: Key::here(),
            editor,
        }
    }
}

impl RenderOnce for StageBar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { editor, .. } = self;

        let editor = editor;
        let name = editor.read().screen().name;
        let can_undo = editor.read().can_undo();
        div()
            .look(
                Look::new()
                    .flex()
                    .h_12()
                    .flex_shrink_0()
                    .items_center()
                    .gap_1()
                    .px_3(),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .disabled(!can_undo)
                    .on_click(move |_| editor.write().undo())
                    .child(UndoIcon::new())
                    .child("Undo"),
            )
            .child(
                Button::new()
                    .look(Look::new().ml_auto())
                    .size(ButtonSize::Sm)
                    .on_click(move |_| {
                        toast::success("Sent to 4 screens", ToastOptions::new().description(name));
                    })
                    .child(SendIcon::new())
                    .child("Send to screens"),
            )
            .child(
                SidebarTrigger::new()
                    .side(SidebarSide::Right)
                    .label("Toggle the inspector"),
            )
    }
}

pub struct AppShells06 {
    key: Key,
}

component!(AppShells06);
ndekoui_gpui::default_new!(AppShells06);

#[allow(dead_code)]
impl AppShells06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AppShells06 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let editor = use_signal(window, cx, Editor::new);
        let name = editor.read().screen().name;
        let message = editor.read().spoken.clone();
        div()
            .look(
                Look::new()
                    .bg(theme().background)
                    .text_color(theme().foreground)
                    .h(vh(100.0))
                    .w_full()
                    .overflow_hidden(),
            )
            .child(
                SidebarProvider::new()
                    .look(Look::new().h_full())
                    .child(LayersSidebar::new(editor))
                    .child(
                        SidebarInset::new()
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .h_12()
                                            .flex_shrink_0()
                                            .items_center()
                                            .gap_2()
                                            .px_3(),
                                    )
                                    .child(SidebarTrigger::new().label("Toggle screens and layers"))
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .min_w_0()
                                                    .truncate()
                                                    .text_sm()
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::SEMIBOLD),
                                            )
                                            .child(name),
                                    ),
                            )
                            .child(
                                SidebarProvider::new()
                                    .look(Look::new().min_h_0().flex_1())
                                    .shortcut(false)
                                    .child(
                                        SidebarInset::new()
                                            .look(Look::new().bg(theme().foreground.opacity(0.03)))
                                            .child(StageBar::new(editor))
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .flex()
                                                            .min_h_0()
                                                            .flex_1()
                                                            .items_center()
                                                            .overflow_y_scroll()
                                                            .p_4()
                                                            .sm(|look| look.p_8()),
                                                    )
                                                    .role(Role::Main)
                                                    .child(Stage::new(editor)),
                                            ),
                                    )
                                    .child(Inspector::new(editor)),
                            ),
                    ),
            )
            .child(LiveRegion::new().message(message))
    }
}
