#![allow(dead_code, reason = "a player uses only some of the parts")]

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CaptionsIcon, MaximizeIcon, MinimizeIcon, PictureInPictureIcon};

use crate::components::ui::audio_player::{
    MediaControls, MediaFrame, MediaPlayer, has_command_key, play_glyph_of,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::media_scrubber::presence_mark_of;

const PLAYER: &str = "dark group/video bg-background text-foreground isolate aspect-video w-full overflow-hidden rounded-xl select-none [&:fullscreen]:aspect-auto [&:fullscreen]:rounded-none";

const STAGE: &str = "absolute inset-0 size-full cursor-pointer";

const VIDEO: &str = "size-full object-contain";

const BIG_PLAY: &str = "pointer-events-none absolute inset-0 flex items-center justify-center max-sm:group-has-data-[slot=video-controls]/video:pb-16 opacity-0 transition-opacity duration-200 data-shown:opacity-100";

const BIG_PLAY_MARK: &str = "bg-primary text-primary-foreground flex size-14 max-sm:size-11 items-center justify-center rounded-full shadow-[0_1px_3px_rgb(0_0_0/0.3)] [&_svg]:size-6";

const CONTROLS: &str = "@container absolute inset-x-0 bottom-0 z-10 bg-linear-to-t from-black/75 to-transparent px-3 pt-10 pb-2 opacity-0 transition-opacity duration-200 group-hover/video:opacity-100 group-has-focus-visible/video:opacity-100 group-focus-visible/video:opacity-100 data-shown:opacity-100 pointer-coarse:opacity-100";

const CAPTION_LAYER: &str =
    "pointer-events-none absolute inset-x-4 bottom-20 z-10 flex justify-center";

const CAPTION: &str = "max-w-[90%] rounded-md bg-black/75 px-2.5 py-1 text-center text-[13px] text-balance text-white transition-opacity duration-150 starting:opacity-0 sm:text-sm";

#[derive(Clone, Debug, PartialEq)]
pub struct CaptionCue {
    pub start: f64,
    pub end: f64,
    pub text: String,
}

impl CaptionCue {
    pub fn new(start: f64, end: f64, text: impl Into<String>) -> Self {
        Self {
            start,
            end,
            text: text.into(),
        }
    }

    fn is_said_at(&self, position: f64) -> bool {
        let has_started = self.start <= position;
        let has_ended = self.end <= position;
        has_started && !has_ended
    }
}

pub fn cue_text_at(cues: &[CaptionCue], position: f64) -> Option<String> {
    let cue = cues.iter().find(|cue| cue.is_said_at(position))?;
    Some(cue.text.clone())
}

fn is_fullscreen_key(key: &str) -> bool {
    key.eq_ignore_ascii_case("f")
}

#[component]
pub fn VideoPlayer(
    player: MediaPlayer,
    #[props(into)] label: String,
    #[props(into)] class: Option<String>,
    children: Element,
) -> Element {
    let press_key = use_callback(move |event: KeyboardEvent| {
        let is_command = has_command_key(&event);
        let is_fullscreen = is_fullscreen_key(&event.key().to_string());
        let should_expand = is_fullscreen && !is_command;
        if should_expand {
            event.prevent_default();
            player.toggle_fullscreen();
            return;
        }
        player.press_key(&event);
    });
    let extra = class.unwrap_or_default();
    rsx! {
        MediaFrame {
            player,
            label,
            class: cn(&[PLAYER, &extra]),
            on_key: press_key,
            {children}
        }
    }
}

#[component]
pub fn VideoStage(
    player: MediaPlayer,
    #[props(into)] poster: Option<String>,
    #[props(default = true)] shows_play: bool,
    children: Element,
) -> Element {
    let source = player.source.read().clone();
    let is_idle = shows_play && !player.is_playing();
    rsx! {
        div { class: STAGE, onclick: move |_| player.toggle(),
            if let Some(src) = source {
                video {
                    src,
                    poster,
                    playsinline: true,
                    preload: "metadata",
                    class: VIDEO,
                }
            } else {
                {children}
            }
        }
        if shows_play {
            div {
                "data-shown": presence_mark_of(is_idle),
                "aria-hidden": "true",
                class: BIG_PLAY,
                span { class: BIG_PLAY_MARK, {play_glyph_of(player.play_state())} }
            }
        }
    }
}

#[component]
pub fn VideoControls(
    player: MediaPlayer,
    #[props(default)] is_pinned: bool,
    #[props(into)] class: Option<String>,
    children: Element,
) -> Element {
    let is_shown = is_pinned || !player.is_playing();
    let extra = class.unwrap_or_default();
    rsx! {
        div {
            "data-slot": "video-controls",
            "data-shown": presence_mark_of(is_shown),
            class: cn(&[CONTROLS, &extra]),
            MediaControls { class: "flex flex-col gap-1", {children} }
        }
    }
}

#[component]
pub fn VideoCaptions(
    player: MediaPlayer,
    cues: Vec<CaptionCue>,
    #[props(default = true)] is_shown: bool,
    #[props(into)] class: Option<String>,
    #[props(into)] text_class: Option<String>,
) -> Element {
    let said = cue_text_at(&cues, player.position());
    let text = said.filter(|_| is_shown);
    let extra = class.unwrap_or_default();
    let text_extra = text_class.unwrap_or_default();
    rsx! {
        div { class: cn(&[CAPTION_LAYER, &extra]),
            if let Some(text) = text {
                p { key: "{text}", class: cn(&[CAPTION, &text_extra]), "{text}" }
            }
        }
    }
}

fn captions_label_of(is_shown: bool) -> &'static str {
    if is_shown {
        return "Hide captions";
    }
    "Show captions"
}

