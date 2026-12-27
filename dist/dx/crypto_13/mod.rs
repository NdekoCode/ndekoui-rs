use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::HeartIcon;

use crate::components::crypto_13::parts::panel::{DetailRow, EmptyNote, Panel};
use crate::components::crypto_13::parts::wallet::network_of;
use crate::components::mesh::mesh_of;
use crate::components::words::count_of;
use crate::components::button::{Button, ButtonVariant};
use crate::components::dialog::{
    Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle,
};
use crate::components::segments::{Segment, Segments};
use crate::components::token_mark::{TokenMark, TokenMarkSize};

const ART: &str = "mesh-fill hairline-ring block aspect-square w-full ring-black/10 ring-inset";

const HEART: &str = "bg-card/85 text-muted-foreground aria-pressed:text-destructive-ink focus-visible:ring-ring/40 absolute end-2 top-2 flex size-7 cursor-pointer items-center justify-center rounded-md outline-none transition-[scale,color] duration-150 focus-visible:ring-[3px] active:scale-90 aria-pressed:[&>svg]:fill-current [&>svg]:size-3.5";

const TILE: &str = "group/tile focus-visible:ring-ring/25 flex w-full cursor-pointer flex-col gap-2 rounded-xl text-start outline-none focus-visible:ring-[3px]";

#[derive(Debug, PartialEq)]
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

fn art_style_of(piece: &Piece) -> String {
    mesh_of(piece.id).css()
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

#[component]
fn PieceTile(
    piece: &'static Piece,
    is_loved: bool,
    on_open: EventHandler<&'static str>,
    on_love: EventHandler<&'static str>,
) -> Element {
    rsx! {
        li { class: "relative transition-opacity duration-200 starting:opacity-0",
            button {
                r#type: "button",
                class: TILE,
                onclick: move |_| on_open.call(piece.id),
                span { "aria-hidden": "true", class: cn(&[ART, "rounded-lg"]), "data-slot": "mesh-tile", "data-seed": piece.id, style: art_style_of(piece) }
                span { class: "flex min-w-0 flex-col",
                    span { class: "truncate text-[13px] font-medium", "{piece.name}" }
                    span { class: "text-muted-foreground truncate text-xs", "{piece.collection}" }
                }
            }
            button {
                r#type: "button",
                aria_label: love_label_of(is_loved, piece.name),
                "aria-pressed": "{is_loved}",
                class: HEART,
                onclick: move |_| on_love.call(piece.id),
                HeartIcon {}
            }
        }
    }
}

#[component]
fn PieceDetails(piece: &'static Piece) -> Element {
    let network = network_of(piece.network);
    rsx! {
        span { "aria-hidden": "true", class: cn(&[ART, "mt-6 rounded-lg"]), "data-slot": "mesh-tile", "data-seed": piece.id, style: art_style_of(piece) }
        DialogHeader {
            DialogTitle { "{piece.name}" }
            DialogDescription { "{piece.collection}, edition {piece.edition}" }
        }
        dl { class: "grid grid-cols-3 gap-2",
            for (name, value) in piece.traits {
                div { key: "{name}", class: "bg-foreground/[0.04] flex min-w-0 flex-col rounded-lg px-2.5 py-2",
                    dt { class: "text-muted-foreground text-xs", "{name}" }
                    dd { class: "truncate text-[13px] font-medium", "{value}" }
                }
            }
        }
        DetailRow { label: "Network",
            span { class: "inline-flex items-center gap-1.5",
                TokenMark { seed: network.id, size: TokenMarkSize::Xs }
                "{network.name}"
            }
        }
    }
}

#[component]
pub fn Crypto13() -> Element {
    let mut view = use_signal(|| "all".to_string());
    let mut loved = use_signal(|| vec!["moss"]);
    let mut is_open = use_signal(|| false);
    let mut opened = use_signal(|| "low-tide");
    let only_loved = view() == "loved";
    let pieces = shown_pieces(only_loved, &loved());
    let is_empty = pieces.is_empty();
    let summary = count_of(pieces.len(), "piece", None);

    rsx! {
        Panel {
            title: "Collectibles",
            hint: summary,
            class: "@container max-w-2xl",
            action: rsx! {
                Segments {
                    value: view(),
                    segments: segments(),
                    label: "Pieces shown",
                    on_value_change: move |next: String| view.set(next),
                }
            },
            if is_empty {
                EmptyNote {
                    icon: rsx! {
                        HeartIcon {}
                    },
                    title: "No favourite yet",
                    hint: "Press the heart on a piece to keep it here.",
                    Button {
                        variant: ButtonVariant::Outline,
                        onclick: move |_| view.set("all".to_string()),
                        "See every piece"
                    }
                }
            } else {
                ul { class: "grid grid-cols-2 gap-3 @md:grid-cols-3",
                    for piece in pieces {
                        PieceTile {
                            key: "{piece.id}",
                            piece,
                            is_loved: loved().contains(&piece.id),
                            on_open: move |id: &'static str| {
                                opened.set(id);
                                is_open.set(true);
                            },
                            on_love: move |id: &'static str| {
                                let next = toggled(&loved(), id);
                                loved.set(next);
                            },
                        }
                    }
                }
            }
            Dialog {
                open: is_open(),
                on_open_change: move |next: bool| is_open.set(next),
                DialogContent { class: "max-w-sm",
                    PieceDetails { piece: piece_of(opened()) }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
