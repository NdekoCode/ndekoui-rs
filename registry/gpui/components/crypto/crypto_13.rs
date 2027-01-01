use gpui::Role;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::HeartIcon;
use ndekoui_gpui::prelude::*;

use crate::components::crypto::parts::panel::{DetailRow, EmptyNote, Panel};
use crate::components::crypto::parts::wallet::network_of;
use crate::components::lib::mesh::mesh_of;
use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::dialog::{
    Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle,
};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::token_mark::{TokenMark, TokenMarkSize};

fn art_look() -> Look {
    Look::new()
        .using(|look, vars| look.mesh_fill(vars.color_or("mesh", theme().primary)))
        .ring(theme().hairline, black().opacity(0.1))
        .block()
        .aspect_square()
        .w_full()
        .ring_inset()
}

fn heart_look() -> Look {
    Look::new()
        .bg(theme().card.opacity(0.85))
        .text_color(theme().muted_foreground)
        .absolute()
        .right_2()
        .top_2()
        .flex()
        .size_7()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .transition(Moves::MOVE | Moves::COLORS, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
        .active(|look| look.scale(0.9))
        .when_data("aria-pressed", |look| {
            look.text_color(theme().destructive_ink)
                .svg_look(|look| look.using(|look, vars| look.fill(vars.current())))
        })
        .svg_look(|look| look.size_3p5())
}

fn tile_look() -> Look {
    Look::new()
        .group("tile")
        .flex()
        .w_full()
        .cursor_pointer()
        .flex_col()
        .gap_2()
        .rounded(theme().radius_xl)
        .text_left()
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

#[derive(Debug, PartialEq, Clone)]
struct Piece {
    id: &'static str,
    name: &'static str,
    collection: &'static str,
    network: &'static str,
    edition: &'static str,
    traits: [(&'static str, &'static str); 3],
}

static PIECES: [Piece; 6] = [
    Piece {
        id: "low-tide",
        name: "Low tide, study 14",
        collection: "Shorelines",
        network: "tarnway",
        edition: "14 of 120",
        traits: [("Light", "Dawn"), ("Water", "Still"), ("Horizon", "Hidden")],
    },
    Piece {
        id: "salt-flat",
        name: "Salt flat, study 3",
        collection: "Shorelines",
        network: "tarnway",
        edition: "3 of 120",
        traits: [("Light", "Noon"), ("Water", "None"), ("Horizon", "Wide")],
    },
    Piece {
        id: "moss",
        name: "Moss under glass",
        collection: "Small gardens",
        network: "veldra",
        edition: "1 of 1",
        traits: [("Season", "Spring"), ("Depth", "Shallow"), ("Frame", "Oak")],
    },
    Piece {
        id: "fern",
        name: "Fern at night",
        collection: "Small gardens",
        network: "veldra",
        edition: "1 of 1",
        traits: [("Season", "Autumn"), ("Depth", "Deep"), ("Frame", "None")],
    },
    Piece {
        id: "kiln",
        name: "Kiln 0412",
        collection: "Fired",
        network: "lumeth",
        edition: "412 of 900",
        traits: [("Glaze", "Ash"), ("Heat", "High"), ("Crack", "Yes")],
    },
    Piece {
        id: "slip",
        name: "Slip 0077",
        collection: "Fired",
        network: "lumeth",
        edition: "77 of 900",
        traits: [("Glaze", "Bone"), ("Heat", "Low"), ("Crack", "No")],
    },
];

fn art_style_of(piece: &Piece) -> Look {
    mesh_of(piece.id).look()
}

fn piece_of(id: &str) -> &'static Piece {
    let piece = PIECES.iter().find(|piece| piece.id == id);
    piece.unwrap_or(&PIECES[0])
}

fn shown_pieces(only_loved: bool, loved: &[&'static str]) -> Vec<&'static Piece> {
    PIECES
        .iter()
        .filter(|piece| !only_loved || loved.contains(&piece.id))
        .collect()
}

fn toggled(loved: &[&'static str], id: &'static str) -> Vec<&'static str> {
    let mut next = loved.to_vec();
    let place = next.iter().position(|kept| *kept == id);
    match place {
        Some(place) => {
            next.remove(place);
        }
        None => next.push(id),
    }
    next
}

fn love_label_of(is_loved: bool, name: &str) -> String {
    if is_loved {
        return format!("Remove {name} from favourites");
    }
    format!("Add {name} to favourites")
}

fn segments() -> Vec<Segment> {
    vec![
        Segment::new("all", "All"),
        Segment::new("loved", "Favourites"),
    ]
}

struct PieceTile {
    key: Key,
    piece: &'static Piece,
    is_loved: bool,
    on_open: EventHandler<&'static str>,
    on_love: EventHandler<&'static str>,
}

component!(PieceTile);

impl PieceTile {
    #[track_caller]
    pub fn new(piece: &'static Piece) -> Self {
        Self {
            key: Key::here(),
            piece,
            is_loved: false,
            on_open: Callback::new(|_| {}),
            on_love: Callback::new(|_| {}),
        }
    }

    pub fn is_loved(mut self, is_loved: bool) -> Self {
        self.is_loved = is_loved;
        self
    }

    pub fn on_open(mut self, on_open: impl Fn(&'static str) + 'static) -> Self {
        self.on_open = Callback::new(on_open);
        self
    }

    pub fn on_love(mut self, on_love: impl Fn(&'static str) + 'static) -> Self {
        self.on_love = Callback::new(on_love);
        self
    }
}

impl RenderOnce for PieceTile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            piece,
            is_loved,
            on_open,
            on_love,
            ..
        } = self;

        div()
            .look(
                Look::new()
                    .relative()
                    .transition(Moves::OPACITY, 200, Curve::Default)
                    .starting(|look| look.opacity(0.0)),
            )
            .child(
                html::button()
                    .look(tile_look())
                    .on_click({
                        let piece = piece.clone();
                        move |_| on_open.call(piece.id)
                    })
                    .child(
                        html::tag()
                            .look(cn([
                                cn([art_look(), Look::new().rounded(theme().radius_lg)]),
                                art_style_of(piece),
                            ]))
                            .data("aria-hidden", true),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(piece.name),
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
                                    .child(piece.collection),
                            ),
                    ),
            )
            .child(
                html::button()
                    .look(heart_look())
                    .aria_label(love_label_of(is_loved, piece.name))
                    .aria_pressed(is_loved)
                    .on_click(move |_| on_love.call(piece.id))
                    .child(HeartIcon::new()),
            )
    }
}

struct PieceDetails {
    key: Key,
    piece: &'static Piece,
}

roots!(PieceDetails);

impl PieceDetails {
    #[track_caller]
    pub fn new(piece: &'static Piece) -> Self {
        Self {
            key: Key::here(),
            piece,
        }
    }
}

impl RenderRoots for PieceDetails {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { piece, .. } = self;

        let network = network_of(piece.network);
        Roots::new()
            .child(
                html::tag()
                    .look(cn([
                        cn([art_look(), Look::new().mt_6().rounded(theme().radius_lg)]),
                        art_style_of(piece),
                    ]))
                    .data("aria-hidden", true),
            )
            .child(
                DialogHeader::new()
                    .child(DialogTitle::new().child(piece.name))
                    .child(
                        DialogDescription::new()
                            .child(format!("{}, edition {}", piece.collection, piece.edition)),
                    ),
            )
            .child(
                div()
                    .look(Look::new().grid().grid_cols(3).gap_2())
                    .children(piece.traits.into_iter().map(|(name, value)| {
                        div()
                            .id(name)
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.04))
                                    .flex()
                                    .min_w_0()
                                    .flex_col()
                                    .rounded(theme().radius_lg)
                                    .px_2p5()
                                    .py_2(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(name),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(value),
                            )
                    })),
            )
            .child(
                DetailRow::new().label("Network").child(
                    div()
                        .look(Look::new().flex().items_center().gap_1p5())
                        .child(TokenMark::new().seed(network.id).size(TokenMarkSize::Xs))
                        .child(network.name),
                ),
            )
    }
}

