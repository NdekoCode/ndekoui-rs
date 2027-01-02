use gpui::Role;
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{LoaderCircleIcon, MicIcon, SearchIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

const SEARCH_DELAY_MS: u64 = 500;

fn field_button_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .absolute()
        .top_0()
        .bottom_0()
        .right_1()
        .my_auto()
        .flex()
        .size_6()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .transition(Moves::COLORS | Moves::SHADOW, 150, Curve::Default)
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.05))
                .text_color(theme().foreground)
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .disabled(|look| look.pointer_events_none().opacity(0.5))
}

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const SWAP_VARIANTS: PresenceMotion = PresenceMotion {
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

fn swap_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SWAP_VARIANTS
}

fn search_glyph_of(is_searching: bool) -> &'static str {
    if is_searching {
        return "searching";
    }
    "idle"
}

fn search_glyph_icon(key: &str) -> AnyElement {
    match key {
        "searching" => LoaderCircleIcon::new()
            .look(Look::new().size_4().animate(Animation::Spin))
            .into_any_element(),
        _ => SearchIcon::new()
            .look(Look::new().size_4())
            .into_any_element(),
    }
}

fn text_when(is_shown: bool, text: &'static str) -> &'static str {
    if is_shown {
        return text;
    }
    ""
}

pub struct Input27 {
    key: Key,
}

component!(Input27);
ndekoui_gpui::default_new!(Input27);

#[allow(dead_code)]
impl Input27 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Input27 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let query = use_signal(window, cx, || "".to_string());
        let is_searching = use_signal(window, cx, || false);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let swap_variants = swap_variants_of(should_reduce_motion());
        let glyph = search_glyph_of(is_searching());
        let swap = use_swap(window, cx, &glyph, |glyph: &&'static str| *glyph);
        let swap_rows = swap.rows();
        let text = text_when(is_searching(), "Searching");
        let change_query = {
            let is_searching = is_searching.clone();
            let query = query.clone();
            move |value: String| {
                let next_query = value.clone();
                query.set(next_query.clone());
                is_searching.set(!next_query.is_empty());
            }
        };
        use_cleanup_effect(window, cx, {
            let query = query.clone();
            move || {
                let _ = query.read();
                if !is_searching() {
                    return;
                }
                let timeout = start_timeout(
                    {
                        let is_searching = is_searching.clone();
                        move || is_searching.set(false)
                    },
                    SEARCH_DELAY_MS,
                );
                on_cleanup(move || timeout.clear());
            }
        });
        Field::new()
            .look(Look::new().w_full().max_w_80())
            .child(FieldLabel::new().child("Search"))
            .child(
                div()
                    .look(Look::new().relative())
                    .child(
                        Input::new()
                            .look(Look::new().peer("peer").pl_8().pr_8())
                            .r#type("search")
                            .placeholder("Search messages")
                            .value(query())
                            .on_value_change(change_query),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .pointer_events_none()
                                    .absolute()
                                    .top_0()
                                    .bottom_0()
                                    .left_0()
                                    .flex()
                                    .w_8()
                                    .items_center()
                                    .justify_center()
                                    .peer_data("peer", "disabled", |look| look.opacity(0.5)),
                            )
                            .children(swap_rows.into_iter().map(|row| {
                                SwapRow::new(row.presence, swap_variants)
                                    .key(row.key)
                                    .glyph(row.item)
                            })),
                    )
                    .child(
                        div()
                            .look(Look::new().sr_only())
                            .role(Role::Status)
                            .child(text),
                    )
                    .child(
                        html::button()
                            .look(field_button_look())
                            .aria_label("Search by voice")
                            .child(MicIcon::new().look(Look::new().size_4())),
                    ),
            )
    }
}

struct SwapRow {
    key: Key,
    glyph: &'static str,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(SwapRow);

impl SwapRow {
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

impl RenderOnce for SwapRow {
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
            .child(search_glyph_icon(glyph))
            .carried(presence)
    }
}
