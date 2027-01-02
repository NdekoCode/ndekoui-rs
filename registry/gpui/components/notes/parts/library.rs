use ndekoui_gpui::prelude::*;

pub fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

pub fn enter_look() -> Look {
    Look::new()
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .motion_reduce(|look| {
            look.transition_moves(Moves::OPACITY)
                .starting(|look| look.translate_y(px(0.0)))
        })
        .starting(|look| look.translate_y(rems(0.25)).opacity(0.0))
}

pub fn hit_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.15))
        .text_color(theme().foreground)
        .rounded(px(3.0))
        .dark(|look| look.bg(theme().primary.opacity(0.3)))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Note {
    pub id: &'static str,
    pub title: &'static str,
    pub body: &'static str,
    pub tags: &'static [&'static str],
    pub edited: &'static str,
}

pub static NOTES: [Note; 7] = [
    Note {
        id: "harvest",
        title: "Harvest week plan",
        body: "Start with the lower terrace on Monday. Two crews of four, one van.\n\nCrates arrive at 7:30. Weigh before loading, then log the totals by row.",
        tags: &["Planning", "Farm"],
        edited: "Today, 09:12",
    },
    Note {
        id: "interview",
        title: "Interview with Noor",
        body: "Noor wants fewer screens between a booking and its receipt.\n\nAsked twice for a way to resend the receipt from the phone.",
        tags: &["Research"],
        edited: "Today, 08:40",
    },
    Note {
        id: "onboarding",
        title: "Onboarding script",
        body: "Open with the empty workspace. Create one project together before any setting.\n\nLeave the import for the second call.",
        tags: &["Research", "Planning"],
        edited: "Yesterday",
    },
    Note {
        id: "bread",
        title: "Rye bread, third try",
        body: "Hydration at 78 percent. Longer proof, 14 hours in the cold.\n\nThe crust held. Next time, more salt.",
        tags: &["Home"],
        edited: "Yesterday",
    },
    Note {
        id: "budget",
        title: "Workshop budget",
        body: "Room 420, lunch 310, printing 65. That leaves 205 for travel.\n\nAsk Ilan about the train passes.",
        tags: &["Planning"],
        edited: "Mon 14 Dec",
    },
    Note {
        id: "reading",
        title: "Reading list",
        body: "Three books on soil, one on type design.\n\nReturn the soil atlas before the 20th.",
        tags: &["Home"],
        edited: "Fri 11 Dec",
    },
    Note {
        id: "rotation",
        title: "Crop rotation",
        body: "Beans after rye on plots 2 and 5. Leave plot 3 to rest.\n\nOrder clover seed in January.",
        tags: &["Farm"],
        edited: "Wed 9 Dec",
    },
];

pub fn note_of(id: &str) -> Option<&'static Note> {
    NOTES.iter().find(|note| note.id == id)
}

pub fn has_text(note: &Note, query: &str) -> bool {
    let needle = query.trim().to_lowercase();
    let title = note.title.to_lowercase();
    let body = note.body.to_lowercase();
    title.contains(&needle) || body.contains(&needle)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    pub text: String,
    pub is_hit: bool,
}

fn piece_of(text: &str, is_hit: bool) -> Piece {
    Piece {
        text: text.to_string(),
        is_hit,
    }
}

pub fn pieces_of(text: &str, query: &str) -> Vec<Piece> {
    let needle = query.trim().to_ascii_lowercase();
    if needle.is_empty() {
        return vec![piece_of(text, false)];
    }
    let lowered = text.to_ascii_lowercase();
    let mut pieces = Vec::new();
    let mut from = 0;
    for (start, found) in lowered.match_indices(&needle) {
        let end = start + found.len();
        pieces.push(piece_of(&text[from..start], false));
        pieces.push(piece_of(&text[start..end], true));
        from = end;
    }
    pieces.push(piece_of(&text[from..], false));
    pieces.retain(|piece| !piece.text.is_empty());
    pieces
}

/// The text in one paragraph, as a card shows it: its line breaks are spaces.
pub fn in_one_paragraph(text: &str) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    words.join(" ")
}

pub fn stepped(index: usize, count: usize, is_down: bool) -> usize {
    let last = count.saturating_sub(1);
    match is_down {
        true => (index + 1).min(last),
        false => index.saturating_sub(1),
    }
}
