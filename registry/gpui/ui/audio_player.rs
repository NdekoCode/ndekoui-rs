#![allow(dead_code, reason = "a player uses only some of the parts")]

use std::cell::Cell;
use std::rc::Rc;

use gpui::{KeyDownEvent, Role, anchored, black, deferred, point};
use ndekoui_gpui::component;
use ndekoui_gpui::component::Key;
use ndekoui_gpui::effect::{on_cleanup, start_interval, use_cleanup_effect};
use ndekoui_gpui::icons::{
    Backward10Icon, CircleAlertIcon, Forward10Icon, LoaderCircleIcon, PauseIcon, PlayIcon,
    RotateCcwIcon, Volume1Icon, Volume2Icon, VolumeXIcon,
};
use ndekoui_gpui::keyboard::web_key;
use ndekoui_gpui::prelude::*;

use crate::components::lib::media_clock::format_clock;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::media_scrubber::{Chapter, MediaScrubber};
use crate::components::ui::slider::Slider;

pub const TICK_MS: u64 = 100;

const BUFFER_PACE: f64 = 8.0;

const FIRST_BUFFER: f64 = 0.2;

const ARROW_STEP: f64 = 5_000.0;

const SKIP_STEP: f64 = 10_000.0;

const VOLUME_STEP: f64 = 5.0;

const FULL_VOLUME: f64 = 100.0;

const LOW_VOLUME: f64 = 50.0;

/// What a file lasts for the silent clock when nobody said its length.
const SILENT_LENGTH: f64 = 180_000.0;

pub const SPEEDS: [f64; 6] = [1.0, 1.25, 1.5, 2.0, 0.5, 0.75];

const NEEDS_PLAYER: &str = "give a player to this part with `.player(..)`";

fn frame() -> Look {
    Look::new()
        .relative()
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn clock() -> Look {
    Look::new()
        .text_xs()
        .text_color(theme().muted_foreground)
        .whitespace_nowrap()
        .tabular()
}

fn speed_look() -> Look {
    Look::new()
        .min_w(px(44.0))
        .rounded(theme().radius_md)
        .px(px(6.0))
        .tabular()
}

fn failure() -> Look {
    let theme = theme();
    Look::new()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(8.0))
        .rounded(theme.radius_md)
        .bg(theme.destructive.opacity(0.1))
        .px(px(10.0))
        .py(px(6.0))
        .text_xs()
        .text_color(theme.destructive_ink)
        .transition(Moves::OPACITY, 200, Curve::Default)
        .starting(|look| look.opacity(0.0))
        .svg_look(|look| look.size(px(14.0)))
}

/// What makes the sound, or decodes the picture.
///
/// GPUI plays neither sound nor video. By default a player is therefore silent: a clock moves its
/// position, so that every control works and can be shown, but nothing is heard and no picture
/// moves. To hear or see a file, implement this trait over the media library of your app and hand
/// it to [`MediaPlayer::play_with`].
///
/// The controls give orders through `obey`. The implementation answers by writing the signals of
/// the player as the file goes: `position`, `duration`, `buffered`, `is_playing`, `has_ended`,
/// `is_waiting`. It calls [`MediaPlayer::fail`] when the file cannot be played.
pub trait Playback {
    fn obey(&self, player: MediaPlayer, order: MediaOrder);

    /// The picture of a video at this moment, drawn under the controls on each draw.
    fn picture(&self) -> Option<AnyElement> {
        None
    }
}

/// Positions are in milliseconds and the volume goes from 0 to 100.
#[derive(Clone, Debug, PartialEq)]
pub enum MediaOrder {
    Open {
        src: String,
        position: f64,
    },
    Play,
    Pause,
    Seek(f64),
    Volume(f64),
    Mute(bool),
    Speed(f64),
    Loop(bool),
    /// Shows the picture in a small window of its own, or brings it back.
    Picture,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MediaOptions {
    pub src: Option<String>,
    pub duration: f64,
    pub position: f64,
    pub can_be_silent: bool,
}

impl MediaOptions {
    pub fn simulated(duration: f64) -> Self {
        Self {
            duration,
            ..Self::default()
        }
    }

    pub fn source(src: impl Into<String>) -> Self {
        Self {
            src: Some(src.into()),
            ..Self::default()
        }
    }

