use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::ChevronsUpDownIcon;
use ndekoui_dioxus::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

use self::parts::inline_listbox::{
    InlineListbox, LISTBOX_PADDING_PX, ListOption, OPTION_HEIGHT_PX, index_of_option,
    label_of_value, option_value_at,
};
use self::parts::use_inline_listbox::{InlineListboxControl, use_inline_listbox};
use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::use_kept_height::use_kept_height;
use crate::components::demonstration::hold;
use crate::components::chat_motion::Swap;
use crate::components::live_region::LiveRegion;

const SLIDE_THRESHOLD_PX: f64 = 6.0;

const TRIGGER: &str = "bg-card hairline-ring ring-foreground/12 flex h-8 w-full cursor-pointer touch-none items-center justify-between gap-2 rounded-md px-2 text-[13px] shadow-[0_1px_2px_rgb(0_0_0/0.05)] dark:bg-foreground/[0.04] dark:ring-foreground/15 outline-none select-none focus-visible:ring-ring/25 focus-visible:ring-[3px]";

/// Keeps the pointer on the trigger marked `__ID__` while it slides, as
/// `setPointerCapture` does in React.
const CAPTURE_POINTER: &str = r#"
const trigger = document.getElementById("__ID__");
if (trigger) {
  try {
    trigger.setPointerCapture(__POINTER__);
  } catch (error) {}
}
"#;

const EASE_IN_OUT: CubicBezier = CubicBezier::new(0.42, 0.0, 0.58, 1.0);
const LIST_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.23, 1.0, 0.32, 1.0));
const LIST_EXIT: Transition = Transition::tween(0.1, EASE_IN_OUT);

const fn list_motion(enter_scale: f64) -> PresenceMotion {
    PresenceMotion {
        initial: Target {
            opacity: Some(0.0),
            scale: Some(enter_scale),
            ..Target::NONE
        },
        animate: Target {
            opacity: Some(1.0),
            scale: Some(1.0),
            ..Target::NONE
        },
        exit: Target {
            opacity: Some(0.0),
            ..Target::NONE
        },
        transition: LIST_TRANSITION,
        delay: 0.0,
        exit_transition: LIST_EXIT,
        exit_delay: 0.0,
    }
}

const LIST_MOTION: PresenceMotion = list_motion(0.96);
const STILL_LIST_MOTION: PresenceMotion = list_motion(1.0);

/// Where a press on the trigger started, and whether it has slid since.
#[derive(Clone, Copy)]
struct Press {
    x: f64,
    y: f64,
    has_slid: bool,
}

fn list_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return STILL_LIST_MOTION;
    }
    LIST_MOTION
}

fn list_top_of(index: usize) -> f64 {
    let rows_above = index as f64 * OPTION_HEIGHT_PX;
    -(LISTBOX_PADDING_PX + rows_above)
}

fn origin_y_of(index: usize) -> f64 {
    let rows_above = index as f64 * OPTION_HEIGHT_PX;
    let row_center = OPTION_HEIGHT_PX / 2.0;
    LISTBOX_PADDING_PX + rows_above + row_center
}

/// The list opens over its trigger with the current row in the trigger's
/// place.
fn list_style_of(index: usize) -> String {
    let top = list_top_of(index);
    let origin = origin_y_of(index);
    let side = -LISTBOX_PADDING_PX;
    format!("top: {top}px; left: {side}px; right: {side}px; transform-origin: 50% {origin}px")
}

fn shown_id_of(is_mounted: bool, id: &str) -> Option<String> {
    if is_mounted {
        return Some(id.to_string());
    }
    None
}

