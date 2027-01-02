use super::model::{Align, Kind, Layer, Scale, Screen};

fn layer(id: u32, kind: Kind, text: &str, scale: Scale, align: Align) -> Layer {
    Layer {
        id,
        kind,
        text: text.to_string(),
        scale,
        align,
        is_visible: true,
    }
}

pub fn first_screens() -> Vec<Screen> {
    vec![
        Screen {
            id: 1,
            name: "Morning board",
            layers: vec![
                layer(
                    1,
                    Kind::Title,
                    "Good morning from Pier 9",
                    Scale::Large,
                    Align::Start,
                ),
                layer(
                    2,
                    Kind::Text,
                    "Boats leave every 20 minutes",
                    Scale::Medium,
                    Align::Start,
                ),
                layer(
                    3,
                    Kind::Note,
                    "Tickets at the green kiosk",
                    Scale::Small,
                    Align::Start,
                ),
            ],
        },
        Screen {
            id: 2,
            name: "Next departure",
            layers: vec![
                layer(4, Kind::Note, "Next boat", Scale::Small, Align::Middle),
                layer(5, Kind::Title, "10:40", Scale::Large, Align::Middle),
                layer(
                    6,
                    Kind::Text,
                    "Harbor Point, platform B",
                    Scale::Medium,
                    Align::Middle,
                ),
            ],
        },
        Screen {
            id: 3,
            name: "Rough weather",
            layers: vec![
                layer(
                    7,
                    Kind::Title,
                    "Boats are waiting for the wind",
                    Scale::Medium,
                    Align::Start,
                ),
                layer(
                    8,
                    Kind::Text,
                    "Next update at noon",
                    Scale::Medium,
                    Align::Start,
                ),
            ],
        },
    ]
}