#[component]
pub fn CaptionsButton(
    is_shown: bool,
    on_shown_change: EventHandler<bool>,
    #[props(into)] class: Option<String>,
) -> Element {
    let label = captions_label_of(is_shown);
    rsx! {
        Button {
            r#type: "button",
            variant: ButtonVariant::Ghost,
            size: ButtonSize::Icon,
            class,
            "aria-label": "Captions",
            "aria-pressed": "{is_shown}",
            title: label,
            onclick: move |_| on_shown_change.call(!is_shown),
            CaptionsIcon {}
        }
    }
}

fn fullscreen_label_of(is_fullscreen: bool) -> &'static str {
    if is_fullscreen {
        return "Exit full screen";
    }
    "Full screen"
}

fn picture_label_of(is_in_picture: bool) -> &'static str {
    if is_in_picture {
        return "Leave picture in picture";
    }
    "Picture in picture"
}

#[component]
pub fn FullscreenButton(player: MediaPlayer, #[props(into)] class: Option<String>) -> Element {
    let is_fullscreen = *player.is_fullscreen.read();
    let label = fullscreen_label_of(is_fullscreen);
    rsx! {
        Button {
            r#type: "button",
            variant: ButtonVariant::Ghost,
            size: ButtonSize::Icon,
            class,
            "aria-label": label,
            title: label,
            onclick: move |_| player.toggle_fullscreen(),
            Swap { swap_key: label,
                if is_fullscreen {
                    MinimizeIcon {}
                } else {
                    MaximizeIcon {}
                }
            }
        }
    }
}

#[component]
pub fn PictureButton(player: MediaPlayer, #[props(into)] class: Option<String>) -> Element {
    let has_source = player.source.read().is_some();
    let is_in_picture = *player.is_in_picture.read();
    let label = picture_label_of(is_in_picture);
    rsx! {
        Button {
            r#type: "button",
            variant: ButtonVariant::Ghost,
            size: ButtonSize::Icon,
            class,
            disabled: !has_source,
            "aria-label": label,
            "aria-pressed": "{is_in_picture}",
            title: label,
            onclick: move |_| player.toggle_picture(),
            PictureInPictureIcon {}
        }
    }
}
