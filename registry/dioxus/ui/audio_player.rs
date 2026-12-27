#![allow(dead_code, reason = "a player uses only some of the parts")]

use dioxus::document::{Eval, EvalError};
use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_interval, use_cleanup_effect};
use ndekoui_dioxus::icons::{
    Backward10Icon, CircleAlertIcon, Forward10Icon, LoaderCircleIcon, PauseIcon, PlayIcon,
    RotateCcwIcon, Volume1Icon, Volume2Icon, VolumeXIcon,
};
use ndekoui_dioxus::{cn, use_id};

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

pub const SPEEDS: [f64; 6] = [1.0, 1.25, 1.5, 2.0, 0.5, 0.75];

const FRAME: &str = "focus-visible:ring-ring/25 relative outline-none focus-visible:ring-[3px]";

const PLAY: &str = "rounded-full";

const CLOCK: &str = "text-muted-foreground text-xs whitespace-nowrap tabular-nums";

const SPEED: &str = "min-w-11 rounded-md px-1.5 tabular-nums";

const FAILURE: &str = "bg-destructive/10 text-destructive-ink flex flex-wrap items-center gap-2 rounded-md px-2.5 py-1.5 text-xs transition-opacity duration-200 starting:opacity-0 [&_svg]:size-3.5";

const BRIDGE: &str = r#"
const root = document.querySelector(`[data-ndekoui-media="__MARK__"]`);
if (!root) {
  return;
}
const EVENTS = [
  "loadstart", "loadedmetadata", "durationchange", "progress", "timeupdate", "play", "playing",
  "pause", "waiting", "seeked", "ended", "volumechange", "ratechange", "error",
  "enterpictureinpicture", "leavepictureinpicture", "fullscreenchange",
];
let wantsPlay = false;
let startAt = 0;
const mediaOf = () => root.querySelector("audio, video:not([data-scene])");
const secondsToMs = (seconds) => {
  if (Number.isFinite(seconds)) {
    return seconds * 1000;
  }
  return 0;
};
const positionOf = (media) => {
  if (media.readyState > 0) {
    return secondsToMs(media.currentTime);
  }
  return -1;
};
const bufferedOf = (media) => {
  const count = media.buffered.length;
  if (count === 0) {
    return 0;
  }
  return media.buffered.end(count - 1);
};
const ignore = () => {};
const start = (media) => {
  media?.play().catch(ignore);
};
const PLAYED = "[data-slot=media-frame] audio, [data-slot=media-frame] video:not([data-scene])";
const pauseOthers = (own) => {
  for (const media of document.querySelectorAll(PLAYED)) {
    if (media !== own) {
      media.pause();
    }
  }
};
const report = (event) => {
  const media = mediaOf();
  if (event.type === "loadstart" && wantsPlay) {
    start(media);
  }
  const hasLoaded = media !== null && event.type === "loadedmetadata";
  if (hasLoaded && startAt > 0) {
    media.currentTime = startAt / 1000;
    startAt = 0;
  }
  if (event.type === "play") {
    pauseOthers(media);
  }
  const isFullscreen = document.fullscreenElement === root;
  if (!media) {
    dioxus.send([[0, 0, 0, 0, 0], [false, isFullscreen, false, false, false, false, false, false]]);
    return;
  }
  const isWaiting = !media.paused && media.readyState < 3;
  const hasFailed = media.error !== null;
  const isInPicture = document.pictureInPictureElement === media;
  const isPlaying = !media.paused && !media.ended;
  dioxus.send([
    [
      positionOf(media),
      secondsToMs(media.duration),
      secondsToMs(bufferedOf(media)),
      media.volume * 100,
      media.playbackRate,
    ],
    [true, isFullscreen, isPlaying, media.ended, media.muted, isWaiting, hasFailed, isInPicture],
  ]);
};
const COMMANDS = {
  play: (media) => {
    wantsPlay = true;
    start(media);
  },
  pause: (media) => {
    wantsPlay = false;
    media?.pause();
  },
  start: (_media, value) => {
    startAt = value;
  },
  seek: (media, value) => {
    if (media) {
      media.currentTime = value / 1000;
    }
  },
  volume: (media, value) => {
    if (media) {
      media.volume = value / 100;
    }
  },
  mute: (media, value) => {
    if (media) {
      media.muted = value === 1;
    }
  },
  speed: (media, value) => {
    if (media) {
      media.defaultPlaybackRate = value;
      media.playbackRate = value;
    }
  },
  loop: (media, value) => {
    if (media) {
      media.loop = value === 1;
    }
  },
  reload: (media) => {
    media?.load();
  },
  fullscreen: () => {
    if (document.fullscreenElement === root) {
      document.exitFullscreen().catch(ignore);
      return;
    }
    root.requestFullscreen?.().catch(ignore);
  },
  picture: (media) => {
    if (document.pictureInPictureElement) {
      document.exitPictureInPicture().catch(ignore);
      return;
    }
    media?.requestPictureInPicture?.().catch(ignore);
  },
};
for (const name of EVENTS) {
  root.addEventListener(name, report, true);
}
report({ type: "mount" });
for (;;) {
  const [name, value] = await dioxus.recv();
  if (name === "close") {
    break;
  }
  COMMANDS[name]?.(mediaOf(), value);
}
for (const name of EVENTS) {
  root.removeEventListener(name, report, true);
}
"#;

