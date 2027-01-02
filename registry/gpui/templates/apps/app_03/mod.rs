pub mod data;
pub mod dom;
pub mod insights;
pub mod meetings;
pub mod model;
pub mod recorder_bar;
pub mod share_dialog;
pub mod store;
pub mod transcript;

use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::effect::{on_cleanup, start_interval, start_timeout, use_cleanup_effect};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{MenuIcon, ShareIcon};
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_is_narrow::use_is_narrow;
use crate::components::ui::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetSide};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

use self::dom::{focus_later, has_command, hold_typing};
use self::insights::Insights;
use self::meetings::Meetings;
use self::model::{Phase, Tab, first_recorder};
use self::recorder_bar::RecorderBar;
use self::share_dialog::ShareDialog;
use self::store::{Store, act};
use self::transcript::Transcript;

const SHEETS_BELOW_REM: f64 = 56.0;

const TICK_MS: u64 = 250;

const TICK_SECONDS: f64 = 0.25;

const WRITING_MS: u64 = 1800;

fn root_look() -> Look {
    Look::new()
        .bg(theme().background)
        .text_color(theme().foreground)
        .container()
        .h(vh(100.0))
        .min_h(rems(40.0))
        .w_full()
}

fn panel_look() -> Look {
    Look::new()
        .min_h_0()
        .min_w_0()
        .flex_col()
        .overflow_y_scroll()
        .at_container(px(896.0), |look| look.flex())
}

fn shown_when(is_shown: bool) -> Look {
    if is_shown {
        return Look::new().flex().flex_1();
    }
    Look::new().hidden()
}

fn inert_of(is_inert: bool) -> Option<bool> {
    is_inert.then_some(true)
}

fn tab_value_of(tab: Tab) -> &'static str {
    match tab {
        Tab::Transcript => "transcript",
        Tab::Notes => "notes",
    }
}

fn tab_from(value: &str) -> Tab {
    if value == "notes" {
        return Tab::Notes;
    }
    Tab::Transcript
}

fn press_shortcut(store: Store, key: &str) -> bool {
    match key {
        "r" => act(store, |recorder| recorder.toggle()),
        "b" => act(store, |recorder| recorder.mark()),
        "f" => act(store, |recorder| recorder.stop()),
        _ => return false,
    }
    true
}

struct MeetingHeader {
    key: Key,
    store: Store,
    on_open_list: EventHandler<()>,
}

component!(MeetingHeader);

impl MeetingHeader {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
            on_open_list: Callback::new(|_| {}),
        }
    }

    pub fn on_open_list(mut self, on_open_list: impl Fn(()) + 'static) -> Self {
        self.on_open_list = Callback::new(on_open_list);
        self
    }
}

impl RenderOnce for MeetingHeader {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            store,
            on_open_list,
            ..
        } = self;

        let title = store.read().meeting().map(|meeting| meeting.title.clone());
        let title = title.unwrap_or_default();
        let tab = store.read().tab;
        let segments = vec![
            Segment::new("transcript", "Transcript"),
            Segment::new("notes", "Summary"),
        ];
        let change = {
            let store = store.clone();
            move |value: String| {
                let tab = tab_from(&value);
                act(store, |recorder| recorder.tab = tab);
            }
        };
        div()
            .look(
                Look::new()
                    .flex()
                    .flex_shrink_0()
                    .flex_col()
                    .gap_2()
                    .px_3()
                    .pt_3()
                    .pb_2()
                    .at_container(px(896.0), |look| look.px_6()),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_1p5())
                    .child(
                        Button::new()
                            .look(Look::new().at_container(px(896.0), |look| look.hidden()))
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Icon)
                            .aria_label("Open the meetings")
                            .data("sheet-open=meetings", true)
                            .on_click(move |_| on_open_list.call(()))
                            .child(MenuIcon::new()),
                    )
                    .child(
                        html::input()
                            .look(
                                Look::new()
                                    .mx_neg_2()
                                    .min_w_0()
                                    .flex_1()
                                    .truncate()
                                    .rounded(theme().radius_md)
                                    .bg(transparent_black())
                                    .px_2()
                                    .py_1()
                                    .text_base()
                                    .line_height(rems(1.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .transition(Moves::COLORS, 150, Curve::Default)
                                    .placeholder(|look| look.text_color(theme().muted_foreground))
                                    .hover(|look| look.bg(theme().foreground.opacity(0.04)))
                                    .focus(|look| look.bg(theme().foreground.opacity(0.04))),
                            )
                            .r#type("text")
                            .aria_label("Meeting title")
                            .placeholder("Untitled meeting")
                            .value(title)
                            .on_input({
                                let store = store.clone();
                                move |event| act(store, |recorder| recorder.rename(event.value()))
                            })
                            .on_key_down(move |event| hold_typing(&event)),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().ml_2())
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .on_click(move |_| act(store, |recorder| recorder.is_sharing = true))
                            .child(ShareIcon::new())
                            .child("Share"),
                    ),
            )
            .child(
                Segments::new()
                    .look(Look::new().at_container(px(896.0), |look| look.hidden()))
                    .label("Meeting view")
                    .value(tab_value_of(tab))
                    .segments(segments)
                    .on_value_change(change),
            )
    }
}

struct DiscardDialog {
    key: Key,
    store: Store,
}

component!(DiscardDialog);

impl DiscardDialog {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
        }
    }
}