    pub fn or_silent(self, duration: f64) -> Self {
        Self {
            duration,
            can_be_silent: true,
            ..self
        }
    }

    pub fn starting_at(self, position: f64) -> Self {
        Self { position, ..self }
    }

    fn length(&self) -> f64 {
        let is_unknown = self.src.is_some() && self.duration <= 0.0;
        if is_unknown {
            return SILENT_LENGTH;
        }
        self.duration
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayState {
    Waiting,
    Playing,
    Paused,
    Ended,
}

impl PlayState {
    fn key(self) -> &'static str {
        match self {
            Self::Waiting => "waiting",
            Self::Playing => "playing",
            Self::Paused => "paused",
            Self::Ended => "ended",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Waiting | Self::Playing => "Pause",
            Self::Paused => "Play",
            Self::Ended => "Play again",
        }
    }
}

thread_local! {
    /// The player that is heard: another one that starts takes its place.
    static HEARD: Cell<Option<MediaPlayer>> = const { Cell::new(None) };
}

#[derive(Clone, Copy, PartialEq)]
pub struct MediaPlayer {
    pub source: Signal<Option<String>>,
    pub position: Signal<f64>,
    pub duration: Signal<f64>,
    pub buffered: Signal<f64>,
    pub volume: Signal<f64>,
    pub speed: Signal<f64>,
    pub is_playing: Signal<bool>,
    pub has_ended: Signal<bool>,
    pub is_muted: Signal<bool>,
    pub is_looping: Signal<bool>,
    pub is_waiting: Signal<bool>,
    pub has_failed: Signal<bool>,
    pub is_fullscreen: Signal<bool>,
    pub is_in_picture: Signal<bool>,
    playback: Signal<Option<Rc<dyn Playback>>>,
    can_be_silent: Signal<bool>,
    asks_fullscreen: Signal<bool>,
}

impl MediaPlayer {
    fn new(options: MediaOptions) -> Self {
        let duration = options.length();
        let buffered = duration * FIRST_BUFFER;
        Self {
            source: Signal::new(options.src),
            position: Signal::new(options.position),
            duration: Signal::new(duration),
            buffered: Signal::new(buffered.max(options.position)),
            volume: Signal::new(FULL_VOLUME),
            speed: Signal::new(1.0),
            is_playing: Signal::new(false),
            has_ended: Signal::new(false),
            is_muted: Signal::new(false),
            is_looping: Signal::new(false),
            is_waiting: Signal::new(false),
            has_failed: Signal::new(false),
            is_fullscreen: Signal::new(false),
            is_in_picture: Signal::new(false),
            playback: Signal::new(None),
            can_be_silent: Signal::new(options.can_be_silent),
            asks_fullscreen: Signal::new(false),
        }
    }

    pub fn position(self) -> f64 {
        *self.position.read()
    }

    pub fn duration(self) -> f64 {
        *self.duration.read()
    }

    pub fn is_playing(self) -> bool {
        *self.is_playing.read()
    }

    pub fn has_ended(self) -> bool {
        *self.has_ended.read()
    }

    pub fn shown_volume(self) -> f64 {
        if *self.is_muted.read() {
            return 0.0;
        }
        *self.volume.read()
    }

    pub fn play_state(self) -> PlayState {
        if *self.is_waiting.read() {
            return PlayState::Waiting;
        }
        if self.is_playing() {
            return PlayState::Playing;
        }
        if self.has_ended() {
            return PlayState::Ended;
        }
        PlayState::Paused
    }

    /// Plays the file for real from now on. Call it once, in a `use_hook` for instance.
    pub fn play_with(self, playback: impl Playback + 'static) {
        let playback: Rc<dyn Playback> = Rc::new(playback);
        self.playback.set(Some(playback));
        self.open();
    }

    /// The picture of the video, when the app plays one.
    pub fn picture(self) -> Option<AnyElement> {
        if self.is_silent() {
            return None;
        }
        let playback = self.playback.read();
        playback.as_ref()?.picture()
    }

    /// The file cannot be played: the clock takes over when the options allow it.
    pub fn fail(self) {
        self.is_waiting.set(false);
        let goes_silent = *self.can_be_silent.peek();
        if goes_silent {
            self.source.set(None);
            return;
        }
        self.is_playing.set(false);
        self.has_failed.set(true);
    }

