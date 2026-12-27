use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::HeartIcon;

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

fn piece_tile(
    piece: &'static Piece,
    loved: RwSignal<Vec<&'static str>>,
    on_open: Callback<&'static str>,
) -> impl IntoView {
    let is_loved = move || loved.get().contains(&piece.id);
    let love = move |_| {
        let next = toggled(&loved.get_untracked(), piece.id);
        loved.set(next);
    };
    view! {
        <li class="relative transition-opacity duration-200 starting:opacity-0">
            <button type="button" class=TILE on:click=move |_| on_open.run(piece.id)>
                <span
                    aria-hidden="true"
                    class=cn(&[ART, "rounded-lg"])
                    data-slot="mesh-tile"
                    data-seed=piece.id
                    style=art_style_of(piece)
                ></span>
                <span class="flex min-w-0 flex-col">
                    <span class="truncate text-[13px] font-medium">{piece.name}</span>
                    <span class="text-muted-foreground truncate text-xs">{piece.collection}</span>
                </span>
            </button>
            <button
                type="button"
                aria-label=move || love_label_of(is_loved(), piece.name)
                aria-pressed=move || is_loved().to_string()
                class=HEART
                on:click=love
            >
                <HeartIcon />
            </button>
        </li>
    }
}

fn piece_details(piece: &'static Piece) -> impl IntoView {
    let network = network_of(piece.network);
    let traits = piece.traits.into_iter().map(|(name, value)| {
        view! {
            <div class="bg-foreground/[0.04] flex min-w-0 flex-col rounded-lg px-2.5 py-2">
                <dt class="text-muted-foreground text-xs">{name}</dt>
                <dd class="truncate text-[13px] font-medium">{value}</dd>
            </div>
        }
    });
    view! {
        <span
            aria-hidden="true"
            class=cn(&[ART, "mt-6 rounded-lg"])
            data-slot="mesh-tile"
            data-seed=piece.id
            style=art_style_of(piece)
        ></span>
        <DialogHeader>
            <DialogTitle>{piece.name}</DialogTitle>
            <DialogDescription>{piece.collection} ", edition " {piece.edition}</DialogDescription>
        </DialogHeader>
        <dl class="grid grid-cols-3 gap-2">{traits.collect_view()}</dl>
        <DetailRow label="Network">
            <span class="inline-flex items-center gap-1.5">
                <TokenMark seed=network.id size=TokenMarkSize::Xs />
                {network.name}
            </span>
        </DetailRow>
    }
}

#[component]
pub fn Crypto13() -> impl IntoView {
    let shown = RwSignal::new("all".to_string());
    let loved = RwSignal::new(vec!["moss"]);
    let is_open = RwSignal::new(false);
    let opened = RwSignal::new("low-tide");
    let pieces = Memo::new(move |_| {
        let only_loved = shown.get() == "loved";
        shown_pieces(only_loved, &loved.get())
    });
    let is_empty = Memo::new(move |_| pieces.get().is_empty());
    let summary = Signal::derive(move || count_of(pieces.get().len(), "piece", None));
    let open = Callback::new(move |id: &'static str| {
        opened.set(id);
        is_open.set(true);
    });
    let see_all = Callback::new(move |_: ev::MouseEvent| shown.set("all".to_string()));
    let list = move || {
        if is_empty.get() {
            return view! {
                <EmptyNote
                    icon=|| view! { <HeartIcon /> }
                    title="No favourite yet"
                    hint="Press the heart on a piece to keep it here."
                >
                    <Button variant=ButtonVariant::Outline on_click=see_all>
                        "See every piece"
                    </Button>
                </EmptyNote>
            }
            .into_any();
        }
        view! {
            <ul class="grid grid-cols-2 gap-3 @md:grid-cols-3">
                <For each=move || pieces.get() key=|piece| piece.id let:piece>
                    {piece_tile(piece, loved, open)}
                </For>
            </ul>
        }
        .into_any()
    };
    let action = move || {
        view! {
            <Segments
                value=shown
                segments=segments()
                label="Pieces shown"
                on_value_change=move |next: String| shown.set(next)
            />
        }
    };

    view! {
        <Panel title="Collectibles" hint=summary class="@container max-w-2xl" action=action>
            {list}
            <Dialog open=is_open on_open_change=move |next: bool| is_open.set(next)>
                <DialogContent class="max-w-sm">
                    {move || piece_details(piece_of(opened.get()))}
                </DialogContent>
            </Dialog>
        </Panel>
    }
}
