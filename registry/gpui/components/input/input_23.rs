use ndekoui_gpui::html;
use ndekoui_gpui::icons::{EyeIcon, EyeOffIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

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

fn input_type_of(is_visible: bool) -> &'static str {
    if is_visible {
        return "text";
    }
    "password"
}

fn visibility_glyph_of(is_visible: bool) -> &'static str {
    if is_visible {
        return "hide";
    }
    "show"
}

fn visibility_glyph_icon(key: &str) -> AnyElement {
    match key {
        "hide" => EyeOffIcon::new()
            .look(Look::new().size_4())
            .into_any_element(),
        _ => EyeIcon::new().look(Look::new().size_4()).into_any_element(),
    }
}

pub struct Input23 {
    key: Key,
}

component!(Input23);
ndekoui_gpui::default_new!(Input23);

#[allow(dead_code)]
impl Input23 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Input23 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_visible = use_signal(window, cx, || false);
        let input_id = use_id(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let swap_variants = swap_variants_of(should_reduce_motion());
        let glyph = visibility_glyph_of(is_visible());
        let swap = use_swap(window, cx, &glyph, |glyph: &&'static str| *glyph);
        let swap_rows = swap.rows();
        let type_value = input_type_of(is_visible());
        let toggle_visibility = {
            let is_visible = is_visible.clone();
            move |_| is_visible.toggle()
        };
        Field::new()
            .look(Look::new().w_full().max_w_80())
            .child(FieldLabel::new().child("Password"))
            .child(
                div()
                    .look(Look::new().relative())
                    .child(
                        Input::new()
                            .look(Look::new().pr_8())
                            .id(input_id)
                            .r#type(type_value)
                            .placeholder("At least 8 characters"),
                    )
                    .child(
                        html::button()
                            .look(field_button_look())
                            .on_click(toggle_visibility)
                            .aria_label("Show password")
                            .aria_pressed(is_visible())
                            .children(swap_rows.into_iter().map(|row| {
                                SwapRow::new(row.presence, swap_variants)
                                    .key(row.key)
                                    .glyph(row.item)
                            })),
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
            .child(visibility_glyph_icon(glyph))
            .carried(presence)
    }
}
