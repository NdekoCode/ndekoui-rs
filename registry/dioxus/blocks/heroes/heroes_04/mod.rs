pub mod data;
pub mod fact_picker;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::ArrowRightIcon;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::lib::demonstration::{PRESS_LEAD_MS, use_press};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::wash::Wash;

use self::data::{FIRST_FACT, FactId, HERO, PHRASES};
use self::fact_picker::FactPicker;

const STATEMENT: &str = "text-[2.5rem] leading-[1.05] font-semibold tracking-[-0.03em] text-balance @2xl:text-6xl @5xl:text-7xl @5xl:leading-[1.02]";

const DEMO_ORDER: [FactId; 3] = [FactId::Hourly, FactId::Restore, FactId::Laptops];

const PICK_EVERY_MS: i32 = 2600;

fn lit_of(is_lit: bool) -> Option<&'static str> {
    if is_lit {
        return Some("");
    }
    None
}

fn text_when(is_shown: bool, text: &'static str) -> &'static str {
    if is_shown {
        return text;
    }
    ""
}

/// An oversized statement above a row of the three facts it rests on: as the
/// raised card travels from fact to fact, the part of the statement that fact
/// backs takes the brand ink.
#[component]
pub fn Heroes04() -> Element {
    let mut picked: Signal<FactId> = use_signal(|| FIRST_FACT);
    let (pressed, press) = use_press::<FactId>();
    let start_over = move || picked.set(FIRST_FACT);
    let autoplay = use_autoplay(
        DEMO_ORDER
            .iter()
            .flat_map(|&fact| {
                [
                    AutoplayStep::new(f64::from(PICK_EVERY_MS), move || press.call(fact)),
                    AutoplayStep::new(PRESS_LEAD_MS as f64, move || picked.set(fact)),
                ]
            })
            .collect::<Vec<_>>(),
        AutoplayOptions::new()
            .loop_after(f64::from(0))
            .on_reset(start_over),
    );
    let class = cn(&[STATEMENT, "max-w-5xl"]);
    let picked_2 = picked();
    let pressed_2 = pressed();
    rsx! {
        section { class: "@container",
            div {
                "data-ndekoui-autoplay": autoplay.mark(),
                onmounted: move |event| autoplay.on_mounted(event),
                class: "relative isolate",
                Wash { class: "h-[30rem]" }
                div { class: "mx-auto flex max-w-6xl flex-col gap-12 px-4 py-16 @2xl:gap-14 @2xl:px-6 @2xl:py-24",
                    div { class: "flex flex-col items-start gap-6",
                        p { class: "text-primary-ink text-sm font-medium", "{HERO.eyebrow}" }
                        h1 { class,
                            for (index, phrase) in (0..).zip(PHRASES.iter()) {
                                Fragment { key: "{index}",
                                    {text_when(index > 0, " ")}
                                    span {
                                        "data-lit": lit_of(phrase.fact == picked()),
                                        class: "data-lit:text-primary-ink transition-colors duration-300",
                                        "{phrase.text}"
                                    }
                                }
                            }
                        }
                        p { class: "text-muted-foreground max-w-2xl text-base text-pretty @2xl:text-lg",
                            "{HERO.lead}"
                        }
                        div { class: "flex flex-wrap gap-2 pt-1",
                            Button { size: ButtonSize::Lg, href: "#",
                                "{HERO.primary_action}"
                                ArrowRightIcon {
                                }
                            }
                            Button {
                                size: ButtonSize::Lg,
                                variant: ButtonVariant::Outline,
                                href: "#",
                                "{HERO.secondary_action}"
                            }
                        }
                    }
                    FactPicker {
                        picked: picked_2,
                        pressed: pressed_2,
                        on_pick: move |value: FactId| picked.set(value),
                    }
                }
            }
        }
    }
}