pub struct Crypto13 {
    key: Key,
}

component!(Crypto13);
ndekoui_gpui::default_new!(Crypto13);

#[allow(dead_code)]
impl Crypto13 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Crypto13 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let view = use_signal(window, cx, || "all".to_string());
        let loved = use_signal(window, cx, || vec!["moss"]);
        let is_open = use_signal(window, cx, || false);
        let opened = use_signal(window, cx, || "low-tide");
        let only_loved = view() == "loved";
        let pieces = shown_pieces(only_loved, &loved());
        let is_empty = pieces.is_empty();
        let summary = count_of(pieces.len(), "piece", None);

        Panel::new()
            .look(Look::new().container().max_w(rems(42.0)))
            .title("Collectibles")
            .hint(summary)
            .action(
                Segments::new()
                    .value(view())
                    .segments(segments())
                    .label("Pieces shown")
                    .on_value_change({
                        let view = view.clone();
                        move |next: String| view.set(next)
                    })
                    .into_any_element(),
            )
            .map(|parent| {
                if is_empty {
                    return parent.child(
                        EmptyNote::new()
                            .icon(HeartIcon::new().into_any_element())
                            .title("No favourite yet")
                            .hint("Press the heart on a piece to keep it here.")
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Outline)
                                    .on_click(move |_| view.set("all".to_string()))
                                    .child("See every piece"),
                            ),
                    );
                }
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .grid()
                                .grid_cols(2)
                                .gap_3()
                                .at_container(px(448.0), |look| look.grid_cols(3)),
                        )
                        .role(Role::List)
                        .children(pieces.into_iter().map(|piece| {
                            PieceTile::new(piece)
                                .key(piece.id)
                                .is_loved(loved().contains(&piece.id))
                                .on_open({
                                    let is_open = is_open.clone();
                                    let opened = opened.clone();
                                    move |id: &'static str| {
                                        opened.set(id);
                                        is_open.set(true);
                                    }
                                })
                                .on_love({
                                    let loved = loved.clone();
                                    move |id: &'static str| {
                                        let next = toggled(&loved(), id);
                                        loved.set(next);
                                    }
                                })
                        })),
                )
            })
            .child(
                Dialog::new()
                    .open(is_open())
                    .on_open_change(move |next: bool| is_open.set(next))
                    .child(
                        DialogContent::new()
                            .look(Look::new().max_w_96())
                            .children(PieceDetails::new(piece_of(opened())).roots(window, cx)),
                    ),
            )
    }
}
