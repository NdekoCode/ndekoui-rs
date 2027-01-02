use ndekoui_gpui::icons::SearchIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::input::Input;

/// How wide the field is when its bar has no width of its own: twenty letters and the paddings.
const BARE_WIDTH: Pixels = px(192.0);

const WIDTH_WITH_END: Pixels = px(222.0);

const ROOM_PIECES: u16 = 16;

/// Asks for `width` and gives it up in a narrow bar: pieces that can wrap ask for one of them.
fn natural_room(width: Pixels) -> impl IntoElement {
    let piece_width = width / f32::from(ROOM_PIECES);
    let pieces = (0..ROOM_PIECES).map(|_| div().h_0().w(piece_width));
    div().h_0().flex().flex_wrap().children(pieces)
}

fn end_padding_of(has_end: bool) -> Look {
    if has_end {
        return Look::new().pr_10();
    }
    Look::new()
}

pub struct SearchField {
    key: Key,
    end: Option<AnyElement>,
    look: Option<Look>,
    container_look: Option<Look>,
}

component!(SearchField);
ndekoui_gpui::default_new!(SearchField);

#[allow(dead_code)]
impl SearchField {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            end: None,
            look: None,
            container_look: None,
        }
    }

    pub fn end(mut self, end: impl IntoElement) -> Self {
        self.end = Some(end.into_any_element());
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }

    pub fn container_look(mut self, container_look: Look) -> Self {
        self.container_look = Some(container_look);
        self
    }
}

impl RenderOnce for SearchField {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            end,
            look,
            container_look,
            ..
        } = self;

        let has_end = end.is_some();
        let caller_container_looks = container_look.unwrap_or_default();
        let container_looks = cn([Look::new().relative().min_w_0(), caller_container_looks]);
        let mut natural_width = BARE_WIDTH;
        if has_end {
            natural_width = WIDTH_WITH_END;
        }
        let caller_looks = look.unwrap_or_default();
        let input_looks = cn([
            Look::new().peer("peer").pl_8(),
            end_padding_of(has_end),
            caller_looks,
        ]);
        div()
            .look(container_looks)
            .child(natural_room(natural_width))
            .child(
                Input::new()
                    .look(input_looks)
                    .r#type("search")
                    .placeholder("Search…")
                    .aria_label("Search"),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground.opacity(0.8))
                            .pointer_events_none()
                            .absolute()
                            .top_0()
                            .bottom_0()
                            .left_0()
                            .flex()
                            .items_center()
                            .pl_2p5()
                            .peer_data("peer", "disabled", |look| look.opacity(0.5)),
                    )
                    .data("aria-hidden", true)
                    .child(SearchIcon::new().look(Look::new().size_4())),
            )
            .when_some(end, |parent, end| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .absolute()
                                .top_0()
                                .bottom_0()
                                .right_0()
                                .flex()
                                .items_center()
                                .pr_1p5(),
                        )
                        .child(end),
                )
            })
    }
}