    /// Whether the app plays a file. Without one, a clock moves the position.
    pub fn is_played_for_real(self) -> bool {
        let has_source = self.source.read().is_some();
        let has_playback = self.playback.read().is_some();
        has_source && has_playback
    }

    fn is_silent(self) -> bool {
        !self.is_played_for_real()
    }

    fn tell(self, order: MediaOrder) {
        let playback = self.playback.try_peek().ok();
        let playback = playback.and_then(|playback| playback.clone());
        let Some(playback) = playback else {
            return;
        };
        playback.obey(self, order);
    }

    fn open(self) {
        let src = self.source.peek().clone();
        let Some(src) = src else {
            return;
        };
        let position = *self.position.peek();
        self.tell(MediaOrder::Open { src, position });
    }

    pub fn play(self) {
        let has_ended = *self.has_ended.peek();
        if has_ended {
            self.seek(0.0);
        }
        if self.is_silent() {
            self.is_playing.set(true);
            return;
        }
        self.silence_the_other();
        self.tell(MediaOrder::Play);
    }

    fn silence_the_other(self) {
        let heard = HEARD.replace(Some(self));
        let Some(heard) = heard else {
            return;
        };
        let is_same = heard == self;
        let is_gone = heard.is_playing.try_peek().is_err();
        if is_same || is_gone {
            return;
        }
        heard.pause();
    }

    pub fn pause(self) {
        if self.is_silent() {
            self.is_playing.set(false);
            return;
        }
        self.tell(MediaOrder::Pause);
    }

    pub fn toggle(self) {
        let is_playing = *self.is_playing.peek();
        if is_playing {
            self.pause();
            return;
        }
        self.play();
    }

    pub fn seek(self, target: f64) {
        let duration = *self.duration.peek();
        let next = target.min(duration).max(0.0);
        self.position.set(next);
        self.has_ended.set(false);
        if self.is_silent() {
            let loaded = *self.buffered.peek();
            self.buffered.set(loaded.max(next));
        }
        self.tell(MediaOrder::Seek(next));
    }

    pub fn skip(self, distance: f64) {
        let position = *self.position.peek();
        self.seek(position + distance);
    }

    pub fn set_volume(self, next: f64) {
        let bounded = next.clamp(0.0, FULL_VOLUME);
        self.volume.set(bounded);
        self.tell(MediaOrder::Volume(bounded));
        self.set_muted(false);
    }

    pub fn set_muted(self, next: bool) {
        self.is_muted.set(next);
        self.tell(MediaOrder::Mute(next));
    }

    pub fn toggle_mute(self) {
        let is_muted = *self.is_muted.peek();
        self.set_muted(!is_muted);
    }

    pub fn set_speed(self, next: f64) {
        self.speed.set(next);
        self.tell(MediaOrder::Speed(next));
    }

    pub fn set_looping(self, next: bool) {
        self.is_looping.set(next);
        self.tell(MediaOrder::Loop(next));
    }

    /// The frame of the player covers the window, and the window covers the screen.
    pub fn toggle_fullscreen(self) {
        self.asks_fullscreen.set(true);
    }

    pub fn toggle_picture(self) {
        self.tell(MediaOrder::Picture);
    }

    pub fn reload(self) {
        self.has_failed.set(false);
        self.open();
    }

    pub fn load(self, options: MediaOptions) {
        let duration = options.length();
        self.can_be_silent.set(options.can_be_silent);
        self.source.set(options.src);
        self.position.set(options.position);
        self.duration.set(duration);
        self.buffered.set(duration * FIRST_BUFFER);
        self.has_ended.set(false);
        self.has_failed.set(false);
        let keeps_playing = *self.is_playing.peek();
        self.open();
        if keeps_playing {
            self.play();
        }
    }

    /// Whether the key was one of the player's.
    pub fn press_key(self, event: &KeyDownEvent) -> bool {
        if has_command_key(event) {
            return false;
        }
        let key = web_key(&event.keystroke);
        match key.as_str() {
            " " | "k" | "K" => self.toggle(),
            "j" | "J" => self.skip(-SKIP_STEP),
            "l" | "L" => self.skip(SKIP_STEP),
            "ArrowLeft" => self.skip(-ARROW_STEP),
            "ArrowRight" => self.skip(ARROW_STEP),
            "ArrowUp" => self.change_volume(VOLUME_STEP),
            "ArrowDown" => self.change_volume(-VOLUME_STEP),
            "m" | "M" => self.toggle_mute(),
            _ => return false,
        }
        true
    }

