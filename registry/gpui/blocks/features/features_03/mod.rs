pub mod data;
pub mod feature_previews;

use gpui::Role;
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::tabs::{
    Tabs as TabsPrimitive, TabsIndicator as TabsIndicatorPrimitive, TabsList as TabsListPrimitive,
    TabsTab as TabsTabPrimitive,
};
use ndekoui_gpui::{Orientation, html};

use crate::components::ui::animated_size::AnimatedSize;

use self::data::{DEFAULT_FEATURE_ID, FEATURES, FeatureId, SECTION};
use self::feature_previews::FeaturePreview;

const CROSSFADE_TRANSITION: Transition =
    Transition::tween(0.22, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

const CROSSFADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        scale: Some(0.98),
        blur: Some(4.0),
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
        scale: Some(0.98),
        blur: Some(4.0),
        ..Target::NONE
    },
    transition: CROSSFADE_TRANSITION,
    delay: 0.0,
    exit_transition: CROSSFADE_TRANSITION,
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
    transition: CROSSFADE_TRANSITION,
    delay: 0.0,
    exit_transition: CROSSFADE_TRANSITION,
    exit_delay: 0.0,
};

fn crossfade_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    CROSSFADE_VARIANTS
}

fn is_feature_id(value: FeatureId) -> bool {
    FEATURES.iter().any(|feature| feature.id == value)
}

fn tab_id_of(id: FeatureId) -> String {
    format!("features-03-tab-{}", feature_id_text(id))
}

fn panel_id_of(id: FeatureId) -> String {
    format!("features-03-panel-{}", feature_id_text(id))
}

fn feature_id_from_text(text: &str) -> Option<FeatureId> {
    match text {
        "boards" => Some(FeatureId::Boards),
        "timeline" => Some(FeatureId::Timeline),
        "automations" => Some(FeatureId::Automations),
        "reports" => Some(FeatureId::Reports),
        _ => None,
    }
}

fn feature_id_text(feature_id: FeatureId) -> &'static str {
    match feature_id {
        FeatureId::Boards => "boards",
        FeatureId::Timeline => "timeline",
        FeatureId::Automations => "automations",
        FeatureId::Reports => "reports",
    }
}

pub struct Features03 {
    key: Key,
}

component!(Features03);
ndekoui_gpui::default_new!(Features03);