type Reading = ([f64; 5], [bool; 8]);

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
    bridge: Signal<Option<Eval>>,
    can_be_silent: Signal<bool>,
}

impl MediaPlayer {
    fn new(options: MediaOptions) -> Self {
        let buffered = options.duration * FIRST_BUFFER;
        Self {
            source: Signal::new(options.src),
            position: Signal::new(options.position),
            duration: Signal::new(options.duration),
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
            bridge: Signal::new(None),
            can_be_silent: Signal::new(options.can_be_silent),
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

    fn has_source(self) -> bool {
        self.source.peek().is_some()
    }

    fn tell(self, command: &'static str, value: f64) {
        let bridge = *self.bridge.peek();
        let Some(bridge) = bridge else {
            return;
        };
        let _ = bridge.send((command, value));
    }

    pub fn play(self) {
        let has_ended = *self.has_ended.peek();
        if has_ended {
            self.seek(0.0);
        }
        self.tell("play", 0.0);
        if !self.has_source() {
            let mut is_playing = self.is_playing;
            is_playing.set(true);
        }
    }

    pub fn pause(self) {
        self.tell("pause", 0.0);
        if !self.has_source() {
            let mut is_playing = self.is_playing;
            is_playing.set(false);
        }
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
        let mut position = self.position;
        let mut has_ended = self.has_ended;
        let mut buffered = self.buffered;
        position.set(next);
        has_ended.set(false);
        let loaded = *buffered.peek();
        if !self.has_source() {
            buffered.set(loaded.max(next));
        }
        self.tell("seek", next);
    }

    pub fn skip(self, distance: f64) {
        let position = *self.position.peek();
        self.seek(position + distance);
    }

    pub fn set_volume(self, next: f64) {
        let bounded = next.clamp(0.0, FULL_VOLUME);
        let mut volume = self.volume;
        volume.set(bounded);
        self.tell("volume", bounded);
        self.set_muted(false);
    }

    pub fn set_muted(self, next: bool) {
        let mut is_muted = self.is_muted;
        is_muted.set(next);
        self.tell("mute", f64::from(u8::from(next)));
    }

    pub fn toggle_mute(self) {
        let is_muted = *self.is_muted.peek();
        self.set_muted(!is_muted);
    }

    pub fn set_speed(self, next: f64) {
        let mut speed = self.speed;
        speed.set(next);
        self.tell("speed", next);
    }

    pub fn set_looping(self, next: bool) {
        let mut is_looping = self.is_looping;
        is_looping.set(next);
        self.tell("loop", f64::from(u8::from(next)));
    }

    pub fn toggle_fullscreen(self) {
        self.tell("fullscreen", 0.0);
    }

    pub fn toggle_picture(self) {
        self.tell("picture", 0.0);
    }

    pub fn reload(self) {
        let mut has_failed = self.has_failed;
        has_failed.set(false);
        self.tell("reload", 0.0);
    }

    pub fn load(self, options: MediaOptions) {
        let mut source = self.source;
        let mut position = self.position;
        let mut duration = self.duration;
        let mut buffered = self.buffered;
        let mut has_ended = self.has_ended;
        let mut has_failed = self.has_failed;
        let mut can_be_silent = self.can_be_silent;
        can_be_silent.set(options.can_be_silent);
        self.tell("start", options.position);
        source.set(options.src);
        position.set(options.position);
        duration.set(options.duration);
        buffered.set(options.duration * FIRST_BUFFER);
        has_ended.set(false);
        has_failed.set(false);
    }

    pub fn press_key(self, event: &KeyboardEvent) -> bool {
        if has_command_key(event) {
            return false;
        }
        let key = event.key().to_string();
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
        event.prevent_default();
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
        let mut position = self.position;
        if next < duration {
            position.set(next);
            self.fill_buffer(step, duration);
            return;
        }
        if *self.is_looping.peek() {
            position.set(0.0);
            return;
        }
        let mut is_playing = self.is_playing;
        let mut has_ended = self.has_ended;
        position.set(duration);
        is_playing.set(false);
        has_ended.set(true);
    }

    fn fill_buffer(self, step: f64, duration: f64) {
        let mut buffered = self.buffered;
        let loaded = *buffered.peek();
        if loaded >= duration {
            return;
        }
        let next = loaded + step * BUFFER_PACE;
        buffered.set(next.min(duration));
    }

    fn apply(self, reading: Reading) {
        let ([at, length, loaded, loudness, rate], flags) = reading;
        let [
            has_media,
            fills_screen,
            plays,
            ended,
            muted,
            waits,
            failed,
            floats,
        ] = flags;
        write_if_changed(self.is_fullscreen, fills_screen);
        if !has_media {
            return;
        }
        let goes_silent = failed && *self.can_be_silent.peek();
        if goes_silent {
            let mut source = self.source;
            write_if_changed(self.is_playing, plays);
            write_if_changed(self.is_waiting, false);
            source.set(None);
            return;
        }
        let has_opened = at >= 0.0;
        if has_opened {
            write_if_changed(self.position, at);
        }
        let has_length = length > 0.0;
        if has_length {
            write_if_changed(self.duration, length);
        }
        write_if_changed(self.buffered, loaded);
        write_if_changed(self.volume, loudness);
        write_if_changed(self.speed, rate);
        write_if_changed(self.is_playing, plays);
        write_if_changed(self.has_ended, ended);
        write_if_changed(self.is_muted, muted);
        write_if_changed(self.is_waiting, waits);
        write_if_changed(self.has_failed, failed);
        write_if_changed(self.is_in_picture, floats);
    }
}

fn write_if_changed<T: PartialEq + 'static>(mut signal: Signal<T>, value: T) {
    let is_same = *signal.peek() == value;
    if is_same {
        return;
    }
    signal.set(value);
}

async fn listen(player: MediaPlayer, mut bridge: Eval) {
    loop {
        let received = bridge.recv::<Reading>().await;
        match received {
            Ok(reading) => player.apply(reading),
            Err(EvalError::Finished | EvalError::Unsupported) => return,
            Err(_) => continue,
        }
    }
}

pub fn has_command_key(event: &KeyboardEvent) -> bool {
    let modifiers = event.modifiers();
    let has_control = modifiers.ctrl();
    let has_meta = modifiers.meta();
    let has_alt = modifiers.alt();
    has_control || has_meta || has_alt
}

pub fn use_media_player(options: MediaOptions) -> MediaPlayer {
    let player = use_hook(|| MediaPlayer::new(options));
    use_cleanup_effect(move || {
        let is_playing = player.is_playing();
        let is_simulated = player.source.read().is_none();
        let should_tick = is_playing && is_simulated;
        if !should_tick {
            return;
        }
        let timer = start_interval(move || player.tick(), TICK_MS);
        on_cleanup(move || timer.clear());
    });
    player
}

#[component]
pub fn MediaFrame(
    player: MediaPlayer,
    #[props(into)] label: String,
    #[props(into)] class: Option<String>,
    on_key: Option<Callback<KeyboardEvent>>,
    children: Element,
) -> Element {
    let mark = use_id();
    let mut own_bridge = use_signal(|| None::<Eval>);
    use_drop(move || {
        let opened = *own_bridge.peek();
        if let Some(opened) = opened {
            let _ = opened.send(("close", 0.0));
        }
    });
    let script = BRIDGE.replace("__MARK__", &mark);
    let open_bridge = move |_: MountedEvent| {
        let opened = document::eval(&script);
        let mut bridge = player.bridge;
        bridge.set(Some(opened));
        own_bridge.set(Some(opened));
        player.tell("start", *player.position.peek());
        spawn(listen(player, opened));
    };
    let press_key = move |event: KeyboardEvent| {
        if let Some(on_key) = on_key {
            on_key.call(event);
            return;
        }
        player.press_key(&event);
    };
    let extra = class.unwrap_or_default();
    let classes = cn(&[FRAME, &extra]);
    rsx! {
        div {
            "data-slot": "media-frame",
            "data-ndekoui-media": mark,
            role: "group",
            tabindex: "0",
            "aria-label": label,
            class: classes,
            onmounted: open_bridge,
            onkeydown: press_key,
            {children}
        }
    }
}

#[component]
pub fn AudioPlayer(
    player: MediaPlayer,
    #[props(into)] label: String,
    #[props(into)] class: Option<String>,
    children: Element,
) -> Element {
    let source = player.source.read().clone();
    rsx! {
        MediaFrame { player, label, class,
            if let Some(src) = source {
                audio { src, preload: "metadata", class: "hidden" }
            }
            {children}
        }
    }
}

#[component]
pub fn MediaControls(#[props(into)] class: Option<String>, children: Element) -> Element {
    let keep_space = move |event: KeyboardEvent| {
        let is_space = event.key().to_string() == " ";
        if is_space {
            event.stop_propagation();
        }
    };
    rsx! {
        div { "data-slot": "media-controls", class, onkeydown: keep_space, {children} }
    }
}

fn is_media_key(key: &str) -> bool {
    let is_arrow = key.starts_with("Arrow");
    let is_character = key.chars().count() == 1;
    is_arrow || is_character
}

#[component]
pub fn MediaKeyGuard(#[props(into)] class: Option<String>, children: Element) -> Element {
    let keep_keys = move |event: KeyboardEvent| {
        let key = event.key().to_string();
        if is_media_key(&key) {
            event.stop_propagation();
        }
    };
    rsx! {
        div { class, onkeydown: keep_keys, {children} }
    }
}

pub fn play_glyph_of(state: PlayState) -> Element {
    match state {
        PlayState::Waiting => rsx! {
            LoaderCircleIcon { class: "animate-spin" }
        },
        PlayState::Playing => rsx! {
            PauseIcon {}
        },
        PlayState::Paused => rsx! {
            PlayIcon {}
        },
        PlayState::Ended => rsx! {
            RotateCcwIcon {}
        },
    }
}

#[component]
pub fn PlayButton(
    player: MediaPlayer,
    #[props(default)] variant: ButtonVariant,
    #[props(default = ButtonSize::IconLg)] size: ButtonSize,
    #[props(into)] class: Option<String>,
) -> Element {
    let state = player.play_state();
    let extra = class.unwrap_or_default();
    let classes = cn(&[PLAY, &extra]);
    rsx! {
        Button {
            r#type: "button",
            variant,
            size,
            class: classes,
            "aria-label": state.label(),
            title: state.label(),
            onclick: move |_| player.toggle(),
            Swap { swap_key: state.key(), {play_glyph_of(state)} }
        }
    }
}

fn skip_label_of(seconds: f64) -> String {
    let distance = seconds.abs() / 1000.0;
    if seconds < 0.0 {
        return format!("Back {distance} seconds");
    }
    format!("Forward {distance} seconds")
}

#[component]
pub fn SkipButton(
    player: MediaPlayer,
    #[props(default = SKIP_STEP)] distance: f64,
    #[props(default = ButtonSize::Icon)] size: ButtonSize,
    #[props(into)] class: Option<String>,
) -> Element {
    let label = skip_label_of(distance);
    let is_back = distance < 0.0;
    rsx! {
        Button {
            r#type: "button",
            variant: ButtonVariant::Ghost,
            size,
            class,
            "aria-label": label.clone(),
            title: label,
            onclick: move |_| player.skip(distance),
            if is_back {
                Backward10Icon {}
            } else {
                Forward10Icon {}
            }
        }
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

#[component]
pub fn MediaClock(
    player: MediaPlayer,
    #[props(default)] reading: ClockReading,
    #[props(into)] class: Option<String>,
) -> Element {
    let text = clock_text_of(reading, player.position(), player.duration());
    let extra = class.unwrap_or_default();
    rsx! {
        span { class: cn(&[CLOCK, &extra]), "{text}" }
    }
}

#[component]
pub fn MediaSeekBar(
    player: MediaPlayer,
    #[props(default)] chapters: Vec<Chapter>,
    preview: Option<Callback<f64, Element>>,
    #[props(into, default = "Seek".to_string())] label: String,
    #[props(into)] class: Option<String>,
) -> Element {
    let buffered = *player.buffered.read();
    rsx! {
        MediaScrubber {
            position: player.position(),
            duration: player.duration(),
            buffered,
            chapters,
            preview,
            label,
            class,
            on_seek: move |target| player.seek(target),
        }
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

fn volume_glyph_of(key: &str) -> Element {
    match key {
        "off" => rsx! {
            VolumeXIcon {}
        },
        "low" => rsx! {
            Volume1Icon {}
        },
        _ => rsx! {
            Volume2Icon {}
        },
    }
}

fn mute_label_of(is_muted: bool) -> &'static str {
    if is_muted {
        return "Unmute";
    }
    "Mute"
}

#[component]
pub fn MuteButton(
    player: MediaPlayer,
    #[props(default = ButtonSize::Icon)] size: ButtonSize,
    #[props(into)] class: Option<String>,
) -> Element {
    let key = volume_key_of(player.shown_volume());
    let label = mute_label_of(*player.is_muted.read());
    rsx! {
        Button {
            r#type: "button",
            variant: ButtonVariant::Ghost,
            size,
            class,
            "aria-label": label,
            title: label,
            onclick: move |_| player.toggle_mute(),
            Swap { swap_key: key, {volume_glyph_of(key)} }
        }
    }
}

#[component]
pub fn VolumeControl(player: MediaPlayer, #[props(into)] class: Option<String>) -> Element {
    let extra = class.unwrap_or_default();
    let classes = cn(&["flex items-center gap-1.5", &extra]);
    let change = move |values: Vec<f64>| {
        let next = values.first().copied().unwrap_or_default();
        player.set_volume(next);
    };
    rsx! {
        div { class: classes,
            MuteButton { player }
            MediaKeyGuard { class: "w-20",
                Slider {
                    value: vec![player.shown_volume()],
                    on_value_change: change,
                    thumb_labels: vec!["Volume".to_string()],
                    thumb_class: "size-3",
                }
            }
        }
    }
}

pub fn next_speed_of(speed: f64) -> f64 {
    let index = SPEEDS.iter().position(|candidate| *candidate == speed);
    let following = index.map_or(0, |index| index + 1);
    SPEEDS.get(following).copied().unwrap_or(1.0)
}

#[component]
pub fn SpeedButton(player: MediaPlayer, #[props(into)] class: Option<String>) -> Element {
    let speed = *player.speed.read();
    let extra = class.unwrap_or_default();
    let change = move |_| {
        let current = *player.speed.peek();
        player.set_speed(next_speed_of(current));
    };
    rsx! {
        Button {
            r#type: "button",
            variant: ButtonVariant::Ghost,
            size: ButtonSize::Sm,
            class: cn(&[SPEED, &extra]),
            "aria-label": "Speed {speed}x, change it",
            title: "Speed",
            onclick: change,
            Swap { swap_key: "{speed}", "{speed}x" }
        }
    }
}

#[component]
pub fn MediaFailure(
    player: MediaPlayer,
    #[props(into, default = "This file could not be played".to_string())] message: String,
) -> Element {
    let has_failed = *player.has_failed.read();
    rsx! {
        div { role: "status",
            if has_failed {
                div { class: FAILURE,
                    CircleAlertIcon {}
                    span { class: "flex-1", "{message}" }
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        onclick: move |_| player.reload(),
                        "Try again"
                    }
                }
            }
        }
    }
}