    fn change_volume(self, step: f64) {
        let volume = *self.volume.peek();
        self.set_volume(volume + step);
    }

    fn tick(self) {
        let speed = *self.speed.peek();
        let duration = *self.duration.peek();
        let current = *self.position.peek();
        let step = TICK_MS as f64 * speed;
        let next = current + step;
        if next < duration {
            self.position.set(next);
            self.fill_buffer(step, duration);
            return;
        }
        if *self.is_looping.peek() {
            self.position.set(0.0);
            return;
        }
        self.position.set(duration);
        self.is_playing.set(false);
        self.has_ended.set(true);
    }

    fn fill_buffer(self, step: f64, duration: f64) {
        let loaded = *self.buffered.peek();
        if loaded >= duration {
            return;
        }
        let next = loaded + step * BUFFER_PACE;
        self.buffered.set(next.min(duration));
    }

    /// Hands to the window what the fullscreen button asked, and notices when the person leaves
    /// fullscreen by the window itself.
    fn follow_screen(self, was_full: CopyValue<bool>, window: &mut Window, cx: &mut App) {
        let is_full = window.is_fullscreen();
        let has_left = was_full.get() && !is_full;
        was_full.set(is_full);
        if has_left {
            self.is_fullscreen.set(false);
        }
        if !self.asks_fullscreen.get() {
            return;
        }
        self.asks_fullscreen.set(false);
        let fills = !*self.is_fullscreen.peek();
        self.is_fullscreen.set(fills);
        let is_already_there = fills == is_full;
        if !is_already_there {
            window.defer(cx, |window, _| window.toggle_fullscreen());
        }
    }
}

pub fn has_command_key(event: &KeyDownEvent) -> bool {
    let modifiers = event.keystroke.modifiers;
    let has_control = modifiers.control;
    let has_meta = modifiers.platform;
    let has_alt = modifiers.alt;
    has_control || has_meta || has_alt
}

#[track_caller]
pub fn use_media_player(window: &mut Window, cx: &mut App, options: MediaOptions) -> MediaPlayer {
    let player = use_hook(window, cx, || MediaPlayer::new(options));
    use_cleanup_effect(window, cx, move || {
        let is_playing = player.is_playing();
        let should_tick = is_playing && player.is_silent();
        if !should_tick {
            return;
        }
        let timer = start_interval(move || player.tick(), TICK_MS);
        on_cleanup(move || timer.clear());
    });
    player
}

pub struct MediaFrame {
    key: Key,
    player: Option<MediaPlayer>,
    label: SharedString,
    look: Look,
    on_key: Option<EventHandler<KeyDownEvent>>,
    children: Vec<AnyElement>,
}

component!(MediaFrame);
ndekoui_gpui::default_new!(MediaFrame);

impl MediaFrame {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            player: None,
            label: SharedString::default(),
            look: Look::new(),
            on_key: None,
            children: Vec::new(),
        }
    }