#[allow(dead_code)]
impl Features03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Features03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let active_id: Signal<FeatureId> = use_signal(window, cx, || DEFAULT_FEATURE_ID);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let crossfade_variants = crossfade_variants_of(should_reduce_motion());
        let swap = use_swap(window, cx, &active_id(), |active_id: &FeatureId| *active_id);
        let swap_rows = swap.rows();
        let value = feature_id_text(active_id());
        let pick_feature = move |value: String| {
            let value = feature_id_from_text(&value).filter(|value| is_feature_id(*value));
            if let Some(value) = value {
                active_id.set(value);
            }
        };
        div()
            .look(
                Look::new()
                    .px_4()
                    .py_16()
                    .sm(|look| look.px_6().py_24())
                    .lg(|look| look.px_8()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .max_w(rems(72.0))
                            .flex_col()
                            .gap_10()
                            .sm(|look| look.gap(rems(3.5))),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().max_w(rems(42.0)).flex_col().gap_3())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_2xl()
                                            .line_height(rems(2.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .balance()
                                            .sm(|look| look.text_3xl().line_height(rems(2.25))),
                                    )
                                    .child(SECTION.title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_base()
                                            .line_height(rems(1.5)),
                                    )
                                    .child(SECTION.description),
                            ),
                    )
                    .child(
                        TabsPrimitive::new()
                            .look(Look::new().grid().items_start().gap_8().lg(|look| {
                                look.grid_columns(&[Track::Fr(2.0), Track::Fr(3.0)])
                                    .gap_12()
                            }))
                            .value(value)
                            .on_value_change(pick_feature)
                            .orientation(Orientation::Vertical)
                            .child(
                                TabsListPrimitive::new()
                                    .look(Look::new().relative().flex().flex_col().gap_1())
                                    .aria_label("Loomboard views")
                                    .children(FEATURES.iter().map(|feature| {
                                        TabsTabPrimitive::new()
                                            .key(feature_id_text(feature.id))
                                            .look(
                                                Look::new()
                                                    .group("feature")
                                                    .relative()
                                                    .z(10)
                                                    .flex()
                                                    .w_full()
                                                    .cursor_pointer()
                                                    .items_start()
                                                    .gap_3()
                                                    .rounded(theme().radius_xl)
                                                    .p_3()
                                                    .text_left()
                                                    .transition(Moves::COLORS, 150, Curve::Default)
                                                    .hover(|look| {
                                                        look.bg(theme().foreground.opacity(0.025))
                                                    })
                                                    .focus_visible(|look| {
                                                        look.ring(
                                                            px(3.0),
                                                            theme().ring.opacity(0.25),
                                                        )
                                                    })
                                                    .sm(|look| look.p_4()),
                                            )
                                            .value(feature_id_text(feature.id))
                                            .id(tab_id_of(feature.id))
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .keycap_3d()
                                                            .text_color(theme().muted_foreground)
                                                            .flex()
                                                            .size_8()
                                                            .flex_shrink_0()
                                                            .items_center()
                                                            .justify_center()
                                                            .rounded(theme().radius_lg)
                                                            .transition(
                                                                Moves::COLORS,
                                                                150,
                                                                Curve::Default,
                                                            )
                                                            .group_data(
                                                                "feature",
                                                                "active",
                                                                |look| {
                                                                    look.text_color(
                                                                        theme().primary_ink,
                                                                    )
                                                                },
                                                            ),
                                                    )
                                                    .child(
                                                        (feature.icon).draw().into_any_element(),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .look(Look::new().flex().flex_col().gap_1())
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_color(
                                                                        theme().muted_foreground,
                                                                    )
                                                                    .text_sm()
                                                                    .line_height(rems(1.25))
                                                                    .font_weight(FontWeight::MEDIUM)
                                                                    .transition(
                                                                        Moves::COLORS,
                                                                        150,
                                                                        Curve::Default,
                                                                    )
                                                                    .group_data(
                                                                        "feature",
                                                                        "active",
                                                                        |look| {
                                                                            look.text_color(
                                                                                theme().foreground,
                                                                            )
                                                                        },
                                                                    ),
                                                            )
                                                            .child(feature.title),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_color(
                                                                        theme().muted_foreground,
                                                                    )
                                                                    .text_size(px(13.0))
                                                                    .line_height(relative(1.625)),
                                                            )
                                                            .child(feature.description),
                                                    ),
                                            )
                                    }))
                                    .child(
                                        TabsIndicatorPrimitive::new().look(
                                            Look::new()
                                                .bg(theme().foreground.opacity(0.04))
                                                .pointer_events_none()
                                                .absolute()
                                                .top_0()
                                                .left_0()
                                                .using(|look, vars| {
                                                    look.h(vars.px("active-tab-height"))
                                                        .w_full()
                                                        .translate_y(vars.px("active-tab-top"))
                                                })
                                                .rounded(theme().radius_xl)
                                                .transition(
                                                    Moves::MOVE | Moves::SIZE,
                                                    300,
                                                    Curve::OutStrong,
                                                )
                                                .before(|look| {
                                                    look.bg(theme().primary)
                                                        .absolute()
                                                        .top_3()
                                                        .bottom_3()
                                                        .left_0()
                                                        .w_0p5()
                                                        .rounded_full()
                                                })
                                                .dark(|look| {
                                                    look.bg(theme().foreground.opacity(0.06))
                                                }),
                                        ),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .bg(theme().foreground.opacity(0.025))
                                            .rounded(theme().radius_2xl)
                                            .p_4()
                                            .sm(|look| look.p_8()),
                                    )
                                    .child(
                                        AnimatedSize::new()
                                            .content_look(Look::new().relative())
                                            .children(swap_rows.into_iter().map(|row| {
                                                SwapRow::new(
                                                    row.item,
                                                    row.presence,
                                                    crossfade_variants,
                                                )
                                                .key(feature_id_text(row.key))
                                            })),
                                    ),
                            ),
                    ),
            )
    }
}

struct SwapRow {
    key: Key,
    active_id: FeatureId,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(SwapRow);

impl SwapRow {
    #[track_caller]
    pub fn new(active_id: FeatureId, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            active_id,
            presence,
            motion,
        }
    }
}

impl RenderOnce for SwapRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            active_id,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let id = panel_id_of(active_id);
        html::tag()
            .look(cn([
                Look::new()
                    .rounded(theme().radius_xl)
                    .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25))),
                presence.look(),
            ]))
            .id(id)
            .role(Role::TabPanel)
            .tabindex(0)
            .child(FeaturePreview::new(active_id))
            .carried(presence)
    }
}