/// A select whose list opens over its trigger: press, slide to a row and
/// let go to pick it, or open it with a tap or the keyboard.
#[component]
fn SlideSelect(
    #[props(into)] label: String,
    control: InlineListboxControl,
    #[props(into)] class: Option<String>,
) -> Element {
    let options = control.options;
    let value = control.value;
    let root_id = use_id();
    let trigger_id = use_id();
    let mut is_mounted = use_signal(|| false);
    let shown_root_id = shown_id_of(is_mounted(), &root_id);
    let shown_trigger_id = shown_id_of(is_mounted(), &trigger_id);
    let press = use_hook(|| CopyValue::new(None::<Press>));
    let should_reduce_motion = use_prefers_reduced_motion();
    let listbox = use_inline_listbox(control, shown_root_id.clone());
    let is_open = listbox.is_open();
    let current_index = index_of_option(options, value).unwrap_or_default();
    let current_label = label_of_value(options, value);
    let presence = use_presence(is_open, list_motion_of(should_reduce_motion()));
    let start_press = move |event: PointerEvent| {
        let is_primary = event.trigger_button() == Some(MouseButton::Primary);
        if !is_primary {
            return;
        }
        let pointer_text = event.pointer_id().to_string();
        let script = CAPTURE_POINTER.replace("__ID__", &trigger_id);
        let script = script.replace("__POINTER__", &pointer_text);
        document::eval(&script);
        let point = event.client_coordinates();
        let start = Press {
            x: point.x,
            y: point.y,
            has_slid: false,
        };
        let mut press = press;
        press.set(Some(start));
        listbox.open_around();
    };
    let slide_press = move |event: PointerEvent| {
        let Some(mut start) = press.cloned() else {
            return;
        };
        let point = event.client_coordinates();
        let travel = (point.x - start.x).hypot(point.y - start.y);
        if travel > SLIDE_THRESHOLD_PX {
            start.has_slid = true;
            let mut press = press;
            press.set(Some(start));
        }
        if !start.has_slid {
            return;
        }
        let list_id = listbox.list_id();
        spawn(async move {
            let under = option_value_at(&list_id, options, point.x, point.y).await;
            listbox.change_highlight(under);
        });
    };
    let end_press = move |event: PointerEvent| {
        let start = press.cloned();
        let mut press = press;
        press.set(None);
        let Some(start) = start else {
            return;
        };
        if !start.has_slid {
            return;
        }
        let point = event.client_coordinates();
        let list_id = listbox.list_id();
        spawn(async move {
            let under = option_value_at(&list_id, options, point.x, point.y).await;
            let Some(under) = under else {
                listbox.close();
                return;
            };
            listbox.pick(under);
        });
    };
    let cancel_press = move |_: PointerEvent| {
        let mut press = press;
        press.set(None);
        listbox.close();
    };
    let handle_key = move |event: KeyboardEvent| listbox.handle_key(&event);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&["relative", &caller_classes]);
    let place = list_style_of(current_index);
    let look = presence.style();
    let list_style = format!("{place};{look}");
    let on_highlight = move |next: Option<&'static str>| listbox.change_highlight(next);
    let on_pick = move |next: &'static str| listbox.pick(next);
    rsx! {
        div {
            id: shown_root_id,
            onmounted: move |_| is_mounted.set(true),
            class: classes,
            button {
                id: shown_trigger_id,
                r#type: "button",
                role: "combobox",
                "aria-label": "{label}",
                "aria-haspopup": "listbox",
                "aria-expanded": "{is_open}",
                "aria-controls": listbox.controls_id(),
                "aria-activedescendant": listbox.active_id(),
                onpointerdown: start_press,
                onpointermove: slide_press,
                onpointerup: end_press,
                onpointercancel: cancel_press,
                onkeydown: handle_key,
                class: TRIGGER,
                Swap { swap_key: value, class: "min-w-0",
                    span { class: "truncate", "{current_label}" }
                }
                ChevronsUpDownIcon { class: "text-muted-foreground size-3.5 shrink-0" }
            }
            if presence.is_mounted() {
                div {
                    style: list_style,
                    "data-ndekoui-presence": presence.mark(),
                    onmounted: move |event| presence.on_mounted(event),
                    class: "absolute z-30",
                    InlineListbox {
                        id: listbox.list_id(),
                        label: label.clone(),
                        options,
                        value,
                        highlighted: listbox.active_value(),
                        on_highlight,
                        on_pick,
                    }
                }
            }
        }
    }
}

/// A setting of the event.
#[derive(Clone, Copy, PartialEq)]
enum SettingId {
    Repeat,
    Alert,
    Calendar,
}

