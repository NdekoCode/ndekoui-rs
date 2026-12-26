#![allow(dead_code, reason = "a player uses only some of the parts")]

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CaptionsIcon, MaximizeIcon, MinimizeIcon, PictureInPictureIcon};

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
    #[prop(into)] label: Signal<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let press_key = move |event: ev::KeyboardEvent| {
        let is_command = has_command_key(&event);
        let is_fullscreen = is_fullscreen_key(&event.key());
        let should_expand = is_fullscreen && !is_command;
        if should_expand {
            event.prevent_default();
            player.toggle_fullscreen();
            return;
        }
        player.press_key(&event);
    };
    let classes = Signal::derive(move || {
        let extra = class.get().unwrap_or_default();
        cn(&[PLAYER, &extra])
    });
    view! {
        <MediaFrame player=player label=label class=classes on_key=press_key>
            {children()}
        </MediaFrame>
    }
}

#[component]
pub fn VideoStage(
    player: MediaPlayer,
    #[prop(into, optional)] poster: MaybeProp<String>,
    #[prop(into, default = true.into())] shows_play: Signal<bool>,
    children: ChildrenFn,
) -> impl IntoView {
    let has_source = move || player.source.with(Option::is_some);
    let is_playing = move || player.is_playing();
    view! {
        <div class=STAGE on:click=move |_| player.toggle()>
            <Show when=has_source fallback=move || children()>
                <video
                    src=move || player.source.get()
                    poster=move || poster.get()
                    playsinline=true
                    preload="metadata"
                    class=VIDEO
                ></video>
            </Show>
        </div>
        <Show when=move || shows_play.get()>
            <div
                data-shown=move || presence_mark_of(!is_playing())
                aria-hidden="true"
                class=BIG_PLAY
            >
                <span class=BIG_PLAY_MARK>{move || play_glyph_of(player.play_state())}</span>
            </div>
        </Show>
    }
}

#[component]
pub fn VideoControls(
    player: MediaPlayer,
    #[prop(into, optional)] is_pinned: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let shown_mark = move || {
        let is_playing = player.is_playing();
        let is_shown = is_pinned.get() || !is_playing;
        presence_mark_of(is_shown)
    };
    let classes = move || {
        let extra = class.get().unwrap_or_default();
        cn(&[CONTROLS, &extra])
    };
    view! {
        <div data-slot="video-controls" data-shown=shown_mark class=classes>
            <MediaControls class="flex flex-col gap-1">{children()}</MediaControls>
        </div>
    }
}

#[component]
pub fn VideoCaptions(
    player: MediaPlayer,
    #[prop(into)] cues: Signal<Vec<CaptionCue>>,
    #[prop(into, default = true.into())] is_shown: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] text_class: MaybeProp<String>,
) -> impl IntoView {
    let text = Memo::new(move |_| {
        let position = player.position();
        let said = cues.with(|cues| cue_text_at(cues, position));
        said.filter(|_| is_shown.get())
    });
    let layer_class = move || {
        let extra = class.get().unwrap_or_default();
        cn(&[CAPTION_LAYER, &extra])
    };
    let caption_class = move || {
        let extra = text_class.get().unwrap_or_default();
        cn(&[CAPTION, &extra])
    };
    let caption = move || {
        let text = text.get();
        text.map(|text| view! { <p class=caption_class>{text}</p> })
    };
    view! { <div class=layer_class>{caption}</div> }
}

fn captions_label_of(is_shown: bool) -> &'static str {
    if is_shown {
        return "Hide captions";
    }
    "Show captions"
}

#[component]
pub fn CaptionsButton(
    #[prop(into)] is_shown: Signal<bool>,
    #[prop(into)] on_shown_change: Callback<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let toggle = move |_: ev::MouseEvent| {
        let is_shown = is_shown.get_untracked();
        on_shown_change.run(!is_shown);
    };
    view! {
        <Button
            r#type="button"
            variant=ButtonVariant::Ghost
            size=ButtonSize::Icon
            class=class
            on_click=toggle
            attr:aria-label="Captions"
            attr:aria-pressed=move || is_shown.get().to_string()
            attr:title=move || captions_label_of(is_shown.get())
        >
            <CaptionsIcon />
        </Button>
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

fn fullscreen_glyph_of(is_fullscreen: bool) -> AnyView {
    if is_fullscreen {
        return view! { <MinimizeIcon /> }.into_any();
    }
    view! { <MaximizeIcon /> }.into_any()
}

#[component]
pub fn FullscreenButton(
    player: MediaPlayer,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let label = move || fullscreen_label_of(player.is_fullscreen.get());
    let swap_key = Signal::derive(move || label().to_string());
    view! {
        <Button
            r#type="button"
            variant=ButtonVariant::Ghost
            size=ButtonSize::Icon
            class=class
            on_click=move |_: ev::MouseEvent| player.toggle_fullscreen()
            attr:aria-label=label
            attr:title=label
        >
            <Swap swap_key=swap_key>
                {move || fullscreen_glyph_of(player.is_fullscreen.get())}
            </Swap>
        </Button>
    }
}

#[component]
pub fn PictureButton(
    player: MediaPlayer,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let has_no_source = Signal::derive(move || player.source.with(Option::is_none));
    let label = move || picture_label_of(player.is_in_picture.get());
    view! {
        <Button
            r#type="button"
            variant=ButtonVariant::Ghost
            size=ButtonSize::Icon
            class=class
            disabled=has_no_source
            on_click=move |_: ev::MouseEvent| player.toggle_picture()
            attr:aria-label=label
            attr:aria-pressed=move || player.is_in_picture.get().to_string()
            attr:title=label
        >
            <PictureInPictureIcon />
        </Button>
    }
}
