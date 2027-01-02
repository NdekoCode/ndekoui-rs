use gpui::{KeyDownEvent, Pixels, Point, Role, deferred};
use gpui_base::POPUP_PRIORITY;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::ChevronsUpDownIcon;
use ndekoui_gpui::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_gpui::pointer_area::{PointerStep, use_pointer_area};
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::demonstration::hold;
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::live_region::LiveRegion;

use super::parts::inline_listbox::{
    InlineListbox, LISTBOX_PADDING_PX, ListOption, OPTION_HEIGHT_PX, index_of_option,
    label_of_value, option_value_at,
};
use super::parts::use_inline_listbox::{InlineListboxControl, use_inline_listbox};

const SLIDE_THRESHOLD_PX: f64 = 6.0;

fn trigger_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().foreground.opacity(0.12))
        .flex()
        .h_8()
        .w_full()
        .cursor_pointer()
        .items_center()
        .justify_between()
        .gap_2()
        .rounded(theme().radius_md)
        .px_2()
        .text_size(px(13.0))
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.05)).blur_radius(px(2.0))])
        .select_none()
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .dark(|look| {
            look.bg(theme().foreground.opacity(0.04))
                .ring_color(theme().foreground.opacity(0.15))
        })
}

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

#[derive(Clone, Copy)]
struct Press {
    start: Point<Pixels>,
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

/// The share of the list height where the chosen row stands.
fn origin_share_of(index: usize, count: usize) -> f64 {
    let rows_above = index as f64 * OPTION_HEIGHT_PX;
    let row_center = OPTION_HEIGHT_PX / 2.0;
    let center = LISTBOX_PADDING_PX + rows_above + row_center;
    let height = LISTBOX_PADDING_PX * 2.0 + count as f64 * OPTION_HEIGHT_PX;
    center / height
}

fn list_style_of(index: usize, count: usize) -> Look {
    let top = list_top_of(index);
    let origin = origin_share_of(index, count);
    let side = -LISTBOX_PADDING_PX;
    cn([
        Look::new()
            .top(px(top as f32))
            .left(px(side as f32))
            .right(px(side as f32)),
        Look::new().origin(0.5, origin as f32),
    ])
}

fn shown_id_of(is_mounted: bool, id: &str) -> Option<String> {
    if is_mounted {
        return Some(id.to_string());
    }
    None
}

struct SlideSelect {
    key: Key,
    label: String,
    control: InlineListboxControl,
    look: Option<Look>,
}

component!(SlideSelect);

impl SlideSelect {
    #[track_caller]
    pub fn new(control: InlineListboxControl) -> Self {
        Self {
            key: Key::here(),
            label: String::new(),
            control,
            look: None,
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for SlideSelect {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            label,
            control,
            look,
            ..
        } = self;

        let options = control.options;
        let value = control.value;
        let root_id = use_id(window, cx);
        let trigger_id = use_id(window, cx);
        let is_mounted = use_signal(window, cx, || false);
        let shown_root_id = shown_id_of(is_mounted(), &root_id);
        let shown_trigger_id = shown_id_of(is_mounted(), &trigger_id);
        let press = use_hook(window, cx, || CopyValue::new(None::<Press>));
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let listbox = use_inline_listbox(window, cx, control, shown_root_id.clone());
        let is_open = listbox.is_open();
        let current_index = index_of_option(options, value).unwrap_or_default();
        let current_label = label_of_value(options, value);
        let presence = use_presence(window, cx, is_open, list_motion_of(should_reduce_motion()));
        let start_press = {
            let listbox = listbox.clone();
            move |position: Point<Pixels>| {
                press.set(Some(Press {
                    start: position,
                    has_slid: false,
                }));
                listbox.open_around();
            }
        };
        let slide_press = {
            let listbox = listbox.clone();
            move |position: Point<Pixels>| {
                let Some(mut current) = press.cloned() else {
                    return;
                };
                let travel = (position - current.start).magnitude();
                if travel > SLIDE_THRESHOLD_PX {
                    current.has_slid = true;
                    press.set(Some(current));
                }
                if !current.has_slid {
                    return;
                }
                let under = option_value_at(&listbox.list_id(), options, position);
                listbox.change_highlight(under);
            }
        };
        let end_press = {
            let listbox = listbox.clone();
            move |position: Point<Pixels>| {
                let ended = press.cloned();
                press.set(None);
                let has_slid = ended.is_some_and(|press| press.has_slid);
                if !has_slid {
                    return;
                }
                let under = option_value_at(&listbox.list_id(), options, position);
                match under {
                    Some(under) => listbox.pick(under),
                    None => listbox.close(),
                }
            }
        };
        let area = use_pointer_area(window, cx);
        let handle_key = {
            let listbox = listbox.clone();
            move |event: KeyDownEvent| listbox.handle_key(&event)
        };
        let caller_looks = look.unwrap_or_default();
        let looks = cn([Look::new().relative(), caller_looks]);
        let place = list_style_of(current_index, options.len());
        let own_look = presence.look();
        let list_style = cn([place, own_look]);
        let on_highlight = {
            let listbox = listbox.clone();
            move |next: Option<&'static str>| listbox.change_highlight(next)
        };
        let on_pick = {
            let listbox = listbox.clone();
            move |next: &'static str| listbox.pick(next)
        };
        html::tag()
            .look(looks)
            .when_some(shown_root_id, |parent, text| parent.id(text))
            .on_mounted(move |_| is_mounted.set(true))
            .child(
                html::button()
                    .look(trigger_look())
                    .when_some(shown_trigger_id, |parent, text| parent.id(text))
                    .role(Role::ComboBox)
                    .aria_label(label.clone())
                    .aria_haspopup("listbox")
                    .aria_expanded(is_open)
                    .on_key_down(handle_key)
                    .child(area.layer(move |step, spot| match step {
                        PointerStep::Press => start_press(spot.position),
                        PointerStep::Drag => slide_press(spot.position),
                        PointerStep::Release => end_press(spot.position),
                        PointerStep::Hover | PointerStep::Leave => {}
                    }))
                    .child(
                        Swap::new()
                            .look(Look::new().min_w_0())
                            .swap_key(value)
                            .content(move || {
                                div().look(Look::new().truncate()).child(current_label)
                            }),
                    )
                    .child(
                        ChevronsUpDownIcon::new().look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .size_3p5()
                                .flex_shrink_0(),
                        ),
                    ),
            )
            .when(presence.is_mounted(), |parent| {
                let popup = div()
                    .look(cn([list_style, Look::new().absolute().z(30)]))
                    .child(
                        InlineListbox::new(options)
                            .id(listbox.list_id())
                            .label(label.clone())
                            .value(value)
                            .when_some(listbox.active_value(), |parent, highlighted| {
                                parent.highlighted(highlighted)
                            })
                            .on_highlight(on_highlight)
                            .on_pick(on_pick),
                    )
                    .carried(presence);
                parent.child(deferred(popup).with_priority(POPUP_PRIORITY))
            })
    }
}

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

pub struct Select52 {
    key: Key,
}

component!(Select52);
ndekoui_gpui::default_new!(Select52);

#[allow(dead_code)]
impl Select52 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Select52 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let values = use_signal(window, cx, || RESTING_VALUES);
        let open_id = use_signal(window, cx, || None::<SettingId>);
        let highlights = use_signal(window, cx, || NO_HIGHLIGHTS);
        let announcement = use_signal(window, cx, String::new);
        let highlight_for = {
            let highlights = highlights.clone();
            move |id: SettingId, value: Option<&'static str>| {
                highlights.write()[id.index()] = value;
            }
        };
        let open_list = {
            let highlight_for = highlight_for.clone();
            let open_id = open_id.clone();
            let values = values.clone();
            move |id: SettingId| {
                open_id.set(Some(id));
                let value = values.peek()[id.index()];
                highlight_for(id, Some(value));
            }
        };
        let pick_from_demo = {
            let highlight_for = highlight_for.clone();
            let open_id = open_id.clone();
            let values = values.clone();
            move |id: SettingId, value: &'static str| {
                values.write()[id.index()] = value;
                open_id.set(None);
                highlight_for(id, None);
            }
        };
        let autoplay = use_autoplay(
            window,
            cx,
            vec![
                AutoplayStep::new(2400.0, {
                    let open_list = open_list.clone();
                    move || open_list(SettingId::Repeat)
                }),
                AutoplayStep::new(900.0, {
                    let highlight_for = highlight_for.clone();
                    move || highlight_for(SettingId::Repeat, Some("month"))
                }),
                AutoplayStep::new(700.0, {
                    let highlight_for = highlight_for.clone();
                    move || highlight_for(SettingId::Repeat, Some("day"))
                }),
                AutoplayStep::new(900.0, {
                    let pick_from_demo = pick_from_demo.clone();
                    move || pick_from_demo(SettingId::Repeat, "day")
                }),
                AutoplayStep::new(1800.0, {
                    let open_list = open_list.clone();
                    move || open_list(SettingId::Alert)
                }),
                AutoplayStep::new(900.0, {
                    let highlight_for = highlight_for.clone();
                    move || highlight_for(SettingId::Alert, Some("5"))
                }),
                AutoplayStep::new(700.0, {
                    let highlight_for = highlight_for.clone();
                    move || highlight_for(SettingId::Alert, Some("start"))
                }),
                AutoplayStep::new(900.0, {
                    let pick_from_demo = pick_from_demo.clone();
                    move || pick_from_demo(SettingId::Alert, "start")
                }),
                AutoplayStep::new(1800.0, move || open_list(SettingId::Calendar)),
                AutoplayStep::new(900.0, {
                    let highlight_for = highlight_for.clone();
                    move || {
                        highlight_for(SettingId::Calendar, Some("family"));
                    }
                }),
                AutoplayStep::new(900.0, move || pick_from_demo(SettingId::Calendar, "family")),
                AutoplayStep::new(1600.0, hold),
            ],
            AutoplayOptions::new().loop_after(2400.0).on_reset({
                let highlights = highlights.clone();
                let open_id = open_id.clone();
                let values = values.clone();
                move || {
                    values.set(RESTING_VALUES);
                    open_id.set(None);
                    highlights.set(NO_HIGHLIGHTS);
                }
            }),
        );
        let kept = use_kept_height(window, cx);
        let shown_values = values();
        let shown_open_id = open_id();
        let shown_highlights = highlights();
        div()
            .look(cn([
                Look::new()
                    .min_h(rems(22.0))
                    .w_full()
                    .max_w_96()
                    .pt_4()
                    .pb(rems(3.5)),
                Look::new().min_h(kept.min_height()),
            ]))
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.025))
                            .rounded(theme().radius_xl)
                            .p_1(),
                    )
                    .role(Role::Region)
                    .aria_label("New event")
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .px_3()
                                    .py_2p5()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("New event"),
                    )
                    .children(SETTINGS.into_iter().map(|setting| {
                        div()
                            .id(setting.label)
                            .look(
                                Look::new()
                                    .flex()
                                    .h_12()
                                    .items_center()
                                    .justify_between()
                                    .gap_3()
                                    .px_3(),
                            )
                            .child(
                                div()
                                    .look(Look::new().text_size(px(13.0)))
                                    .child(setting.label),
                            )
                            .child(
                                SlideSelect::new(InlineListboxControl {
                                    options: setting.options,
                                    value: shown_values[setting.id.index()],
                                    on_value_change: Callback::new({
                                        let announcement = announcement.clone();
                                        let setting = setting.clone();
                                        let values = values.clone();
                                        move |value: &'static str| {
                                            values.write()[setting.id.index()] = value;
                                            let option = setting
                                                .options
                                                .iter()
                                                .find(|candidate| candidate.value == value);
                                            if let Some(option) = option {
                                                let message =
                                                    format!("{}: {}", setting.label, option.label);
                                                announcement.set(message);
                                            }
                                        }
                                    }),
                                    open: shown_open_id == Some(setting.id),
                                    on_open_change: Callback::new({
                                        let open_id = open_id.clone();
                                        let setting = setting.clone();
                                        move |is_open: bool| {
                                            if is_open {
                                                open_id.set(Some(setting.id));
                                                return;
                                            }
                                            let is_this = *open_id.peek() == Some(setting.id);
                                            if is_this {
                                                open_id.set(None);
                                            }
                                        }
                                    }),
                                    highlighted: shown_highlights[setting.id.index()],
                                    on_highlighted_change: Callback::new({
                                        let highlight_for = highlight_for.clone();
                                        let setting = setting.clone();
                                        move |value: Option<&'static str>| {
                                            highlight_for(setting.id, value);
                                        }
                                    }),
                                })
                                .look(Look::new().w(rems(11.0)))
                                .label(setting.label),
                            )
                    })),
            )
            .child(LiveRegion::new().message(announcement()))
            .child(autoplay.probe())
            .child(kept.probe())
    }
}