    pub fn player(mut self, player: MediaPlayer) -> Self {
        self.player = Some(player);
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn on_key(mut self, on_key: impl Fn(KeyDownEvent) + 'static) -> Self {
        self.on_key = Some(EventHandler::new(on_key));
        self
    }
}

impl ParentElement for MediaFrame {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for MediaFrame {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let player = self.player.expect(NEEDS_PLAYER);
        let was_full = use_hook(window, cx, || CopyValue::new(false));
        player.follow_screen(was_full, window, cx);
        use_drop(window, cx, move || player.tell(MediaOrder::Pause));
        let is_fullscreen = player.is_fullscreen.get();
        let on_key = self.on_key;
        let press_key = move |event: &KeyDownEvent, _: &mut Window, _: &mut App| {
            if let Some(on_key) = &on_key {
                on_key.call(event.clone());
                return;
            }
            player.press_key(event);
        };
        let mut look = cn([frame(), self.look]);
        if is_fullscreen {
            look = look.size_full();
        }
        let content = div()
            .id("media-frame")
            .role(Role::Group)
            .aria_label(self.label)
            .focusable()
            .tab_index(0)
            .on_key_down(press_key)
            .look(look)
            .data("fullscreen", is_fullscreen)
            .children(self.children);
        if is_fullscreen {
            return over_the_window(content, window);
        }
        content.into_any_element()
    }
}

fn over_the_window(content: impl IntoElement, window: &Window) -> AnyElement {
    let room = window.viewport_size();
    let cover = div()
        .w(room.width)
        .h(room.height)
        .occlude()
        .bg(black())
        .child(content);
    let corner = point(px(0.0), px(0.0));
    let placed = anchored().position(corner).child(cover);
    deferred(placed).into_any_element()
}

pub struct AudioPlayer {
    key: Key,
    player: Option<MediaPlayer>,
    label: SharedString,
    look: Look,
    children: Vec<AnyElement>,
}

component!(AudioPlayer);
ndekoui_gpui::default_new!(AudioPlayer);

impl AudioPlayer {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            player: None,
            label: SharedString::default(),
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn player(mut self, player: MediaPlayer) -> Self {
        self.player = Some(player);
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for AudioPlayer {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for AudioPlayer {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let player = self.player.expect(NEEDS_PLAYER);
        MediaFrame::new()
            .player(player)
            .label(self.label)
            .look(self.look)
            .children(self.children)
    }
}

pub struct MediaControls {
    key: Key,
    look: Look,
    children: Vec<AnyElement>,
}

component!(MediaControls);
ndekoui_gpui::default_new!(MediaControls);

impl MediaControls {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for MediaControls {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for MediaControls {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .id("media-controls")
            .on_key_down(|event: &KeyDownEvent, _, cx| {
                let is_space = web_key(&event.keystroke) == " ";
                if is_space {
                    cx.stop_propagation();
                }
            })
            .look(self.look)
            .children(self.children)
    }
}

fn is_media_key(key: &str) -> bool {
    let is_arrow = key.starts_with("Arrow");
    let is_character = key.chars().count() == 1;
    is_arrow || is_character
}

pub struct MediaKeyGuard {
    key: Key,
    look: Look,
    children: Vec<AnyElement>,
}

component!(MediaKeyGuard);
ndekoui_gpui::default_new!(MediaKeyGuard);

impl MediaKeyGuard {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for MediaKeyGuard {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for MediaKeyGuard {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .id("media-key-guard")
            .on_key_down(|event: &KeyDownEvent, _, cx| {
                let key = web_key(&event.keystroke);
                if is_media_key(&key) {
                    cx.stop_propagation();
                }
            })
            .look(self.look)
            .children(self.children)
    }
}

pub fn play_glyph_of(state: PlayState) -> AnyElement {
    match state {
        PlayState::Waiting => {
            let turning = Look::new().animate(Animation::Spin);
            LoaderCircleIcon::new().look(turning).into_any_element()
        }
        PlayState::Playing => PauseIcon::new().into_any_element(),
        PlayState::Paused => PlayIcon::new().into_any_element(),
        PlayState::Ended => RotateCcwIcon::new().into_any_element(),
    }
}

pub struct PlayButton {
    key: Key,
    player: Option<MediaPlayer>,
    variant: ButtonVariant,
    size: ButtonSize,
    look: Look,
}

component!(PlayButton);
ndekoui_gpui::default_new!(PlayButton);

impl PlayButton {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            player: None,
            variant: ButtonVariant::default(),
            size: ButtonSize::IconLg,
            look: Look::new(),
        }
    }

    pub fn player(mut self, player: MediaPlayer) -> Self {
        self.player = Some(player);
        self
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for PlayButton {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let player = self.player.expect(NEEDS_PLAYER);
        let state = player.play_state();
        let round = Look::new().rounded_full();
        let glyph = Swap::new()
            .swap_key(state.key())
            .child(play_glyph_of(state));
        Button::new()
            .variant(self.variant)
            .size(self.size)
            .look(cn([round, self.look]))
            .aria_label(state.label())
            .on_click(move |_| player.toggle())
            .child(glyph)
    }
}

fn skip_label_of(seconds: f64) -> String {
    let distance = seconds.abs() / 1000.0;
    if seconds < 0.0 {
        return format!("Back {distance} seconds");
    }
    format!("Forward {distance} seconds")
}

fn skip_glyph_of(distance: f64) -> AnyElement {
    let is_back = distance < 0.0;
    if is_back {
        return Backward10Icon::new().into_any_element();
    }
    Forward10Icon::new().into_any_element()
}

pub struct SkipButton {
    key: Key,
    player: Option<MediaPlayer>,
    distance: f64,
    size: ButtonSize,
    look: Look,
}

component!(SkipButton);
ndekoui_gpui::default_new!(SkipButton);

impl SkipButton {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            player: None,
            distance: SKIP_STEP,
            size: ButtonSize::Icon,
            look: Look::new(),
        }
    }

    pub fn player(mut self, player: MediaPlayer) -> Self {
        self.player = Some(player);
        self
    }

    pub fn distance(mut self, distance: f64) -> Self {
        self.distance = distance;
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for SkipButton {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let player = self.player.expect(NEEDS_PLAYER);
        let distance = self.distance;
        Button::new()
            .variant(ButtonVariant::Ghost)
            .size(self.size)
            .look(self.look)
            .aria_label(skip_label_of(distance))
            .on_click(move |_| player.skip(distance))
            .child(skip_glyph_of(distance))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ClockReading {
    #[default]
    Both,
    Elapsed,
    Remaining,
    Duration,
}

fn clock_text_of(reading: ClockReading, position: f64, duration: f64) -> String {
    let elapsed = format_clock(position);
    let total = format_clock(duration);
    match reading {
        ClockReading::Both => format!("{elapsed} / {total}"),
        ClockReading::Elapsed => elapsed,
        ClockReading::Duration => total,
        ClockReading::Remaining => {
            let left = format_clock(duration - position);
            format!("-{left}")
        }
    }
}

pub struct MediaClock {
    key: Key,
    player: Option<MediaPlayer>,
    reading: ClockReading,
    look: Look,
}

component!(MediaClock);
ndekoui_gpui::default_new!(MediaClock);

impl MediaClock {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            player: None,
            reading: ClockReading::default(),
            look: Look::new(),
        }
    }

    pub fn player(mut self, player: MediaPlayer) -> Self {
        self.player = Some(player);
        self
    }

    pub fn reading(mut self, reading: ClockReading) -> Self {
        self.reading = reading;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for MediaClock {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let player = self.player.expect(NEEDS_PLAYER);
        let text = clock_text_of(self.reading, player.position(), player.duration());
        div().look(cn([clock(), self.look])).child(text)
    }
}

pub struct MediaSeekBar {
    key: Key,
    player: Option<MediaPlayer>,
    chapters: Vec<Chapter>,
    preview: Option<Callback<f64, AnyElement>>,
    label: SharedString,
    look: Look,
}

component!(MediaSeekBar);
ndekoui_gpui::default_new!(MediaSeekBar);

impl MediaSeekBar {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            player: None,
            chapters: Vec::new(),
            preview: None,
            label: SharedString::new_static("Seek"),
            look: Look::new(),
        }
    }

    pub fn player(mut self, player: MediaPlayer) -> Self {
        self.player = Some(player);
        self
    }

    pub fn chapters(mut self, chapters: Vec<Chapter>) -> Self {
        self.chapters = chapters;
        self
    }

    pub fn preview(mut self, preview: impl Fn(f64) -> AnyElement + 'static) -> Self {
        self.preview = Some(Callback::new(preview));
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for MediaSeekBar {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let player = self.player.expect(NEEDS_PLAYER);
        let bar = MediaScrubber::new()
            .position(player.position())
            .duration(player.duration())
            .buffered(player.buffered.get())
            .chapters(self.chapters)
            .label(self.label)
            .look(self.look)
            .on_seek(move |target| player.seek(target));
        let Some(preview) = self.preview else {
            return bar;
        };
        bar.preview(move |position| preview.call(position))
    }
}

fn volume_key_of(volume: f64) -> &'static str {
    if volume <= 0.0 {
        return "off";
    }
    if volume < LOW_VOLUME {
        return "low";
    }
    "high"
}

fn volume_glyph_of(key: &str) -> AnyElement {
    match key {
        "off" => VolumeXIcon::new().into_any_element(),
        "low" => Volume1Icon::new().into_any_element(),
        _ => Volume2Icon::new().into_any_element(),
    }
}

fn mute_label_of(is_muted: bool) -> &'static str {
    if is_muted {
        return "Unmute";
    }
    "Mute"
}

pub struct MuteButton {
    key: Key,
    player: Option<MediaPlayer>,
    size: ButtonSize,
    look: Look,
}

component!(MuteButton);
ndekoui_gpui::default_new!(MuteButton);

impl MuteButton {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            player: None,
            size: ButtonSize::Icon,
            look: Look::new(),
        }
    }

    pub fn player(mut self, player: MediaPlayer) -> Self {
        self.player = Some(player);
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for MuteButton {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let player = self.player.expect(NEEDS_PLAYER);
        let key = volume_key_of(player.shown_volume());
        let label = mute_label_of(player.is_muted.get());
        let glyph = Swap::new().swap_key(key).child(volume_glyph_of(key));
        Button::new()
            .variant(ButtonVariant::Ghost)
            .size(self.size)
            .look(self.look)
            .aria_label(label)
            .on_click(move |_| player.toggle_mute())
            .child(glyph)
    }
}

