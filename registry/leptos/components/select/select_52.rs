use leptos::ev::{KeyboardEvent, PointerEvent};
use leptos::html::{Button, Div};
use leptos::prelude::*;
use leptos::web_sys::Element;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::ChevronsUpDownIcon;
use ndekoui_leptos::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_leptos::use_prefers_reduced_motion;

use super::parts::inline_listbox::{
    InlineListbox, LISTBOX_PADDING_PX, ListOption, OPTION_HEIGHT_PX, index_of_option,
    label_of_value, option_value_at,
};
use super::parts::use_inline_listbox::{InlineListboxControl, use_inline_listbox};
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::demonstration::hold;
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::live_region::LiveRegion;

const SLIDE_THRESHOLD_PX: f64 = 6.0;

const TRIGGER: &str = "bg-card hairline-ring ring-foreground/12 flex h-8 w-full cursor-pointer touch-none items-center justify-between gap-2 rounded-md px-2 text-[13px] shadow-[0_1px_2px_rgb(0_0_0/0.05)] dark:bg-foreground/[0.04] dark:ring-foreground/15 outline-none select-none focus-visible:ring-ring/25 focus-visible:ring-[3px]";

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

fn expanded_of(is_open: bool) -> &'static str {
    if is_open {
        return "true";
    }
    "false"
}

