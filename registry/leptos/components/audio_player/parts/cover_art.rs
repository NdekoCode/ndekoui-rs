use leptos::prelude::*;
use ndekoui_leptos::cn;

const FRAME: &str =
    "hairline-ring ring-foreground/10 block aspect-square shrink-0 overflow-hidden rounded-md";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Cover {
    #[default]
    Horizon,
    Dunes,
    Rings,
    Harbour,
    Columns,
    Orchard,
}

struct Layer {
    d: &'static str,
    fill: &'static str,
}

const HORIZON: [Layer; 4] = [
    Layer {
        d: "M0 0H100V100H0Z",
        fill: "fill:color-mix(in oklab,var(--series-1) 30%,white)",
    },
    Layer {
        d: "M28 58A22 22 0 0 1 72 58Z",
        fill: "fill:var(--series-4)",
    },
    Layer {
        d: "M0 58H100V100H0Z",
        fill: "fill:var(--series-1)",
    },
    Layer {
        d: "M30 66H70V69H30ZM36 75H64V78H36ZM43 84H57V87H43Z",
        fill: "fill:color-mix(in oklab,var(--series-4) 70%,white)",
    },
];

const DUNES: [Layer; 4] = [
    Layer {
        d: "M0 0H100V100H0Z",
        fill: "fill:color-mix(in oklab,var(--series-4) 35%,white)",
    },
    Layer {
        d: "M0 52Q26 30 54 50T100 44V100H0Z",
        fill: "fill:color-mix(in oklab,var(--series-4) 75%,white)",
    },
    Layer {
        d: "M0 70Q34 48 62 68T100 62V100H0Z",
        fill: "fill:var(--series-4)",
    },
    Layer {
        d: "M0 88Q30 70 60 84T100 82V100H0Z",
        fill: "fill:color-mix(in oklab,var(--series-4) 70%,black)",
    },
];

const RINGS: [Layer; 4] = [
    Layer {
        d: "M0 0H100V100H0Z",
        fill: "fill:color-mix(in oklab,var(--series-3) 70%,black)",
    },
    Layer {
        d: "M64 38m-46 0a46 46 0 1 0 92 0a46 46 0 1 0 -92 0Z",
        fill: "fill:var(--series-3)",
    },
    Layer {
        d: "M64 38m-30 0a30 30 0 1 0 60 0a30 30 0 1 0 -60 0Z",
        fill: "fill:color-mix(in oklab,var(--series-3) 65%,white)",
    },
    Layer {
        d: "M64 38m-14 0a14 14 0 1 0 28 0a14 14 0 1 0 -28 0Z",
        fill: "fill:color-mix(in oklab,var(--series-3) 25%,white)",
    },
];

const HARBOUR: [Layer; 4] = [
    Layer {
        d: "M0 0H100V100H0Z",
        fill: "fill:color-mix(in oklab,var(--series-2) 30%,white)",
    },
    Layer {
        d: "M48 18V62H22ZM54 28L78 62H54Z",
        fill: "fill:color-mix(in oklab,var(--series-2) 12%,white)",
    },
    Layer {
        d: "M18 66H82L72 80H28Z",
        fill: "fill:var(--series-5)",
    },
    Layer {
        d: "M0 78Q12 72 25 78T50 78T75 78T100 78V100H0Z",
        fill: "fill:var(--series-2)",
    },
];

const COLUMNS: [Layer; 4] = [
    Layer {
        d: "M0 0H100V100H0Z",
        fill: "fill:color-mix(in oklab,var(--series-5) 25%,white)",
    },
    Layer {
        d: "M10 40H26V100H10ZM74 24H90V100H74Z",
        fill: "fill:var(--series-5)",
    },
    Layer {
        d: "M32 58H48V100H32Z",
        fill: "fill:color-mix(in oklab,var(--series-5) 70%,black)",
    },
    Layer {
        d: "M53 12H69V100H53Z",
        fill: "fill:color-mix(in oklab,var(--series-5) 60%,white)",
    },
];

const ORCHARD: [Layer; 4] = [
    Layer {
        d: "M0 0H100V100H0Z",
        fill: "fill:color-mix(in oklab,var(--series-2) 70%,black)",
    },
    Layer {
        d: "M50 100V50A50 50 0 0 1 100 100Z",
        fill: "fill:var(--series-2)",
    },
    Layer {
        d: "M50 50A50 50 0 0 1 0 0H50Z",
        fill: "fill:color-mix(in oklab,var(--series-2) 60%,white)",
    },
    Layer {
        d: "M75 25m-15 0a15 15 0 1 0 30 0a15 15 0 1 0 -30 0Z",
        fill: "fill:var(--series-4)",
    },
];

impl Cover {
    fn name(self) -> &'static str {
        match self {
            Self::Horizon => "horizon",
            Self::Dunes => "dunes",
            Self::Rings => "rings",
            Self::Harbour => "harbour",
            Self::Columns => "columns",
            Self::Orchard => "orchard",
        }
    }

    fn layers(self) -> &'static [Layer] {
        match self {
            Self::Horizon => &HORIZON,
            Self::Dunes => &DUNES,
            Self::Rings => &RINGS,
            Self::Harbour => &HARBOUR,
            Self::Columns => &COLUMNS,
            Self::Orchard => &ORCHARD,
        }
    }
}

#[component]
pub fn CoverArt(
    #[prop(into)] cover: Signal<Cover>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let classes = move || {
        let extra = class.get().unwrap_or_default();
        cn(&[FRAME, &extra])
    };
    let layer = |layer: &'static Layer| view! { <path d=layer.d style=layer.fill></path> };
    let layers = move || cover.get().layers().iter().map(layer).collect_view();
    view! {
        <span
            class=classes
            aria-hidden="true"
            data-slot="cover-art"
            data-seed=move || cover.get().name()
        >
            <svg class="size-full" viewBox="0 0 100 100">
                {layers}
            </svg>
        </span>
    }
}
