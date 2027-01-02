use std::cell::Cell;
use std::rc::Rc;

use gpui::{Empty, Role};
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::icons::{AudioLinesIcon, MicIcon, MicOffIcon, PhoneOffIcon};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::Frames;

use crate::components::lib::media_clock::{format_clock, spoken_clock_of};
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::lib::speech_envelope::speech_level_at;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::live_duration::use_live_now;

use super::data::{CALL_TITLE, Speaker, TranscriptLine};
use super::session::CallStatus;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiscMode {
    Connecting,
    Listening,
    Speaking,
    Muted,
    Ended,
}

const LEVEL_EASING: f64 = 0.16;

const HALO_REACH: f64 = 0.22;

const OUTER_REACH: f64 = 0.42;

const VOICE_SEED: f64 = 2.4;

const RECENT_LINES: usize = 3;

fn panel_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .flex_col()
        .items_center()
        .gap_4()
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn core_look() -> Look {
    Look::new()
        .using(|look, vars| look.gem_plate(vars.color_or("gem", vars.current())))
        .relative()
        .flex()
        .size_16()
        .items_center()
        .justify_center()
        .rounded_full()
        .transition(Moves::COLORS, 300, Curve::Default)
        .at_container(px(768.0), |look| look.size_20())
}

fn line_text_look() -> Look {
    Look::new()
        .pb_2()
        .text_size(px(13.0))
        .line_height(relative(1.375))
        .transition(Moves::OPACITY, 300, Curve::Default)
}

fn word_of(mode: DiscMode) -> &'static str {
    match mode {
        DiscMode::Connecting => "Connecting",
        DiscMode::Listening => "Listening",
        DiscMode::Speaking => "Speaking",
        DiscMode::Muted => "Muted",
        DiscMode::Ended => "Call ended",
    }
}

fn intensity_of(mode: DiscMode) -> f64 {
    match mode {
        DiscMode::Connecting => 0.0,
        DiscMode::Listening => 0.65,
        DiscMode::Speaking => 1.0,
        DiscMode::Muted => 0.04,
        DiscMode::Ended => 0.0,
    }
}

pub fn disc_mode_of(status: CallStatus, is_muted: bool, speaker: Option<Speaker>) -> DiscMode {
    if status == CallStatus::Ended {
        return DiscMode::Ended;
    }
    if status == CallStatus::Ringing {
        return DiscMode::Connecting;
    }
    if is_muted {
        return DiscMode::Muted;
    }
    if speaker == Some(Speaker::Assistant) {
        return DiscMode::Speaking;
    }
    DiscMode::Listening
}

struct ModeGlyph {
    key: Key,
    mode: DiscMode,
}

component!(ModeGlyph);

impl ModeGlyph {
    #[track_caller]
    pub fn new(mode: DiscMode) -> Self {
        Self {
            key: Key::here(),
            mode,
        }
    }
}

impl RenderOnce for ModeGlyph {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { mode, .. } = self;

        match mode {
            DiscMode::Speaking => AudioLinesIcon::new()
                .look(Look::new().size_7())
                .into_any_element(),
            DiscMode::Muted => MicOffIcon::new()
                .look(Look::new().size_7())
                .into_any_element(),
            DiscMode::Ended => PhoneOffIcon::new()
                .look(Look::new().size_7())
                .into_any_element(),
            DiscMode::Connecting => MicIcon::new().look(Look::new().size_7()).into_any_element(),
            DiscMode::Listening => MicIcon::new().look(Look::new().size_7()).into_any_element(),
        }
    }
}

fn core_tone_of(mode: DiscMode) -> Look {
    let is_ended = mode == DiscMode::Ended;
    let is_muted = mode == DiscMode::Muted;
    let is_quiet = is_ended || is_muted;
    if is_quiet {
        return Look::new().var("gem", theme().muted_foreground);
    }
    Look::new().var("gem", theme().primary)
}

fn transform_of(level: Option<f64>, reach: f64) -> Option<Look> {
    let level = level?;
    let scale = 1.0 + level * reach;
    Some(Look::new().scale(scale as f32))
}

