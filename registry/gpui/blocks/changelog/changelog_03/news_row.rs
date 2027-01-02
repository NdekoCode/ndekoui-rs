use ndekoui_gpui::css::css_color;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::recipes::focus_ring;
use crate::components::ui::chip::Chip;

use super::data::{Note, kind_style_of};

fn link_look() -> Look {
    Look::new()
        .flex()
        .items_start()
        .gap_3()
        .rounded(theme().radius_md)
        .px_2p5()
        .py_2p5()
        .transition(Moves::COLORS, 100, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.04)))
}

fn dot_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .size_2()
        .rounded_full()
        .transition(Moves::MOVE | Moves::OPACITY, 200, Curve::OutStrong)
}

fn title_look() -> Look {
    Look::new()
        .min_w_0()
        .flex_1()
        .truncate()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 200, Curve::Default)
}

fn dot_of(is_unread: bool) -> Look {
    if is_unread {
        return Look::new().scale(1.0).opacity(1.0);
    }
    Look::new().scale(0.0).opacity(0.0)
}

fn title_tone_of(is_unread: bool) -> Look {
    if is_unread {
        return Look::new()
            .font_weight(FontWeight::MEDIUM)
            .text_color(theme().foreground);
    }
    Look::new().text_color(theme().muted_foreground)
}

pub struct NewsRow {
    key: Key,
    note: Note,
    is_unread: bool,
    is_pressed: bool,
    on_read: EventHandler<&'static str>,
}

component!(NewsRow);

#[allow(dead_code)]
impl NewsRow {
    #[track_caller]
    pub fn new(note: Note) -> Self {
        Self {
            key: Key::here(),
            note,
            is_unread: false,
            is_pressed: false,
            on_read: Callback::new(|_| {}),
        }
    }

    pub fn is_unread(mut self, is_unread: bool) -> Self {
        self.is_unread = is_unread;
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn on_read(mut self, on_read: impl Fn(&'static str) + 'static) -> Self {
        self.on_read = Callback::new(on_read);
        self
    }
}

impl RenderOnce for NewsRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            note,
            is_unread,
            is_pressed,
            on_read,
            ..
        } = self;

        let kind = kind_style_of(note.kind);
        let pressed_look = pressed_quiet_of(is_pressed);
        let own_link_look = cn([link_look(), pressed_look, focus_ring()]);
        let own_dot_look = dot_of(is_unread);
        let own_dot_look = cn([dot_look(), own_dot_look]);
        let tone = title_tone_of(is_unread);
        let own_title_look = cn([title_look(), tone]);
        div().child(
            html::anchor()
                .look(own_link_look)
                .href(note.href)
                .on_click({
                    let note = note.clone();
                    move |_| on_read.call(note.id)
                })
                .child(
                    div()
                        .look(
                            Look::new()
                                .mt(px(7.0))
                                .flex()
                                .size_2()
                                .flex_shrink_0()
                                .items_center()
                                .justify_center(),
                        )
                        .child(div().look(own_dot_look)),
                )
                .child(
                    div()
                        .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_0p5())
                        .child(
                            div()
                                .look(Look::new().flex().items_baseline().gap_2())
                                .child(div().look(own_title_look).child(note.title).when(
                                    is_unread,
                                    |parent| {
                                        parent.child(
                                            div().look(Look::new().sr_only()).child(", unread"),
                                        )
                                    },
                                ))
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .flex_shrink_0()
                                                .text_xs()
                                                .line_height(rems(1.0))
                                                .tabular(),
                                        )
                                        .child(note.date),
                                ),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .line_clamp(1)
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child(note.summary),
                        ),
                )
                .child(
                    Chip::new()
                        .look(
                            Look::new()
                                .mt_0p5()
                                .hidden()
                                .at_container(px(384.0), |look| look.flex()),
                        )
                        .color(css_color(kind.color))
                        .child(kind.label),
                ),
        )
    }
}
