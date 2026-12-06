pub mod data;
pub mod feature_previews;

use dioxus::prelude::*;
use ndekoui_dioxus::Orientation;
use ndekoui_dioxus::icons::IconProps;
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_dioxus::tabs::{
    Tabs as TabsPrimitive, TabsIndicator as TabsIndicatorPrimitive, TabsList as TabsListPrimitive,
    TabsTab as TabsTabPrimitive,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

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

/// Four views in a list whose indicator travels to the picked one, beside a
/// preview that resizes and crossfades to show it.
#[component]
pub fn Features03() -> Element {
    let mut active_id: Signal<FeatureId> = use_signal(|| DEFAULT_FEATURE_ID);
    let should_reduce_motion = use_prefers_reduced_motion();
    let crossfade_variants = crossfade_variants_of(should_reduce_motion());
    let swap = use_swap(&active_id(), |active_id: &FeatureId| *active_id);
    let swap_rows = swap.rows();
    let value = feature_id_text(active_id());
    let pick_feature = move |value: String| {
        if let Some(value) = feature_id_from_text(&value)
            && is_feature_id(value)
        {
            active_id.set(value);
        }
    };
    rsx! {
        section { class: "px-4 py-16 sm:px-6 sm:py-24 lg:px-8",
            div { class: "mx-auto flex max-w-6xl flex-col gap-10 sm:gap-14",
                div { class: "flex max-w-2xl flex-col gap-3",
                    h2 { class: "text-2xl font-semibold text-balance sm:text-3xl",
                        "{SECTION.title}"
                    }
                    p { class: "text-muted-foreground text-base text-pretty", "{SECTION.description}" }
                }
                TabsPrimitive {
                    value: "{value}",
                    on_value_change: pick_feature,
                    orientation: Orientation::Vertical,
                    class: "grid items-start gap-8 lg:grid-cols-[minmax(0,2fr)_minmax(0,3fr)] lg:gap-12",
                    TabsListPrimitive {
                        aria_label: "Loomboard views",
                        class: "relative flex flex-col gap-1",
                        for feature in FEATURES.iter() {
                            TabsTabPrimitive {
                                key: "{feature_id_text(feature.id)}",
                                value: feature_id_text(feature.id),
                                id: tab_id_of(feature.id),
                                aria_controls: panel_id_of(feature.id),
                                class: "group/feature focus-visible:ring-ring/25 hover:bg-foreground/[0.025] relative z-10 flex w-full cursor-pointer items-start gap-3 rounded-xl p-3 text-left transition-colors outline-none focus-visible:ring-[3px] sm:p-4",
                                span { class: "keycap-3d text-muted-foreground group-data-active/feature:text-primary-ink flex size-8 shrink-0 items-center justify-center rounded-lg transition-colors",
                                    {(feature.icon)(IconProps::default())}
                                }
                                span { class: "flex flex-col gap-1",
                                    span { class: "text-muted-foreground group-data-active/feature:text-foreground text-sm font-medium transition-colors",
                                        "{feature.title}"
                                    }
                                    span { class: "text-muted-foreground text-[13px] leading-relaxed text-pretty",
                                        "{feature.description}"
                                    }
                                }
                            }
                        }
                        TabsIndicatorPrimitive { class: "bg-foreground/[0.04] before:bg-primary dark:bg-foreground/[0.06] pointer-events-none absolute top-0 left-0 h-(--active-tab-height) w-full translate-y-(--active-tab-top) rounded-xl transition-[translate,height] duration-300 ease-(--ease-out-strong) before:absolute before:inset-y-3 before:left-0 before:w-0.5 before:rounded-full" }
                    }
                    div { class: "bg-foreground/[0.025] rounded-2xl p-4 sm:p-8",
                        AnimatedSize { content_class: "relative",
                            for row in swap_rows {
                                SwapRow {
                                    key: "{feature_id_text(row.key)}",
                                    active_id: row.item,
                                    presence: row.presence,
                                    motion: crossfade_variants,
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// One value of the swap, entering and leaving its place.
#[component]
fn SwapRow(active_id: FeatureId, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    let id = panel_id_of(active_id);
    let aria_labelledby = tab_id_of(active_id);
    rsx! {
        div {
            id,
            role: "tabpanel",
            aria_labelledby,
            tabindex: "0",
            class: "focus-visible:ring-ring/25 rounded-xl outline-none focus-visible:ring-[3px]",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            FeaturePreview { id: active_id }
        }
    }
}