pub struct VolumeControl {
    key: Key,
    player: Option<MediaPlayer>,
    look: Look,
    slider_look: Look,
}

component!(VolumeControl);
ndekoui_gpui::default_new!(VolumeControl);

impl VolumeControl {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            player: None,
            look: Look::new(),
            slider_look: Look::new(),
        }
    }

    pub fn player(mut self, player: MediaPlayer) -> Self {
        self.player = Some(player);
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    #[allow(dead_code)]
    pub fn slider_look(mut self, look: Look) -> Self {
        self.slider_look = look;
        self
    }
}

impl RenderOnce for VolumeControl {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let player = self.player.expect(NEEDS_PLAYER);
        let row = Look::new().flex().items_center().gap(px(6.0));
        let slider = Slider::new()
            .value(vec![player.shown_volume()])
            .thumb_labels(vec!["Volume".to_string()])
            .thumb_look(Look::new().size(px(12.0)))
            .on_value_change(move |values: Vec<f64>| {
                let next = values.first().copied().unwrap_or_default();
                player.set_volume(next);
            });
        let guarded = MediaKeyGuard::new()
            .look(cn([Look::new().w(px(80.0)), self.slider_look]))
            .child(slider);
        div()
            .look(cn([row, self.look]))
            .child(MuteButton::new().player(player))
            .child(guarded)
    }
}