/// A select whose list opens over its trigger: press, slide to a row and
/// let go to pick it, or open it with a tap or the keyboard.
#[component]
fn SlideSelect(
    #[prop(into)] label: String,
    control: InlineListboxControl,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let options = control.options;
    let root = NodeRef::<Div>::new();
    let root_element = Signal::derive_local(move || root.get().map(Element::from));
    let trigger = NodeRef::<Button>::new();
    let listbox_ref = NodeRef::<Div>::new();
    let press = StoredValue::new(None::<Press>);
    let should_reduce_motion = use_prefers_reduced_motion();
    let listbox = use_inline_listbox(control, root_element);
    let current_index = move || {
        let value = control.value.get();
        let index = index_of_option(options, value);
        index.unwrap_or_default()
    };
    let current_label = move || label_of_value(options, control.value.get());
    let swap_key = Signal::derive(move || control.value.get().to_string());
    let is_open = Signal::derive(move || listbox.is_open());
    let list_motion = Signal::derive(move || list_motion_of(should_reduce_motion.get()));
    let presence = use_presence(is_open, list_motion);
    let start_press = move |event: PointerEvent| {
        if event.button() != 0 {
            return;
        }
        if let Some(button) = trigger.get_untracked() {
            let _ = button.set_pointer_capture(event.pointer_id());
        }
        let start = Press {
            x: f64::from(event.client_x()),
            y: f64::from(event.client_y()),
            has_slid: false,
        };
        press.set_value(Some(start));
        listbox.open_around();
    };
    let slide_press = move |event: PointerEvent| {
        let Some(mut start) = press.get_value() else {
            return;
        };
        let x = f64::from(event.client_x());
        let y = f64::from(event.client_y());
        let travel = (x - start.x).hypot(y - start.y);
        if travel > SLIDE_THRESHOLD_PX {
            start.has_slid = true;
            press.set_value(Some(start));
        }
        if !start.has_slid {
            return;
        }
        let under = option_value_at(listbox_ref.get_untracked(), options, x, y);
        listbox.change_highlight(under);
    };
    let end_press = move |event: PointerEvent| {
        let start = press.get_value();
        press.set_value(None);
        let Some(start) = start else {
            return;
        };
        if !start.has_slid {
            return;
        }
        let x = f64::from(event.client_x());
        let y = f64::from(event.client_y());
        let under = option_value_at(listbox_ref.get_untracked(), options, x, y);
        let Some(under) = under else {
            listbox.close();
            return;
        };
        listbox.pick(under);
    };
    let cancel_press = move |_: PointerEvent| {
        press.set_value(None);
        listbox.close();
    };
    let handle_key = move |event: KeyboardEvent| listbox.handle_key(&event);
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&["relative", &caller_classes])
    };
    let expanded = move || expanded_of(listbox.is_open());
    let controls = move || listbox.controls_id();
    let active = move || listbox.active_id();
    let list_style = move || {
        let place = list_style_of(current_index());
        let look = presence.style();
        format!("{place};{look}")
    };
    let highlighted = Signal::derive(move || listbox.active_value());
    let on_highlight =
        Callback::new(move |value: Option<&'static str>| listbox.change_highlight(value));
    let on_pick = Callback::new(move |value: &'static str| listbox.pick(value));
    let label = StoredValue::new(label);
    view! {
        <div node_ref=root class=classes>
            <button
                node_ref=trigger
                type="button"
                role="combobox"
                aria-label=label.get_value()
                aria-haspopup="listbox"
                aria-expanded=expanded
                aria-controls=controls
                aria-activedescendant=active
                on:pointerdown=start_press
                on:pointermove=slide_press
                on:pointerup=end_press
                on:pointercancel=cancel_press
                on:keydown=handle_key
                class=TRIGGER
            >
                <Swap swap_key=swap_key class="min-w-0">
                    <span class="truncate">{current_label}</span>
                </Swap>
                <ChevronsUpDownIcon class="text-muted-foreground size-3.5 shrink-0" />
            </button>
            <Show when=move || presence.is_mounted()>
                <div style=list_style node_ref=presence.node() class="absolute z-30">
                    <InlineListbox
                        id=listbox.list_id()
                        label=label.get_value()
                        options=options
                        value=control.value
                        highlighted=highlighted
                        on_highlight=on_highlight
                        on_pick=on_pick
                        listbox_ref=listbox_ref
                    />
                </div>
            </Show>
        </div>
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
pub fn Select52() -> impl IntoView {
    let values = RwSignal::new(RESTING_VALUES);
    let open_id = RwSignal::new(None::<SettingId>);
    let highlights = RwSignal::new(NO_HIGHLIGHTS);
    let announcement = RwSignal::new(String::new());
    let highlight_for = move |id: SettingId, value: Option<&'static str>| {
        highlights.update(|current| current[id.index()] = value);
    };
    let open_list = move |id: SettingId| {
        open_id.set(Some(id));
        let value = values.get_untracked()[id.index()];
        highlight_for(id, Some(value));
    };
    let pick_from_demo = move |id: SettingId, value: &'static str| {
        values.update(|current| current[id.index()] = value);
        open_id.set(None);
        highlight_for(id, None);
    };
    let start_over = move || {
        values.set(RESTING_VALUES);
        open_id.set(None);
        highlights.set(NO_HIGHLIGHTS);
    };
    let steps = vec![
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
            highlight_for(SettingId::Calendar, Some("family"))
        }),
        AutoplayStep::new(900.0, move || pick_from_demo(SettingId::Calendar, "family")),
        AutoplayStep::new(1600.0, hold),
    ];
    let options = AutoplayOptions::new()
        .loop_after(2400.0)
        .on_reset(start_over);
    let autoplay = use_autoplay::<Div>(steps, options);
    use_kept_height(autoplay.node_ref);
    let rows = move || {
        SETTINGS
            .iter()
            .map(|setting| {
                let id = setting.id;
                let setting_label = setting.label;
                let setting_options = setting.options;
                let change_from_person = Callback::new(move |value: &'static str| {
                    values.update(|current| current[id.index()] = value);
                    let option = setting_options
                        .iter()
                        .find(|candidate| candidate.value == value);
                    if let Some(option) = option {
                        let message = format!("{setting_label}: {}", option.label);
                        announcement.set(message);
                    }
                });
                let change_open = Callback::new(move |is_open: bool| {
                    if is_open {
                        open_id.set(Some(id));
                        return;
                    }
                    open_id.update(|current| {
                        let is_this = *current == Some(id);
                        if is_this {
                            *current = None;
                        }
                    });
                });
                let change_highlight =
                    Callback::new(move |value: Option<&'static str>| highlight_for(id, value));
                let control = InlineListboxControl {
                    options: setting_options,
                    value: Signal::derive(move || values.get()[id.index()]),
                    on_value_change: change_from_person,
                    open: Signal::derive(move || open_id.get() == Some(id)),
                    on_open_change: change_open,
                    highlighted: Signal::derive(move || highlights.get()[id.index()]),
                    on_highlighted_change: change_highlight,
                };
                view! {
                    <div class="flex h-12 items-center justify-between gap-3 px-3">
                        <span class="text-[13px]">{setting_label}</span>
                        <SlideSelect label=setting_label control=control class="w-44" />
                    </div>
                }
            })
            .collect_view()
    };
    let message = Signal::derive(move || announcement.get());
    view! {
        <div node_ref=autoplay.node_ref class="min-h-[22rem] w-full max-w-sm pt-4 pb-14">
            <section aria-label="New event" class="bg-foreground/[0.025] rounded-xl p-1">
                <h3 class="px-3 py-2.5 text-sm font-medium">"New event"</h3>
                {rows}
            </section>
            <LiveRegion message=message />
        </div>
    }
}