async fn breathe(level: Signal<Option<f64>>, mode: Rc<Cell<DiscMode>>) {
    let mut frames = Frames::start();
    let mut current = 0.0;
    while let Some(elapsed) = frames.next().await {
        let voice = speech_level_at(elapsed, VOICE_SEED);
        let intensity = intensity_of(mode.get());
        let target = voice * intensity;
        let gap = target - current;
        current += gap * LEVEL_EASING;
        level.set(Some(current));
    }
}

struct Halos {
    key: Key,
    level: Signal<Option<f64>>,
}

roots!(Halos);

impl Halos {
    #[track_caller]
    pub fn new(level: Signal<Option<f64>>) -> Self {
        Self {
            key: Key::here(),
            level,
        }
    }
}

impl RenderRoots for Halos {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { level, .. } = self;

        let current = level();
        let outer_style = transform_of(current, OUTER_REACH);
        let halo_style = transform_of(current, HALO_REACH);

        Roots::new()
            .child(
                div()
                    .look(cn([
                        outer_style.unwrap_or_default(),
                        Look::new()
                            .bg(theme().primary.opacity(0.07))
                            .absolute()
                            .inset_4()
                            .rounded_full(),
                    ]))
                    .data("aria-hidden", true),
            )
            .child(
                div()
                    .look(cn([
                        halo_style.unwrap_or_default(),
                        Look::new()
                            .bg(theme().primary.opacity(0.12))
                            .absolute()
                            .inset_7()
                            .rounded_full(),
                    ]))
                    .data("aria-hidden", true),
            )
    }
}

struct VoiceDisc {
    key: Key,
    mode: DiscMode,
    is_active: bool,
}

component!(VoiceDisc);

impl VoiceDisc {
    #[track_caller]
    pub fn new(mode: DiscMode) -> Self {
        Self {
            key: Key::here(),
            mode,
            is_active: false,
        }
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }
}

impl RenderOnce for VoiceDisc {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            mode, is_active, ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let level = use_signal(window, cx, || None::<f64>);
        let latest = use_hook(window, cx, || Rc::new(Cell::new(mode)));
        latest.set(mode);
        let breathing = use_hook(window, cx, || Rc::new(Cell::new(None::<Task>)));
        let should_reduce = should_reduce_motion();
        use_reactive_effect(window, cx, (is_active, should_reduce), {
            let level = level.clone();
            move |(is_active, should_reduce)| {
                if let Some(task) = breathing.take() {
                    task.cancel();
                }
                level.set(None);
                let should_draw = is_active && !should_reduce;
                if !should_draw {
                    return;
                }
                let task = spawn(breathe(level, latest.clone()));
                breathing.set(Some(task));
            }
        });
        let own_core_look = cn([core_look(), core_tone_of(mode)]);
        let mode_key = word_of(mode);

        div()
            .look(
                Look::new()
                    .relative()
                    .flex()
                    .size_32()
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .at_container(px(768.0), |look| look.size_40()),
            )
            .children(Halos::new(level).roots(window, cx))
            .child(
                div().look(own_core_look).child(
                    Swap::new()
                        .swap_key(mode_key)
                        .content(move || ModeGlyph::new(mode)),
                ),
            )
    }
}

fn elapsed_of_call(started_at: Option<f64>, ended_at: Option<f64>, now: f64) -> f64 {
    let Some(started_at) = started_at else {
        return 0.0;
    };
    let end = ended_at.unwrap_or(now);
    let elapsed = end - started_at;
    elapsed.max(0.0)
}

struct CallClock {
    key: Key,
    started_at: Option<f64>,
    ended_at: Option<f64>,
}

component!(CallClock);

impl CallClock {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            started_at: None,
            ended_at: None,
        }
    }

    pub fn started_at(mut self, started_at: Option<f64>) -> Self {
        self.started_at = started_at;
        self
    }

    pub fn ended_at(mut self, ended_at: Option<f64>) -> Self {
        self.ended_at = ended_at;
        self
    }
}

