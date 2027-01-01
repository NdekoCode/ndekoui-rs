use gpui::{ClickEvent, KeyDownEvent, Role};
use ndekoui_gpui::effect::{on_cleanup, start_interval, use_cleanup_effect};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{
    HourglassIcon, Icon, PhoneIcon, PhoneOffIcon, RotateCcwIcon, UploadCloudIcon,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const TICK_MS: u64 = 1000;

const FILES: usize = 24;

const FAILS_AT: usize = 15;

const FOCUS_SECONDS: usize = 25 * 60;

fn pill_look() -> Look {
    Look::new()
        .group("pill")
        .flex()
        .h_9()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .rounded_full()
        .px_3()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
        .when_data("aria-expanded", |look| {
            look.bg(theme().foreground.opacity(0.07))
        })
        .svg_look(|look| look.size_4())
}

fn dock_look() -> Look {
    Look::new()
        .surface_raised()
        .w_fit()
        .max_w_full()
        .overflow_hidden()
        .rounded(px(26.0))
}

fn panel_look() -> Look {
    Look::new()
        .flex()
        .w_80()
        .max_w_full()
        .flex_col()
        .gap_3()
        .px_4()
        .pt_4()
        .pb_2()
        .transition(Moves::OPACITY, 200, Curve::Default)
        .starting(|look| look.opacity(0.0))
}

fn track_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.07))
        .block()
        .h_1p5()
        .w_full()
        .overflow_hidden()
        .rounded_full()
}

fn fill_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .block()
        .h_full()
        .origin(0.0, 0.5)
        .rounded_full()
        .transition(Moves::MOVE, 500, Curve::Linear)
        .when_data("failed", |look| look.bg(theme().destructive))
        .motion_reduce(|look| look.no_transition())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Activity {
    Upload,
    Focus,
    Call,
}

#[derive(Clone, Debug, PartialEq)]
struct Desk {
    open: Option<Activity>,
    sent: usize,
    has_failed: bool,
    was_retried: bool,
    focus_left: usize,
    is_focus_paused: bool,
    call_seconds: Option<usize>,
    is_muted: bool,
}

impl Desk {
    fn new() -> Self {
        Self {
            open: Some(Activity::Upload),
            sent: 9,
            has_failed: false,
            was_retried: false,
            focus_left: FOCUS_SECONDS - 312,
            is_focus_paused: false,
            call_seconds: Some(147),
            is_muted: false,
        }
    }

    fn tick(&mut self) {
        self.tick_upload();
        if !self.is_focus_paused {
            self.focus_left = self.focus_left.saturating_sub(1);
        }
        if let Some(seconds) = self.call_seconds.as_mut() {
            *seconds += 1;
        }
    }

    fn tick_upload(&mut self) {
        let is_stopped = self.has_failed || self.sent == FILES;
        if is_stopped {
            return;
        }
        let drops_now = self.sent == FAILS_AT && !self.was_retried;
        if drops_now {
            self.has_failed = true;
            return;
        }
        self.sent += 1;
    }

    fn retry(&mut self) {
        self.has_failed = false;
        self.was_retried = true;
    }

    fn send_again(&mut self) {
        self.sent = 0;
        self.retry();
    }

    fn toggle(&mut self, activity: Activity) {
        if self.open == Some(activity) {
            self.open = None;
            return;
        }
        self.open = Some(activity);
    }

    fn hang_up(&mut self) {
        self.call_seconds = None;
        self.is_muted = false;
    }

    fn upload_text(&self) -> String {
        if self.has_failed {
            return "Upload stopped".to_string();
        }
        if self.sent == FILES {
            return "All files sent".to_string();
        }
        format!("{} of {FILES}", self.sent)
    }

    fn call_text(&self) -> String {
        match self.call_seconds {
            Some(seconds) => clock_of(seconds),
            None => "Call ended".to_string(),
        }
    }

    fn text_of(&self, activity: Activity) -> String {
        match activity {
            Activity::Upload => self.upload_text(),
            Activity::Focus => clock_of(self.focus_left),
            Activity::Call => self.call_text(),
        }
    }

    fn bar_style(&self) -> Look {
        let share = self.sent as f64 / FILES as f64;
        Look::new().scale_x(share as f32)
    }

    fn is_sending(&self) -> bool {
        !self.has_failed && self.sent < FILES
    }
}

