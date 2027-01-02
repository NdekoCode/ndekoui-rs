use ndekoui_gpui::icons::{LayersIcon, RedoIcon, SlidersIcon, UndoIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::dom::focus_later;
use super::store::{Store, act};

fn open_layers(store: Store) {
    act(store, |studio| studio.are_layers_open = true);
    focus_later("[data-sheet-close=\"layers\"]");
}

fn open_panel(store: Store) {
    act(store, |studio| studio.is_panel_open = true);
    focus_later("[data-sheet-close=\"properties\"]");
}

pub struct TopBar {
    key: Key,
    store: Store,
}

component!(TopBar);

#[allow(dead_code)]
impl TopBar {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
        }
    }
}

impl RenderOnce for TopBar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, .. } = self;

        let studio = store.read();
        div()
            .look(
                Look::new()
                    .bg(theme().sidebar)
                    .flex()
                    .h_12()
                    .flex_shrink_0()
                    .items_center()
                    .gap_1()
                    .px_2()
                    .at_container(px(1024.0), |look| look.px_3()),
            )
            .child(
                Button::new()
                    .look(Look::new().at_container(px(1024.0), |look| look.hidden()))
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label("Open the layers")
                    .data("sheet-open=layers", true)
                    .on_click({
                        let store = store.clone();
                        move |_| open_layers(store)
                    })
                    .child(LayersIcon::new()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .min_w_0()
                            .flex_1()
                            .truncate()
                            .px_1p5()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::SEMIBOLD),
                    )
                    .child("Valley walk poster"),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label("Undo")
                    .disabled(!studio.can_undo())
                    .on_click({
                        let store = store.clone();
                        move |_| act(store, |studio| studio.undo())
                    })
                    .child(UndoIcon::new()),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label("Redo")
                    .disabled(!studio.can_redo())
                    .on_click({
                        let store = store.clone();
                        move |_| act(store, |studio| studio.redo())
                    })
                    .child(RedoIcon::new()),
            )
            .child(
                Button::new()
                    .look(Look::new().at_container(px(1024.0), |look| look.hidden()))
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label("Edit the selection")
                    .data("sheet-open=properties", true)
                    .on_click(move |_| open_panel(store))
                    .child(SlidersIcon::new()),
            )
    }
}