impl RenderOnce for DiscardDialog {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, .. } = self;

        let is_open = store.read().is_discarding;
        AlertDialog::new()
            .open(is_open)
            .on_open_change({
                let store = store.clone();
                move |is_open: bool| act(store, |recorder| recorder.is_discarding = is_open)
            })
            .child(
                AlertDialogContent::new()
                    .child(
                        AlertDialogHeader::new()
                            .child(AlertDialogTitle::new().child("Discard this recording?"))
                            .child(AlertDialogDescription::new().child(
                                "The sound and the transcript are deleted. This cannot be undone.",
                            )),
                    )
                    .child(
                        AlertDialogFooter::new()
                            .child(AlertDialogCancel::new().child("Keep recording"))
                            .child(
                                AlertDialogAction::new()
                                    .variant(ButtonVariant::Destructive)
                                    .on_click(move |_| act(store, |recorder| recorder.discard()))
                                    .child("Discard it"),
                            ),
                    ),
            )
    }
}

pub struct App03 {
    key: Key,
}

component!(App03);
ndekoui_gpui::default_new!(App03);

#[allow(dead_code)]
impl App03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for App03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let store: Store = use_signal(window, cx, first_recorder);
        let narrow = use_is_narrow(window, cx, SHEETS_BELOW_REM);
        let phase = use_memo(window, cx, {
            let store = store.clone();
            move || store.read().phase
        });
        let is_narrow = narrow.is_narrow();
        let is_list_shown = is_narrow && store.read().is_list_open;
        let tab = store.read().tab;
        let message = store.read().message.clone();

        use_cleanup_effect(window, cx, {
            let store = store.clone();
            move || match phase() {
                Phase::Recording => {
                    let beat = {
                        let store = store.clone();
                        move || act(store, |recorder| recorder.tick(TICK_SECONDS))
                    };
                    let timer = start_interval(beat, TICK_MS);
                    on_cleanup(move || timer.clear());
                }
                Phase::Writing => {
                    let finish = {
                        let store = store.clone();
                        move || act(store, |recorder| recorder.finish())
                    };
                    let timer = start_timeout(finish, WRITING_MS);
                    on_cleanup(move || timer.clear());
                }
                Phase::Idle | Phase::Paused => {}
            }
        });

        let press = {
            let store = store.clone();
            move |event: KeyDownEvent| {
                let recorder = store.peek();
                let is_asking = recorder.is_sharing || recorder.is_discarding;
                drop(recorder);
                let is_ignored = is_asking || has_command(&event);
                if is_ignored {
                    return;
                }
                if press_shortcut(store, &html::key_of(&event).to_string()) {
                    prevent_default();
                }
            }
        };
        let open_list = {
            let store = store.clone();
            move |()| {
                act(store, |recorder| recorder.is_list_open = true);
                focus_later("[data-sheet-close=\"meetings\"]");
            }
        };
        let close_list = {
            let store = store.clone();
            move |()| {
                act(store, |recorder| recorder.is_list_open = false);
                focus_later("[data-sheet-open=\"meetings\"]");
            }
        };

        html::tag()
            .look(root_look())
            .tabindex(-1)
            .on_key_down(press)
            .child(
                div()
                    .look(Look::new().relative().flex().h_full().overflow_hidden())
                    .child(
                        html::tag()
                            .look(Look::new().flex().min_w_0().flex_1())
                            .inert(inert_of(is_list_shown).is_some())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .bg(theme().sidebar)
                                            .hidden()
                                            .w_64()
                                            .flex_shrink_0()
                                            .p_3()
                                            .at_container(px(896.0), |look| look.flex()),
                                    )
                                    .role(Role::Complementary)
                                    .aria_label("Meetings")
                                    .child(Meetings::new(store)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new().relative().flex().min_w_0().flex_1().flex_col(),
                                    )
                                    .role(Role::Main)
                                    .child(MeetingHeader::new(store).on_open_list(open_list))
                                    .child(
                                        div()
                                            .look(Look::new().flex().min_h_0().flex_1())
                                            .child(
                                                div()
                                                    .look(cn([
                                                        panel_look(),
                                                        Look::new()
                                                            .at_container(px(896.0), |look| {
                                                                look.flex_1()
                                                            }),
                                                        shown_when(tab == Tab::Transcript),
                                                    ]))
                                                    .role(Role::Region)
                                                    .aria_label("Transcript")
                                                    .child(Transcript::new(store)),
                                            )
                                            .child(
                                                div()
                                                    .look(cn([
                                                        panel_look(),
                                                        Look::new()
                                                            .px_3()
                                                            .pt_2()
                                                            .at_container(px(896.0), |look| {
                                                                look.w_80().flex_none()
                                                            }),
                                                        shown_when(tab == Tab::Notes),
                                                    ]))
                                                    .role(Role::Region)
                                                    .aria_label("Summary and actions")
                                                    .child(Insights::new(store)),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .pointer_events_none()
                                                    .absolute()
                                                    .left_3()
                                                    .right_3()
                                                    .bottom_5()
                                                    .flex()
                                                    .justify_center(),
                                            )
                                            .child(RecorderBar::new(store)),
                                    ),
                            ),
                    )
                    .child(
                        InlineSheet::new()
                            .look(Look::new().at_container(px(896.0), |look| look.hidden()))
                            .name("meetings")
                            .label("Meetings")
                            .close_label("Close the meetings")
                            .side(InlineSheetSide::Start)
                            .is_open(is_list_shown)
                            .panel_look(Look::new().bg(theme().sidebar).gap_1().p_3())
                            .on_close(close_list)
                            .when(is_narrow, |parent| parent.child(Meetings::new(store))),
                    )
                    .child(LiveRegion::new().message(message)),
            )
            .child(ShareDialog::new(store))
            .child(DiscardDialog::new(store))
            .child(narrow.probe())
    }
}