fn clock_of(seconds: usize) -> String {
    let minutes = seconds / 60;
    let rest = seconds % 60;
    format!("{minutes}:{rest:02}")
}

fn name_of(activity: Activity) -> &'static str {
    match activity {
        Activity::Upload => "Upload",
        Activity::Focus => "Focus time",
        Activity::Call => "Call",
    }
}

fn icon_of(activity: Activity) -> Icon {
    match activity {
        Activity::Upload => UploadCloudIcon,
        Activity::Focus => HourglassIcon,
        Activity::Call => PhoneIcon,
    }
}

fn present_if(is_present: bool) -> Option<&'static str> {
    is_present.then_some("")
}

fn pause_text_of(is_paused: bool) -> &'static str {
    if is_paused {
        return "Resume";
    }
    "Pause"
}

fn mute_text_of(is_muted: bool) -> &'static str {
    if is_muted {
        return "Unmute";
    }
    "Mute"
}

struct UploadPanel {
    key: Key,
    desk: Signal<Desk>,
}

component!(UploadPanel);

impl UploadPanel {
    #[track_caller]
    pub fn new(desk: Signal<Desk>) -> Self {
        Self {
            key: Key::here(),
            desk,
        }
    }
}

impl RenderOnce for UploadPanel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { desk, .. } = self;

        div()
            .look(panel_look())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_baseline()
                            .justify_between()
                            .gap_2(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Shop window photos"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(desk.read().upload_text()),
                    ),
            )
            .child(
                div().look(track_look()).child(
                    div()
                        .look(cn([fill_look(), desk.read().bar_style()]))
                        .data("failed", present_if(desk.read().has_failed).is_some()),
                ),
            )
            .when(desk.read().has_failed, |parent| {
                parent.child(
                    div()
                        .look(Look::new().flex().items_center().justify_between().gap_2())
                        .role(Role::Alert)
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().destructive_ink)
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child("The connection dropped after 15 files."),
                        )
                        .child(
                            Button::new()
                                .size(ButtonSize::Sm)
                                .variant(ButtonVariant::Outline)
                                .on_click({
                                    let desk = desk.clone();
                                    move |_| desk.write().retry()
                                })
                                .child(RotateCcwIcon::new())
                                .child("Go on"),
                        ),
                )
            })
            .when(desk.read().is_sending(), |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child("You can close this, the upload goes on."),
                )
            })
            .when(desk.read().sent == FILES, |parent| {
                parent.child(
                    div()
                        .look(Look::new().flex().items_center().justify_between().gap_2())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().success_foreground)
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child("24 photos are in the shared folder."),
                        )
                        .child(
                            Button::new()
                                .size(ButtonSize::Sm)
                                .variant(ButtonVariant::Ghost)
                                .on_click(move |_| desk.write().send_again())
                                .child("Send again"),
                        ),
                )
            })
    }
}

struct FocusPanel {
    key: Key,
    desk: Signal<Desk>,
}

component!(FocusPanel);

impl FocusPanel {
    #[track_caller]
    pub fn new(desk: Signal<Desk>) -> Self {
        Self {
            key: Key::here(),
            desk,
        }
    }
}

impl RenderOnce for FocusPanel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { desk, .. } = self;

        let toggle_pause = {
            let desk = desk.clone();
            move |_: ClickEvent| {
                let is_paused = desk.peek().is_focus_paused;
                desk.write().is_focus_paused = !is_paused;
            }
        };
        div()
            .look(panel_look())
            .child(
                div()
                    .look(Look::new().flex().items_center().justify_between().gap_2())
                    .child(
                        div()
                            .look(Look::new().flex().flex_col())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Write the spring menu"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Notifications wait until the end"),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_2xl()
                                    .line_height(rems(2.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .tabular(),
                            )
                            .child(clock_of(desk.read().focus_left)),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().gap_1p5())
                    .child(
                        Button::new()
                            .size(ButtonSize::Sm)
                            .variant(ButtonVariant::Outline)
                            .on_click(toggle_pause)
                            .child(pause_text_of(desk.read().is_focus_paused)),
                    )
                    .child(
                        Button::new()
                            .size(ButtonSize::Sm)
                            .variant(ButtonVariant::Ghost)
                            .on_click(move |_| desk.write().focus_left = FOCUS_SECONDS)
                            .child("Start over"),
                    ),
            )
    }
}

struct CallPanel {
    key: Key,
    desk: Signal<Desk>,
}

component!(CallPanel);

