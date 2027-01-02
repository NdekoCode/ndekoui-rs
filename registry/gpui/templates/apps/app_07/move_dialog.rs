use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::FolderIcon;
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::count_of;
use crate::components::ui::dialog::{
    Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle,
};

use super::parts::move_selected;
use super::store::{Store, act};

fn choice_look() -> Look {
    Look::new()
        .flex()
        .h_9()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .rounded(theme().radius_md)
        .px_2()
        .text_left()
        .text_sm()
        .line_height(rems(1.25))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
        .disabled(|look| look.pointer_events_none().opacity(0.45))
}

fn indent_of(depth: usize) -> Look {
    Look::new().pl(px((depth as f64 + 0.5) as f32 * 16.0))
}

pub struct MoveDialog {
    key: Key,
    store: Store,
}

component!(MoveDialog);

#[allow(dead_code)]
impl MoveDialog {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
        }
    }
}

impl RenderOnce for MoveDialog {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, .. } = self;

        let cabinet = store.read();
        let items = count_of(cabinet.moving.len(), "item", None);
        Dialog::new()
            .open(cabinet.is_moving)
            .on_open_change({
                let store = store.clone();
                move |is_open: bool| act(store, |cabinet| cabinet.is_moving = is_open)
            })
            .child(
                DialogContent::new()
                    .look(Look::new().sm(|look| look.max_w_96()))
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_4())
                            .child(
                                DialogHeader::new()
                                    .child(DialogTitle::new().child(format!("Move {items}")))
                                    .child(
                                        DialogDescription::new()
                                            .child("Choose the folder to move to."),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .mx_neg_2()
                                            .flex()
                                            .max_h_72()
                                            .flex_col()
                                            .gap_px()
                                            .overflow_y_scroll()
                                            .p_1(),
                                    )
                                    .role(Role::List)
                                    .children(cabinet.folder_tree().into_iter().map(
                                        |(id, depth)| {
                                            div().id(id.to_string()).child(
                                                html::button()
                                                    .look(cn([choice_look(), indent_of(depth)]))
                                                    .disabled(!cabinet.can_move_to(id))
                                                    .on_click({
                                                        let id = id.clone();
                                                        let store = store.clone();
                                                        move |_| move_selected(store, id)
                                                    })
                                                    .child(
                                                        FolderIcon::new().look(
                                                            Look::new()
                                                                .text_color(theme().primary_ink)
                                                                .size_4()
                                                                .flex_shrink_0(),
                                                        ),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(Look::new().truncate())
                                                            .child(cabinet.name_of(id)),
                                                    ),
                                            )
                                        },
                                    )),
                            ),
                    ),
            )
    }
}
