use dioxus::prelude::*;
use ndekoui_dioxus::icons::XIcon;
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_layout_slide,
    use_presence_list, use_row_presence,
};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::lib::demonstration::{pressed_quiet_of, pressed_solid_of};
use crate::components::lib::motion_presets::{EASE_OUT_STRONG, spring_of};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::input::Input;

use super::ask::{ASK_EXAMPLE, ASK_FAILED_LINE, Filter, FilterKind, filter_label_of};

const CHIP: &str = "chip-3d inline-flex h-7 max-w-full items-center gap-0.5 rounded-md ps-2 pe-0.5 text-xs font-medium whitespace-nowrap [--chip:var(--primary)]";

const CHIP_REMOVE: &str = "focus-visible:ring-ring/25 hover:bg-foreground/[0.08] flex size-6 shrink-0 cursor-pointer items-center justify-center rounded-sm opacity-70 transition-[opacity,background-color,scale] duration-150 outline-none hover:opacity-100 focus-visible:opacity-100 focus-visible:ring-[3px]";

/// The chips of one question land one after the other.
const LANDING_STAGGER: f64 = 0.06;

const LAND: Transition = Transition::tween(0.3, EASE_OUT_STRONG);

const LEAVE: Transition = Transition::tween(0.12, EASE_OUT_STRONG);

/// Motion's own fade, for an opacity given no transition.
const DEFAULT_FADE: Transition = Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0));

const CHIP_FADE: PresenceMotion = PresenceMotion {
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
    transition: DEFAULT_FADE,
    delay: 0.0,
    exit_transition: LEAVE,
    exit_delay: 0.0,
};

const CHIP_LANDING: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        scale: Some(1.04),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        scale: Some(0.96),
        ..Target::NONE
    },
    transition: LAND,
    delay: 0.0,
    exit_transition: LEAVE,
    exit_delay: 0.0,
};

/// A chip settles from a slightly larger size. Reduced motion keeps the
/// fade only.
fn chip_presence_of(should_reduce_motion: bool, order: usize) -> PresenceMotion {
    if should_reduce_motion {
        return CHIP_FADE;
    }
    let delay = order as f64 * LANDING_STAGGER;
    PresenceMotion {
        delay,
        ..CHIP_LANDING
    }
}

fn described_by_of(has_ask_failed: bool, hint_id: &str) -> Option<String> {
    if has_ask_failed {
        return Some(hint_id.to_string());
    }
    None
}

/// The kinds of the filters, in their order: the chips slide when it
/// changes.
fn placement_of(filters: &[Filter]) -> String {
    let names: Vec<&str> = filters.iter().map(|filter| filter.kind().name()).collect();
    names.join(" ")
}

fn order_of(filters: &[Filter], kind: FilterKind) -> usize {
    let found = filters.iter().position(|filter| filter.kind() == kind);
    found.unwrap_or_default()
}

/// One filter as a chip that lands, leaves, and slides to its new place
/// with the others.
#[component]
fn FilterChip(
    filter: Filter,
    order: usize,
    presence: PresenceRow,
    #[props(!optional)] pressed: Option<&'static str>,
    on_remove: EventHandler<FilterKind>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = chip_presence_of(should_reduce_motion(), order);
    let presence = use_row_presence(presence, motion);
    let kind = filter.kind();
    let label = filter_label_of(&filter);
    let press_key = format!("chip-{}", kind.name());
    let is_pressed = pressed == Some(press_key.as_str());
    let remove_class = cn(&[CHIP_REMOVE, pressed_quiet_of(is_pressed)]);
    rsx! {
        li {
            class: "max-w-full",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            span { class: CHIP,
                span { class: "min-w-0 truncate", "{label}" }
                button {
                    r#type: "button",
                    "data-filter-remove": kind.name(),
                    aria_label: "Remove the filter {label}",
                    onclick: move |_| on_remove.call(kind),
                    class: remove_class,
                    XIcon { class: "size-3.5" }
                }
            }
        }
    }
}

/// The question box that turns a plain question into filters, and the
/// chips of the filters it found.
#[component]
pub fn AskBar(
    question: String,
    has_ask_failed: bool,
    filters: Vec<Filter>,
    #[props(!optional)] pressed: Option<&'static str>,
    on_type: EventHandler<String>,
    on_ask: EventHandler<()>,
    on_remove: EventHandler<FilterKind>,
    on_clear: EventHandler<()>,
) -> Element {
    let field_id = use_id();
    let label_for = field_id.clone();
    let hint_id = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let slide = use_layout_slide();
    let placement = placement_of(&filters);
    // Before the page drops a chip that has left or draws a new one, so the
    // slide reads where the others stood, as elements with
    // `layout='position'`.
    let travel = spring_of(reduce);
    slide.follow(&placement, &travel, reduce);
    let list = use_presence_list(&filters, Filter::kind, PresenceMode::PopLayout);
    let rows = list.rows();
    let chips: Vec<(&'static str, usize, PresenceRow, Filter)> = rows
        .into_iter()
        .map(|row| {
            let order = order_of(&filters, row.key);
            (row.key.name(), order, row.presence, row.item)
        })
        .collect();
    let has_filters = !filters.is_empty();
    let is_ask_pressed = pressed == Some("ask");
    let ask_class = cn(&["shrink-0", pressed_solid_of(is_ask_pressed)]);
    let described_by = described_by_of(has_ask_failed, &hint_id);
    let ask = move |event: FormEvent| {
        event.prevent_default();
        on_ask.call(());
    };
    rsx! {
        section { aria_label: "Ask the table", class: "flex flex-col gap-2",
            form { onsubmit: ask, class: "flex flex-col gap-1.5",
                div { class: "flex items-center gap-2",
                    label {
                        r#for: label_for,
                        class: "text-muted-foreground shrink-0 text-[13px]",
                        "Show me"
                    }
                    Input {
                        id: field_id,
                        "data-ask-field": "true",
                        autocomplete: "off",
                        placeholder: ASK_EXAMPLE,
                        value: question,
                        aria_invalid: "{has_ask_failed}",
                        aria_describedby: described_by,
                        on_value_change: on_type,
                    }
                    Button { r#type: "submit", class: ask_class, "Ask" }
                }
                Fold { open: has_ask_failed,
                    p { id: hint_id, class: "text-destructive-ink text-xs", {ASK_FAILED_LINE} }
                }
            }
            div { class: "flex min-h-7 flex-wrap items-center gap-x-2 gap-y-1.5",
                if !has_filters {
                    p { class: "text-muted-foreground text-xs",
                        "Name a plan, a region, seats over or under a number, or what renews this quarter"
                    }
                }
                ul {
                    aria_label: "Filters",
                    class: "relative flex flex-wrap items-center gap-1.5",
                    "data-ndekoui-slide": slide.mark(),
                    onmounted: move |event| slide.on_mounted(event),
                    for (name, order, presence, filter) in chips {
                        FilterChip {
                            key: "{name}",
                            filter,
                            order,
                            presence,
                            pressed,
                            on_remove,
                        }
                    }
                }
                if has_filters {
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        onclick: move |_| on_clear.call(()),
                        class: "text-muted-foreground",
                        "Clear filters"
                    }
                }
            }
        }
    }
}