impl RenderOnce for CallClock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            started_at,
            ended_at,
            ..
        } = self;

        let has_started = started_at.is_some();
        let has_ended = ended_at.is_some();
        let is_running = has_started && !has_ended;
        let now = use_live_now(window, cx, 1000, is_running);
        let elapsed = elapsed_of_call(started_at, ended_at, now());
        let shown = format_clock(elapsed);
        let spoken = spoken_clock_of(elapsed);

        div()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .w_10()
                    .text_center()
                    .text_size(px(13.0))
                    .tabular(),
            )
            .child(
                div()
                    .look(Look::new())
                    .data("aria-hidden", true)
                    .child(shown),
            )
            .child(div().look(Look::new().sr_only()).child(spoken))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct ShownLine {
    line: TranscriptLine,
    is_latest: bool,
}

fn speaker_word_of(speaker: Speaker) -> &'static str {
    match speaker {
        Speaker::Person => "You",
        Speaker::Assistant => "Assistant",
    }
}

fn line_tone_of(is_latest: bool) -> Look {
    if is_latest {
        return Look::new().opacity(1.0);
    }
    Look::new().opacity(0.45)
}

fn recent_lines_of(lines: &[TranscriptLine]) -> Vec<ShownLine> {
    let start = lines.len().saturating_sub(RECENT_LINES);
    let recent = &lines[start..];
    let last = recent.len().saturating_sub(1);
    let shown = recent.iter().enumerate().map(|(index, line)| ShownLine {
        line: *line,
        is_latest: index == last,
    });
    shown.collect()
}

fn key_of_line(item: &ShownLine) -> &'static str {
    item.line.id
}

struct TranscriptRow {
    key: Key,
    item: ShownLine,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(TranscriptRow);

impl TranscriptRow {
    #[track_caller]
    pub fn new(item: ShownLine, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            item,
            presence,
            motion,
        }
    }
}

impl RenderOnce for TranscriptRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            item,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let text_look = cn([line_text_look(), line_tone_of(item.is_latest)]);
        let speaker = speaker_word_of(item.line.speaker);
        let text = item.line.text;

        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                div()
                    .look(text_look)
                    .child(
                        div()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .child(speaker),
                    )
                    .child(format!(" {text}")),
            )
            .carried(presence)
    }
}

struct Transcript {
    key: Key,
    lines: &'static [TranscriptLine],
}

component!(Transcript);

impl Transcript {
    #[track_caller]
    pub fn new(lines: &'static [TranscriptLine]) -> Self {
        Self {
            key: Key::here(),
            lines,
        }
    }
}

impl RenderOnce for Transcript {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { lines, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let row_motion = row_presence_of(should_reduce_motion());
        let recent = recent_lines_of(lines);
        let list = use_presence_list(window, cx, &recent, key_of_line, PresenceMode::Sync);
        let rows = list.rows();
        let is_empty = lines.is_empty();

        div()
            .look(
                Look::new()
                    .flex()
                    .h(rems(9.0))
                    .w_full()
                    .flex_col()
                    .justify_end()
                    .overflow_hidden(),
            )
            .when(is_empty, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .m_auto()
                                .text_center()
                                .text_size(px(13.0)),
                        )
                        .child("What is said shows up here"),
                )
            })
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .role(Role::List)
                    .aria_label("Transcript")
                    .children(rows.into_iter().map(|row| {
                        TranscriptRow::new(row.item, row.presence, row_motion).key(row.key)
                    })),
            )
    }
}

fn mute_label_of(is_muted: bool) -> &'static str {
    if is_muted {
        return "Unmute";
    }
    "Mute"
}

fn pressed_destructive_of(is_pressed: bool) -> Look {
    if is_pressed {
        return Look::new()
            .scale(0.94)
            .bg(theme().destructive.opacity(0.85));
    }
    Look::new()
}