pub fn next_speed_of(speed: f64) -> f64 {
    let index = SPEEDS.iter().position(|candidate| *candidate == speed);
    let following = index.map_or(0, |index| index + 1);
    SPEEDS.get(following).copied().unwrap_or(1.0)
}

pub struct SpeedButton {
    key: Key,
    player: Option<MediaPlayer>,
    look: Look,
}

component!(SpeedButton);
ndekoui_gpui::default_new!(SpeedButton);

impl SpeedButton {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            player: None,
            look: Look::new(),
        }
    }

    pub fn player(mut self, player: MediaPlayer) -> Self {
        self.player = Some(player);
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for SpeedButton {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let player = self.player.expect(NEEDS_PLAYER);
        let speed = player.speed.get();
        let text = format!("{speed}x");
        let shown = Swap::new().swap_key(speed.to_string()).child(text);
        Button::new()
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Sm)
            .look(cn([speed_look(), self.look]))
            .aria_label(format!("Speed {speed}x, change it"))
            .on_click(move |_| {
                let current = *player.speed.peek();
                player.set_speed(next_speed_of(current));
            })
            .child(shown)
    }
}

pub struct MediaFailure {
    key: Key,
    player: Option<MediaPlayer>,
    message: SharedString,
}

component!(MediaFailure);
ndekoui_gpui::default_new!(MediaFailure);

impl MediaFailure {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            player: None,
            message: SharedString::new_static("This file could not be played"),
        }
    }

    pub fn player(mut self, player: MediaPlayer) -> Self {
        self.player = Some(player);
        self
    }

    pub fn message(mut self, message: impl Into<SharedString>) -> Self {
        self.message = message.into();
        self
    }
}

impl RenderOnce for MediaFailure {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let player = self.player.expect(NEEDS_PLAYER);
        let status = div().id("media-failure").role(Role::Status);
        let has_failed = player.has_failed.get();
        if !has_failed {
            return status;
        }
        let retry = Button::new()
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Sm)
            .on_click(move |_| player.reload())
            .child("Try again");
        let notice = div()
            .look(failure())
            .child(CircleAlertIcon::new())
            .child(div().flex_1().child(self.message.clone()))
            .child(retry);
        status.aria_label(self.message).child(notice)
    }
}
