use ndekoui_gpui::icons::{ChevronDownIcon, ChevronUpIcon, ChevronsUpDownIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SortDirection {
    Ascending,
    Descending,
}

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const GLYPH_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        scale: Some(0.6),
        blur: Some(2.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        scale: Some(0.6),
        blur: Some(2.0),
        ..Target::NONE
    },
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

fn glyph_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    GLYPH_VARIANTS
}

fn glyph_key_of(direction: Option<SortDirection>) -> &'static str {
    match direction {
        Some(SortDirection::Ascending) => "asc",
        Some(SortDirection::Descending) => "desc",
        None => "none",
    }
}

fn glyph_icon(key: &str) -> AnyElement {
    match key {
        "asc" => ChevronUpIcon::new()
            .look(Look::new().text_color(theme().foreground).size_3p5())
            .into_any_element(),
        "desc" => ChevronDownIcon::new()
            .look(Look::new().text_color(theme().foreground).size_3p5())
            .into_any_element(),
        _ => ChevronsUpDownIcon::new()
            .look(Look::new().size_3p5().opacity(0.4))
            .into_any_element(),
    }
}

pub fn aria_sort_of(direction: Option<SortDirection>) -> &'static str {
    match direction {
        Some(SortDirection::Ascending) => "ascending",
        Some(SortDirection::Descending) => "descending",
        None => "none",
    }
}

pub fn next_sort_of(
    current: Option<SortDirection>,
    first: SortDirection,
    can_remove: bool,
) -> Option<SortDirection> {
    let Some(direction) = current else {
        return Some(first);
    };
    let is_second = direction != first;
    if is_second && can_remove {
        return None;
    }
    if direction == SortDirection::Descending {
        return Some(SortDirection::Ascending);
    }
    Some(SortDirection::Descending)
}

pub struct SortGlyph {
    key: Key,
    direction: Option<SortDirection>,
}

component!(SortGlyph);
ndekoui_gpui::default_new!(SortGlyph);

#[allow(dead_code)]
impl SortGlyph {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            direction: None,
        }
    }

    pub fn direction(mut self, direction: SortDirection) -> Self {
        self.direction = Some(direction);
        self
    }
}

impl RenderOnce for SortGlyph {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { direction, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let variants = glyph_variants_of(should_reduce_motion());
        let key = glyph_key_of(direction);
        let swap = use_swap(window, cx, &key, |key: &&'static str| *key);
        let swap_rows = swap.rows();
        div()
            .look(Look::new().relative().flex().size_3p5())
            .data("aria-hidden", true)
            .children(swap_rows.into_iter().map(|row| {
                GlyphRow::new(row.presence, variants)
                    .key(row.key)
                    .glyph(row.item)
            }))
    }
}

struct GlyphRow {
    key: Key,
    glyph: &'static str,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(GlyphRow);

impl GlyphRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            glyph: "",
            presence,
            motion,
        }
    }

    pub fn glyph(mut self, glyph: &'static str) -> Self {
        self.glyph = glyph;
        self
    }
}

impl RenderOnce for GlyphRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            glyph,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child(glyph_icon(glyph))
            .carried(presence)
    }
}
