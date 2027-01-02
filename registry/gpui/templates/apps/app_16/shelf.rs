use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::XIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar_art::AvatarArt;

use super::model::{Keepsake, Studio};

fn picture_look() -> Look {
    Look::new()
        .block()
        .cursor_pointer()
        .rounded_full()
        .transition(Moves::MOVE, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .active(|look| look.scale(0.97))
        .motion_reduce(|look| look.no_transition())
}

fn remove_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .text_color(theme().muted_foreground)
        .absolute()
        .top_neg_1()
        .right_neg_1()
        .flex()
        .size_5()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded_full()
        .transition(Moves::OPACITY | Moves::COLORS, 150, Curve::Default)
        .opacity(0.0)
        .group_focus_within("group", |look| look.opacity(1.0))
        .group_hover("group", |look| look.opacity(1.0))
        .hover(|look| look.text_color(theme().foreground))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .svg_look(|look| look.size_3())
}

struct Kept {
    key: Key,
    kept: Keepsake,
    studio: Signal<Studio>,
}

component!(Kept);

impl Kept {
    #[track_caller]
    pub fn new(kept: Keepsake, studio: Signal<Studio>) -> Self {
        Self {
            key: Key::here(),
            kept,
            studio,
        }
    }
}

impl RenderOnce for Kept {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { kept, studio, .. } = self;

        let studio = studio;
        let id = kept.id;
        let name = kept.art.seed.clone();
        div()
            .look(
                Look::new()
                    .group("group")
                    .relative()
                    .flex_shrink_0()
                    .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
                    .motion_reduce(|look| look.no_transition())
                    .starting(|look| look.scale(0.9).opacity(0.0)),
            )
            .child(
                html::button()
                    .look(picture_look())
                    .aria_label(format!("Go back to {name}"))
                    .on_click({
                        let id = id.clone();
                        let studio = studio.clone();
                        move |_| studio.write().take(id)
                    })
                    .child(
                        AvatarArt::new()
                            .look(Look::new().size_12())
                            .options(kept.art),
                    ),
            )
            .child(
                html::button()
                    .look(remove_look())
                    .aria_label(format!("Remove {name} from the shelf"))
                    .on_click(move |_| studio.write().drop_kept(id))
                    .child(XIcon::new()),
            )
    }
}

pub struct Shelf {
    key: Key,
    studio: Signal<Studio>,
}

component!(Shelf);

#[allow(dead_code)]
impl Shelf {
    #[track_caller]
    pub fn new(studio: Signal<Studio>) -> Self {
        Self {
            key: Key::here(),
            studio,
        }
    }
}

impl RenderOnce for Shelf {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { studio, .. } = self;

        let shelf = studio.read().shelf.clone();
        let is_empty = shelf.is_empty();
        div()
            .look(
                Look::new()
                    .flex()
                    .flex_shrink_0()
                    .items_center()
                    .gap_4()
                    .px_4()
                    .py_3(),
            )
            .role(Role::Region)
            .aria_label("Shelf")
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex_shrink_0()
                            .text_xs()
                            .line_height(rems(1.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Shelf"),
            )
            .map(|parent| {
                if is_empty {
                    return parent.child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .h(rems(3.5))
                                    .items_center()
                                    .text_size(px(13.0)),
                            )
                            .child("Keep a drawing to find it here."),
                    );
                }
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .min_w_0()
                                .flex_1()
                                .gap_3()
                                .overflow_x_scroll()
                                .p_1p5(),
                        )
                        .role(Role::List)
                        .children(
                            shelf.into_iter().map(|kept| {
                                Kept::new(kept.clone(), studio).key(kept.id.to_string())
                            }),
                        ),
                )
            })
    }
}