impl CallPanel {
    #[track_caller]
    pub fn new(desk: Signal<Desk>) -> Self {
        Self {
            key: Key::here(),
            desk,
        }
    }
}

impl RenderOnce for CallPanel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { desk, .. } = self;

        let toggle_mute = {
            let desk = desk.clone();
            move |_: ClickEvent| {
                let is_muted = desk.peek().is_muted;
                desk.write().is_muted = !is_muted;
            }
        };
        div().look(panel_look()).child(
            div()
                .look(Look::new().flex().items_center().gap_3())
                .child(
                    Avatar::new()
                        .look(Look::new().size_9())
                        .seed("Tove Lindahl"),
                )
                .child(
                    div()
                        .look(Look::new().flex().min_w_0().flex_1().flex_col())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .truncate()
                                        .text_sm()
                                        .line_height(rems(1.25))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child("Tove Lindahl"),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.0))
                                        .tabular(),
                                )
                                .child(desk.read().call_text()),
                        ),
                )
                .map(|parent| {
                    if desk.read().call_seconds.is_some() {
                        return parent.child(
                            div()
                                .look(Look::new().flex().gap_1p5())
                                .child(
                                    Button::new()
                                        .size(ButtonSize::Sm)
                                        .variant(ButtonVariant::Outline)
                                        .aria_pressed(desk.read().is_muted)
                                        .on_click(toggle_mute)
                                        .child(mute_text_of(desk.read().is_muted)),
                                )
                                .child(
                                    Button::new()
                                        .size(ButtonSize::Sm)
                                        .variant(ButtonVariant::Destructive)
                                        .on_click(move |_| desk.write().hang_up())
                                        .child(PhoneOffIcon::new())
                                        .child("Hang up"),
                                ),
                        );
                    }
                    parent.child(
                        Button::new()
                            .size(ButtonSize::Sm)
                            .variant(ButtonVariant::Outline)
                            .on_click(move |_| desk.write().call_seconds = Some(0))
                            .child(PhoneIcon::new())
                            .child("Call back"),
                    )
                }),
        )
    }
}

pub struct Dock04 {
    key: Key,
}

component!(Dock04);
ndekoui_gpui::default_new!(Dock04);

#[allow(dead_code)]
impl Dock04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Dock04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let desk = use_signal(window, cx, Desk::new);
        use_cleanup_effect(window, cx, {
            let desk = desk.clone();
            move || {
                let timer = start_interval(
                    {
                        let desk = desk.clone();
                        move || desk.write().tick()
                    },
                    TICK_MS,
                );
                on_cleanup(move || timer.clear());
            }
        });
        let press_key = {
            let desk = desk.clone();
            move |event: KeyDownEvent| {
                if html::key_of(&event).to_string() == "Escape" {
                    desk.write().open = None;
                }
            }
        };
        html::tag()
            .look(
                Look::new()
                    .flex()
                    .h_56()
                    .w_full()
                    .max_w(rems(28.0))
                    .items_end()
                    .justify_center(),
            )
            .role(Role::Region)
            .aria_label("Activity dock")
            .on_key_down(press_key)
            .child(
                div().look(dock_look()).child(
                    AnimatedSize::new()
                        .when(desk.read().open == Some(Activity::Upload), |parent| {
                            parent.child(UploadPanel::new(desk))
                        })
                        .when(desk.read().open == Some(Activity::Focus), |parent| {
                            parent.child(FocusPanel::new(desk))
                        })
                        .when(desk.read().open == Some(Activity::Call), |parent| {
                            parent.child(CallPanel::new(desk))
                        })
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .gap_0p5()
                                        .p_1p5(),
                                )
                                .children(
                                    [Activity::Upload, Activity::Focus, Activity::Call]
                                        .into_iter()
                                        .map(|activity| {
                                            html::button()
                                                .key(format!("{activity:?}"))
                                                .look(pill_look())
                                                .aria_label(name_of(activity))
                                                .aria_expanded(desk.read().open == Some(activity))
                                                .on_click({
                                                    let activity = activity.clone();
                                                    let desk = desk.clone();
                                                    move |_| desk.write().toggle(activity)
                                                })
                                                .child(
                                                    (icon_of(activity)).draw().into_any_element(),
                                                )
                                                .child(
                                                    div()
                                                        .look(Look::new().tabular())
                                                        .child(desk.read().text_of(activity)),
                                                )
                                        }),
                                ),
                        ),
                ),
            )
    }
}
