use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::sortable::{Sortable, SortableLayout};
use crate::components::ui::switch::Switch;

fn frame_look() -> Look {
    Look::new()
        .bg(theme().background)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .min_w_0()
        .max_w(rems(42.0))
        .flex_col()
        .gap_3()
        .rounded(theme().radius_2xl)
        .p_3()
}

fn bar_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.7))
        .min_w_0()
        .flex_1()
        .origin(0.5, 1.0)
        .rounded_t_xs()
}

fn add_look() -> Look {
    Look::new()
        .hairline_border()
        .text_color(theme().muted_foreground)
        .h_8()
        .cursor_pointer()
        .rounded_full()
        .border_dashed()
        .px_3()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.05))
                .text_color(theme().foreground)
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Tile {
    name: &'static str,
    value: &'static str,
    note: &'static str,
    trend: [u32; 7],
}

const TILES: [Tile; 6] = [
    Tile {
        name: "Bread sold",
        value: "184",
        note: "loaves today",
        trend: [52, 60, 48, 70, 66, 88, 92],
    },
    Tile {
        name: "Oven time",
        value: "6 h 40",
        note: "since 4 am",
        trend: [80, 74, 78, 82, 70, 76, 84],
    },
    Tile {
        name: "Flour left",
        value: "92 kg",
        note: "about four days",
        trend: [100, 88, 76, 64, 90, 72, 58],
    },
    Tile {
        name: "Pre-orders",
        value: "27",
        note: "for tomorrow",
        trend: [30, 34, 28, 44, 52, 60, 48],
    },
    Tile {
        name: "Waste",
        value: "3%",
        note: "of the day before",
        trend: [40, 32, 36, 24, 20, 22, 16],
    },
    Tile {
        name: "Takings",
        value: "$1,120",
        note: "illustrative",
        trend: [55, 58, 62, 60, 74, 82, 86],
    },
];

const FIRST_SHOWN: usize = 4;

fn hidden_of(shown: &[Tile]) -> Vec<Tile> {
    let hidden = TILES.into_iter().filter(|tile| !shown.contains(tile));
    hidden.collect()
}

fn without(shown: &[Tile], name: &str) -> Vec<Tile> {
    let kept = shown.iter().filter(|tile| tile.name != name);
    kept.copied().collect()
}

fn hint_of(is_editing: bool) -> &'static str {
    if is_editing {
        return "Drag a tile by its handle, or focus the handle and press Space, then the arrow keys.";
    }
    "Turn on Arrange to move the tiles."
}

fn bar_style_of(value: u32) -> Look {
    Look::new().h(relative(value as f32 / 100.0))
}

struct TileBody {
    key: Key,
    tile: Tile,
    on_hide: Option<EventHandler<()>>,
}

component!(TileBody);

impl TileBody {
    #[track_caller]
    pub fn new(tile: Tile) -> Self {
        Self {
            key: Key::here(),
            tile,
            on_hide: None,
        }
    }

    pub fn on_hide(mut self, on_hide: impl Fn(()) + 'static) -> Self {
        self.on_hide = Some(Callback::new(on_hide));
        self
    }
}

impl RenderOnce for TileBody {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { tile, on_hide, .. } = self;

        div()
            .look(Look::new().flex().flex_col().gap_3().p_3())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_7()
                            .items_center()
                            .justify_between()
                            .gap_2(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(tile.name),
                    )
                    .when_some(on_hide, |parent, on_hide| {
                        parent.child(
                            Button::new()
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm)
                                .aria_label(format!("Hide {}", tile.name))
                                .on_click(move |_| on_hide.call(()))
                                .child("Hide"),
                        )
                    }),
            )
            .child(
                div()
                    .look(Look::new().flex().items_end().justify_between().gap_3())
                    .child(
                        div()
                            .look(Look::new().min_w_0())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_lg()
                                            .line_height(rems(1.75))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .tabular(),
                                    )
                                    .child(tile.value),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .truncate()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(tile.note),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .h_9()
                                    .w_16()
                                    .flex_shrink_0()
                                    .items_end()
                                    .gap_0p5(),
                            )
                            .data("aria-hidden", true)
                            .children(tile.trend.into_iter().enumerate().map(|(index, value)| {
                                div().id(index).look(cn([bar_look(), bar_style_of(value)]))
                            })),
                    ),
            )
    }
}

pub struct Sortable02 {
    key: Key,
}

component!(Sortable02);
ndekoui_gpui::default_new!(Sortable02);

#[allow(dead_code)]
impl Sortable02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Sortable02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let shown = use_signal(window, cx, || TILES[..FIRST_SHOWN].to_vec());
        let is_editing = use_signal(window, cx, || true);
        let hidden = hidden_of(&shown.read());
        let has_hidden = !hidden.is_empty();
        let hint = hint_of(is_editing());
        div()
            .look(frame_look())
            .role(Role::Region)
            .aria_label("Bakery overview")
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .px_1(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Bakery, this morning"),
                    )
                    .child(
                        html::label()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .text_size(px(13.0)),
                            )
                            .child("Arrange")
                            .child(Switch::new().checked(is_editing()).on_checked_change({
                                let is_editing = is_editing.clone();
                                move |next: bool| is_editing.set(next)
                            })),
                    ),
            )
            .map(|parent| {
                if is_editing() {
                    return parent.child(
                        Sortable::new()
                            .look(Look::new().grid_cols(1).sm(|look| look.grid_cols(2)))
                            .items(shown())
                            .layout(SortableLayout::Grid)
                            .has_handle(true)
                            .aria_label("Tiles")
                            .on_reorder({
                                let shown = shown.clone();
                                move |next: Vec<Tile>| shown.set(next)
                            })
                            .get_key(move |tile: Tile| tile.name.to_string())
                            .get_label(move |tile: Tile| tile.name.to_string())
                            .render_item(move |tile: Tile| {
                                TileBody::new(tile)
                                    .on_hide({
                                        let shown = shown.clone();
                                        move |_: ()| {
                                            let next = without(&shown.read(), tile.name);
                                            shown.set(next);
                                        }
                                    })
                                    .into_any_element()
                            }),
                    );
                }
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .grid()
                                .grid_cols(1)
                                .gap_3()
                                .sm(|look| look.grid_cols(2)),
                        )
                        .role(Role::List)
                        .children(shown.cloned().into_iter().map(|tile| {
                            div()
                                .id(tile.name)
                                .look(
                                    Look::new()
                                        .bg(theme().card)
                                        .ring(theme().hairline, theme().border)
                                        .rounded(theme().radius_xl)
                                        .shadow_css(&[BoxShadow::new(
                                            px(0.0),
                                            px(1.0),
                                            black().opacity(0.04),
                                        )
                                        .blur_radius(px(2.0))]),
                                )
                                .child(TileBody::new(tile))
                        })),
                )
            })
            .when(is_editing() && has_hidden, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .flex_wrap()
                                .gap_2()
                                .px_1()
                                .transition(Moves::OPACITY, 150, Curve::Default)
                                .starting(|look| look.opacity(0.0)),
                        )
                        .children(hidden.into_iter().map(|tile| {
                            html::button()
                                .key(tile.name)
                                .look(add_look())
                                .on_click({
                                    let shown = shown.clone();
                                    let tile = tile.clone();
                                    move |_| shown.write().push(tile)
                                })
                                .child(format!("Add {}", tile.name))
                        })),
                )
            })
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .px_1()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(hint),
            )
    }
}
