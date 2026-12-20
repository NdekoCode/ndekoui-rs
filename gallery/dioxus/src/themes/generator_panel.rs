//! The generator: a hue, a neutral family and a radius, and the theme they
//! make, as `theme-generator-panel.tsx` draws it.

use dioxus::prelude::*;

use super::SHORT_CODE;
use super::contrast_table::ContrastTable;
use super::css_lines::CssLines;
use super::hue_slider::HueSlider;
use super::miniature::ThemeMiniature;
use super::model::css::CUSTOM_SCOPE;
use super::model::generator::{GeneratedTheme, GeneratorChoice, RADII};
use super::model::neutrals::{NEUTRAL_FAMILIES, NeutralFamily};
use crate::components::ui::segments::{Segment, Segments};
use crate::site::code_preview::CodePreview;
use crate::site::copy_field::CopyField;

fn neutral_segments() -> Vec<Segment> {
    let segment_of = |family: NeutralFamily| Segment::new(family.id(), family.label());
    NEUTRAL_FAMILIES.into_iter().map(segment_of).collect()
}

fn radius_label_of(radius: &'static str) -> &'static str {
    if radius == "0rem" {
        return "0";
    }
    radius
}

fn radius_segments() -> Vec<Segment> {
    let segment_of = |radius| Segment::new(radius, radius_label_of(radius));
    RADII.into_iter().map(segment_of).collect()
}

#[component]
fn ControlRow(
    label: &'static str,
    #[props(into)] value: Option<String>,
    children: Element,
) -> Element {
    rsx! {
        div { class: "flex flex-col gap-1.5",
            div { class: "flex items-baseline justify-between gap-3",
                span { class: "text-[13px] font-medium", "{label}" }
                if let Some(value) = value {
                    span { class: "text-muted-foreground text-xs tabular-nums", "{value}" }
                }
            }
            {children}
        }
    }
}

#[component]
pub fn ThemeGeneratorPanel(
    choice: GeneratorChoice,
    theme: GeneratedTheme,
    stylesheet: String,
    share_url: String,
    on_change: EventHandler<GeneratorChoice>,
) -> Element {
    let change_hue = move |hue: u16| {
        on_change.call(GeneratorChoice { hue, ..choice });
    };
    let change_neutral = move |id: String| {
        let Some(neutral) = NeutralFamily::from_id(&id) else {
            return;
        };
        on_change.call(GeneratorChoice { neutral, ..choice });
    };
    let change_radius = move |picked: String| {
        let radius = RADII.into_iter().find(|radius| *radius == picked);
        let Some(radius) = radius else {
            return;
        };
        on_change.call(GeneratorChoice { radius, ..choice });
    };

    rsx! {
        div { class: "bg-foreground/[0.025] rounded-2xl p-1.5",
            div { class: "bg-card hairline-ring ring-border flex flex-col gap-6 rounded-[calc(var(--radius-2xl)-0.375rem)] p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)] sm:p-5",
                div { class: "flex flex-col gap-5",
                    ControlRow { label: "Hue", value: "{choice.hue}°",
                        HueSlider { hue: choice.hue, on_hue_change: change_hue }
                    }
                    ControlRow { label: "Neutral family",
                        Segments {
                            value: choice.neutral.id(),
                            segments: neutral_segments(),
                            on_value_change: change_neutral,
                            label: "Neutral family",
                            class: "w-full sm:w-64",
                        }
                    }
                    ControlRow { label: "Radius",
                        Segments {
                            value: choice.radius,
                            segments: radius_segments(),
                            on_value_change: change_radius,
                            label: "Radius",
                            class: "w-full sm:w-80",
                        }
                    }
                }
                div { class: "flex flex-col gap-3",
                    div { class: "flex flex-wrap items-start gap-x-4 gap-y-3",
                        ThemeMiniature { scope: CUSTOM_SCOPE, class: "w-32 shrink-0" }
                        ul { class: "text-muted-foreground flex min-w-48 flex-1 flex-col gap-1 text-xs",
                            for note in theme.notes {
                                li { key: "{note}", "{note}" }
                            }
                        }
                    }
                    ContrastTable { checks: theme.checks }
                }
                div { class: "flex flex-col gap-5",
                    ControlRow { label: "Stylesheet",
                        div { class: SHORT_CODE,
                            CodePreview { code: stylesheet.clone(),
                                CssLines { css: stylesheet }
                            }
                        }
                        p { class: "text-muted-foreground text-xs",
                            "Paste it after the ndekoui theme in your stylesheet."
                        }
                    }
                    ControlRow { label: "Link to this theme",
                        CopyField { value: share_url, label: "Copy the link to this theme" }
                    }
                }
            }
        }
    }
}