pub struct CallPanel {
    key: Key,
    status: CallStatus,
    mode: DiscMode,
    is_muted: bool,
    lines: &'static [TranscriptLine],
    started_at: Option<f64>,
    ended_at: Option<f64>,
    is_active: bool,
    pressed: Option<&'static str>,
    on_toggle_mute: EventHandler<()>,
    on_end: EventHandler<()>,
    footer: AnyElement,
}

component!(CallPanel);

#[allow(dead_code)]
impl CallPanel {
    #[track_caller]
    pub fn new(status: CallStatus, mode: DiscMode, lines: &'static [TranscriptLine]) -> Self {
        Self {
            key: Key::here(),
            status,
            mode,
            is_muted: false,
            lines,
            started_at: None,
            ended_at: None,
            is_active: false,
            pressed: None,
            on_toggle_mute: Callback::new(|_| {}),
            on_end: Callback::new(|_| {}),
            footer: Empty.into_any_element(),
        }
    }

    pub fn is_muted(mut self, is_muted: bool) -> Self {
        self.is_muted = is_muted;
        self
    }

    pub fn started_at(mut self, started_at: Option<f64>) -> Self {
        self.started_at = started_at;
        self
    }

    pub fn ended_at(mut self, ended_at: Option<f64>) -> Self {
        self.ended_at = ended_at;
        self
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_toggle_mute(mut self, on_toggle_mute: impl Fn(()) + 'static) -> Self {
        self.on_toggle_mute = Callback::new(on_toggle_mute);
        self
    }

    pub fn on_end(mut self, on_end: impl Fn(()) + 'static) -> Self {
        self.on_end = Callback::new(on_end);
        self
    }

    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = footer.into_any_element();
        self
    }
}

impl RenderOnce for CallPanel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            status,
            mode,
            is_muted,
            lines,
            started_at,
            ended_at,
            is_active,
            pressed,
            on_toggle_mute,
            on_end,
            footer,
            ..
        } = self;

        let is_live = status == CallStatus::Live;
        let is_ended = status == CallStatus::Ended;
        let is_disc_active = is_active && is_live;
        let mode_word = word_of(mode);
        let mute_label = mute_label_of(is_muted);
        let mute_pressed = is_muted.to_string();
        let is_end_pressed = pressed == Some("end");
        let end_look = pressed_destructive_of(is_end_pressed);

        div()
            .look(panel_look())
            .role(Role::Region)
            .aria_label("Call")
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .w_full()
                            .items_center()
                            .justify_between()
                            .gap_3(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .truncate()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(CALL_TITLE),
                    )
                    .child(CallClock::new().started_at(started_at).ended_at(ended_at)),
            )
            .child(VoiceDisc::new(mode).is_active(is_disc_active))
            .child(
                Swap::new()
                    .look(
                        Look::new()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .swap_key(mode_word)
                    .content(move || mode_word),
            )
            .child(Transcript::new(lines))
            .child(
                div()
                    .look(Look::new().flex().h_9().items_center().gap_2())
                    .when(!is_ended, |parent| {
                        parent
                            .child(
                                Button::new()
                                    .r#type("button")
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::Lg)
                                    .aria_pressed(mute_pressed == "true")
                                    .disabled(!is_live)
                                    .on_click(move |_| on_toggle_mute.call(()))
                                    .child(Swap::new().swap_key(mute_label).content(move || {
                                        Roots::new()
                                            .when(is_muted, |parent| {
                                                parent.child(MicOffIcon::new())
                                            })
                                            .when(!is_muted, |parent| parent.child(MicIcon::new()))
                                    }))
                                    .child(mute_label),
                            )
                            .child(
                                Button::new()
                                    .look(end_look)
                                    .r#type("button")
                                    .variant(ButtonVariant::Destructive)
                                    .size(ButtonSize::Lg)
                                    .disabled(!is_live)
                                    .on_click(move |_| on_end.call(()))
                                    .child(PhoneOffIcon::new())
                                    .child("End call"),
                            )
                    })
                    .when(is_ended, |parent| parent.child(footer)),
            )
    }
}