impl SettingId {
    fn index(self) -> usize {
        match self {
            Self::Repeat => 0,
            Self::Alert => 1,
            Self::Calendar => 2,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Setting {
    id: SettingId,
    label: &'static str,
    options: &'static [ListOption],
}

const REPEAT_OPTIONS: [ListOption; 5] = [
    ListOption {
        value: "never",
        label: "Never",
    },
    ListOption {
        value: "day",
        label: "Every day",
    },
    ListOption {
        value: "week",
        label: "Every week",
    },
    ListOption {
        value: "month",
        label: "Every month",
    },
    ListOption {
        value: "year",
        label: "Every year",
    },
];

const ALERT_OPTIONS: [ListOption; 5] = [
    ListOption {
        value: "none",
        label: "None",
    },
    ListOption {
        value: "start",
        label: "At time of event",
    },
    ListOption {
        value: "5",
        label: "5 minutes before",
    },
    ListOption {
        value: "15",
        label: "15 minutes before",
    },
    ListOption {
        value: "60",
        label: "1 hour before",
    },
];

const CALENDAR_OPTIONS: [ListOption; 4] = [
    ListOption {
        value: "work",
        label: "Work",
    },
    ListOption {
        value: "home",
        label: "Home",
    },
    ListOption {
        value: "family",
        label: "Family",
    },
    ListOption {
        value: "birthdays",
        label: "Birthdays",
    },
];

const SETTINGS: [Setting; 3] = [
    Setting {
        id: SettingId::Repeat,
        label: "Repeat",
        options: &REPEAT_OPTIONS,
    },
    Setting {
        id: SettingId::Alert,
        label: "Alert",
        options: &ALERT_OPTIONS,
    },
    Setting {
        id: SettingId::Calendar,
        label: "Calendar",
        options: &CALENDAR_OPTIONS,
    },
];

type Values = [&'static str; 3];

type Highlights = [Option<&'static str>; 3];

const NO_HIGHLIGHTS: Highlights = [None, None, None];

const RESTING_VALUES: Values = ["week", "15", "home"];

/// Three settings of a new event, each a select that opens over its
/// trigger, played on their own until a person takes over.
#[component]
pub fn Select52() -> Element {
    let mut values = use_signal(|| RESTING_VALUES);
    let mut open_id = use_signal(|| None::<SettingId>);
    let mut highlights = use_signal(|| NO_HIGHLIGHTS);
    let mut announcement = use_signal(String::new);
    let mut highlight_for = move |id: SettingId, value: Option<&'static str>| {
        highlights.write()[id.index()] = value;
    };
    let mut open_list = move |id: SettingId| {
        open_id.set(Some(id));
        let value = values.peek()[id.index()];
        highlight_for(id, Some(value));
    };
    let mut pick_from_demo = move |id: SettingId, value: &'static str| {
        values.write()[id.index()] = value;
        open_id.set(None);
        highlight_for(id, None);
    };
    let autoplay = use_autoplay(
        vec![
            AutoplayStep::new(2400.0, move || open_list(SettingId::Repeat)),
            AutoplayStep::new(900.0, move || {
                highlight_for(SettingId::Repeat, Some("month"))
            }),
            AutoplayStep::new(700.0, move || highlight_for(SettingId::Repeat, Some("day"))),
            AutoplayStep::new(900.0, move || pick_from_demo(SettingId::Repeat, "day")),
            AutoplayStep::new(1800.0, move || open_list(SettingId::Alert)),
            AutoplayStep::new(900.0, move || highlight_for(SettingId::Alert, Some("5"))),
            AutoplayStep::new(700.0, move || {
                highlight_for(SettingId::Alert, Some("start"))
            }),
            AutoplayStep::new(900.0, move || pick_from_demo(SettingId::Alert, "start")),
            AutoplayStep::new(1800.0, move || open_list(SettingId::Calendar)),
            AutoplayStep::new(900.0, move || {
                highlight_for(SettingId::Calendar, Some("family"));
            }),
            AutoplayStep::new(900.0, move || pick_from_demo(SettingId::Calendar, "family")),
            AutoplayStep::new(1600.0, hold),
        ],
        AutoplayOptions::new().loop_after(2400.0).on_reset(move || {
            values.set(RESTING_VALUES);
            open_id.set(None);
            highlights.set(NO_HIGHLIGHTS);
        }),
    );
    let kept = use_kept_height();
    let shown_values = values();
    let shown_open_id = open_id();
    let shown_highlights = highlights();
    rsx! {
        div {
            class: "min-h-[22rem] w-full max-w-sm pt-4 pb-14",
            "data-ndekoui-autoplay": autoplay.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                autoplay.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            section {
                "aria-label": "New event",
                class: "bg-foreground/[0.025] rounded-xl p-1",
                h3 { class: "px-3 py-2.5 text-sm font-medium", "New event" }
                for setting in SETTINGS {
                    div {
                        key: "{setting.label}",
                        class: "flex h-12 items-center justify-between gap-3 px-3",
                        span { class: "text-[13px]", "{setting.label}" }
                        SlideSelect {
                            label: setting.label,
                            control: InlineListboxControl {
                                options: setting.options,
                                value: shown_values[setting.id.index()],
                                on_value_change: Callback::new(move |value: &'static str| {
                                    values.write()[setting.id.index()] = value;
                                    let option = setting
                                        .options
                                        .iter()
                                        .find(|candidate| candidate.value == value);
                                    if let Some(option) = option {
                                        let message = format!("{}: {}", setting.label, option.label);
                                        announcement.set(message);
                                    }
                                }),
                                open: shown_open_id == Some(setting.id),
                                on_open_change: Callback::new(move |is_open: bool| {
                                    if is_open {
                                        open_id.set(Some(setting.id));
                                        return;
                                    }
                                    let is_this = *open_id.peek() == Some(setting.id);
                                    if is_this {
                                        open_id.set(None);
                                    }
                                }),
                                highlighted: shown_highlights[setting.id.index()],
                                on_highlighted_change: Callback::new(move |value: Option<&'static str>| {
                                    highlight_for(setting.id, value);
                                }),
                            },
                            class: "w-44",
                        }
                    }
                }
            }
            LiveRegion { message: announcement() }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
