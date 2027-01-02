#![allow(dead_code, reason = "a player uses only some of the parts")]

use gpui::{BoxShadow, KeyDownEvent, MouseButton, ObjectFit, black, white};
use ndekoui_gpui::component;
use ndekoui_gpui::component::Key;
use ndekoui_gpui::icons::{CaptionsIcon, MaximizeIcon, MinimizeIcon, PictureInPictureIcon};
use ndekoui_gpui::keyboard::web_key;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::theme::{Theme, in_dark};

use crate::components::ui::audio_player::{
    MediaControls, MediaFrame, MediaPlayer, has_command_key, play_glyph_of,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;

const GROUP: &str = "video";

const SHOWN: &str = "shown";

const CONTROLS_SLOT: &str = "slot=video-controls";

const WIDE: f32 = 16.0 / 9.0;

const NEEDS_PLAYER: &str = "give a player to this part with `.player(..)`";

/// A video is always on a dark ground, whatever the theme around it.
fn player_look(is_fullscreen: bool) -> Look {
    let name = theme().name;
    let dark = Theme::preset(name, true);
    let ground = Look::new()
        .group(GROUP)
        .w_full()
        .overflow_hidden()
        .bg(dark.background)
        .text_color(dark.foreground)
        .select_none();
    if is_fullscreen {
        return ground;
    }
    ground.rounded(dark.radius_xl).aspect_ratio(WIDE)
}

fn stage() -> Look {
    Look::new()
        .absolute()
        .inset_0()
        .size_full()
        .cursor_pointer()
}

fn big_play() -> Look {
    Look::new()
        .absolute()
        .inset_0()
        .flex()
        .items_center()
        .justify_center()
        .opacity(0.0)
        .transition(Moves::OPACITY, 200, Curve::Default)
        .max_sm(|look| look.group_data(GROUP, "has-slot=video-controls", |look| look.pb(px(64.0))))
        .when_data(SHOWN, |look| look.opacity(1.0))
}

fn big_play_mark() -> Look {
    let theme = theme();
    let shadow = BoxShadow::new(px(0.0), px(1.0), black().opacity(0.3));
    Look::new()
        .flex()
        .size(px(56.0))
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(theme.primary)
        .text_color(theme.primary_foreground)
        .shadow_css(&[shadow.blur_radius(px(3.0))])
        .max_sm(|look| look.size(px(44.0)))
        .svg_look(|look| look.size(px(24.0)))
}

fn controls() -> Look {
    let shade = black();
    Look::new()
        .container()
        .absolute()
        .left_0()
        .right_0()
        .bottom_0()
        .z(10)
        .gradient(
            0.0,
            &[(shade.opacity(0.75), 0.0), (shade.opacity(0.0), 1.0)],
        )
        .px(px(12.0))
        .pt(px(40.0))
        .pb(px(8.0))
        .opacity(0.0)
        .transition(Moves::OPACITY, 200, Curve::Default)
        .group_hover(GROUP, |look| look.opacity(1.0))
        .group_data(GROUP, "has-focus-visible", |look| look.opacity(1.0))
        .group_focus_visible(GROUP, |look| look.opacity(1.0))
        .when_data(SHOWN, |look| look.opacity(1.0))
}

fn caption_layer() -> Look {
    Look::new()
        .absolute()
        .left(px(16.0))
        .right(px(16.0))
        .bottom(px(80.0))
        .z(10)
        .flex()
        .justify_center()
}

fn caption() -> Look {
    Look::new()
        .max_w(relative(0.9))
        .rounded(theme().radius_md)
        .bg(black().opacity(0.75))
        .px(px(10.0))
        .py(px(4.0))
        .text_center()
        .text_size(px(13.0))
        .balance()
        .text_color(white())
        .transition(Moves::OPACITY, 150, Curve::Default)
        .starting(|look| look.opacity(0.0))
        .sm(|look| look.text_sm())
}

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

fn press_key(player: MediaPlayer, event: &KeyDownEvent) {
    let is_command = has_command_key(event);
    let is_fullscreen = is_fullscreen_key(&web_key(&event.keystroke));
    let should_expand = is_fullscreen && !is_command;
    if should_expand {
        player.toggle_fullscreen();
        return;
    }
    player.press_key(event);
}

pub struct VideoPlayer {
    key: Key,
    player: Option<MediaPlayer>,
    label: SharedString,
    look: Look,
    children: Vec<AnyElement>,
}

component!(VideoPlayer);
ndekoui_gpui::default_new!(VideoPlayer);

impl VideoPlayer {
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

impl ParentElement for VideoPlayer {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for VideoPlayer {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let player = self.player.expect(NEEDS_PLAYER);
        let is_fullscreen = player.is_fullscreen.get();
        let mut look = cn([player_look(is_fullscreen), self.look]);
        if is_fullscreen {
            look = look.rounded_none();
        }
        let frame = MediaFrame::new()
            .player(player)
            .label(self.label)
            .look(look)
            .on_key(move |event| press_key(player, &event))
            .children(self.children);
        in_dark(frame)
    }
}

pub struct VideoStage {
    key: Key,
    player: Option<MediaPlayer>,
    poster: Option<SharedString>,
    shows_play: bool,
    children: Vec<AnyElement>,
}

component!(VideoStage);
ndekoui_gpui::default_new!(VideoStage);

impl VideoStage {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            player: None,
            poster: None,
            shows_play: true,
            children: Vec::new(),
        }
    }

    pub fn player(mut self, player: MediaPlayer) -> Self {
        self.player = Some(player);
        self
    }

    pub fn poster(mut self, poster: impl Into<SharedString>) -> Self {
        self.poster = Some(poster.into());
        self
    }

    pub fn shows_play(mut self, shows_play: bool) -> Self {
        self.shows_play = shows_play;
        self
    }
}

impl ParentElement for VideoStage {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl VideoStage {
    /// The moving picture, else the image that stands for it, else what the caller draws.
    fn picture_view(&mut self, player: MediaPlayer) -> Vec<AnyElement> {
        if let Some(picture) = player.picture() {
            return vec![picture];
        }
        let has_source = player.source.read().is_some();
        let poster = self.poster.take().filter(|_| has_source);
        if let Some(poster) = poster {
            let image = img(poster).size_full().object_fit(ObjectFit::Contain);
            return vec![image.into_any_element()];
        }
        std::mem::take(&mut self.children)
    }
}

impl RenderOnce for VideoStage {
    fn render(mut self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let player = self.player.expect(NEEDS_PLAYER);
        let picture = self.picture_view(player);
        let stage = div()
            .id("stage")
            .on_click(move |_, _, _| player.toggle())
            .look(stage())
            .children(picture);
        if !self.shows_play {
            return stage;
        }
        let is_idle = !player.is_playing();
        let mark = div()
            .look(big_play_mark())
            .child(play_glyph_of(player.play_state()));
        let layer = div().look(big_play()).data(SHOWN, is_idle).child(mark);
        stage.child(layer)
    }
}

pub struct VideoControls {
    key: Key,
    player: Option<MediaPlayer>,
    is_pinned: bool,
    look: Look,
    children: Vec<AnyElement>,
}

component!(VideoControls);
ndekoui_gpui::default_new!(VideoControls);

impl VideoControls {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            player: None,
            is_pinned: false,
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn player(mut self, player: MediaPlayer) -> Self {
        self.player = Some(player);
        self
    }

    pub fn is_pinned(mut self, is_pinned: bool) -> Self {
        self.is_pinned = is_pinned;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for VideoControls {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for VideoControls {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let player = self.player.expect(NEEDS_PLAYER);
        let is_shown = self.is_pinned || !player.is_playing();
        let column = Look::new().flex().flex_col().gap(px(4.0));
        let content = MediaControls::new().look(column).children(self.children);
        div()
            .id("video-controls")
            // A press on the controls must not reach the stage below, which would play or pause.
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .look(cn([controls(), self.look]))
            .data(CONTROLS_SLOT, true)
            .data(SHOWN, is_shown)
            .child(content)
    }
}

pub struct VideoCaptions {
    key: Key,
    player: Option<MediaPlayer>,
    cues: Vec<CaptionCue>,
    is_shown: bool,
    look: Look,
    text_look: Look,
}

component!(VideoCaptions);
ndekoui_gpui::default_new!(VideoCaptions);

impl VideoCaptions {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            player: None,
            cues: Vec::new(),
            is_shown: true,
            look: Look::new(),
            text_look: Look::new(),
        }
    }

    pub fn player(mut self, player: MediaPlayer) -> Self {
        self.player = Some(player);
        self
    }

    pub fn cues(mut self, cues: Vec<CaptionCue>) -> Self {
        self.cues = cues;
        self
    }

    pub fn is_shown(mut self, is_shown: bool) -> Self {
        self.is_shown = is_shown;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn text_look(mut self, text_look: Look) -> Self {
        self.text_look = text_look;
        self
    }
}

impl RenderOnce for VideoCaptions {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let player = self.player.expect(NEEDS_PLAYER);
        let said = cue_text_at(&self.cues, player.position());
        let text = said.filter(|_| self.is_shown);
        let layer = div().look(cn([caption_layer(), self.look]));
        let Some(text) = text else {
            return layer;
        };
        let line = div()
            .id(text.clone())
            .look(cn([caption(), self.text_look]))
            .child(text);
        layer.child(line)
    }
}

pub struct CaptionsButton {
    key: Key,
    is_shown: bool,
    on_shown_change: Option<EventHandler<bool>>,
    look: Look,
}

component!(CaptionsButton);
ndekoui_gpui::default_new!(CaptionsButton);

impl CaptionsButton {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_shown: false,
            on_shown_change: None,
            look: Look::new(),
        }
    }

    pub fn is_shown(mut self, is_shown: bool) -> Self {
        self.is_shown = is_shown;
        self
    }

    pub fn on_shown_change(mut self, on_shown_change: impl Fn(bool) + 'static) -> Self {
        self.on_shown_change = Some(EventHandler::new(on_shown_change));
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for CaptionsButton {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let is_shown = self.is_shown;
        let on_shown_change = self.on_shown_change;
        Button::new()
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Icon)
            .look(self.look)
            .aria_label("Captions")
            .aria_pressed(is_shown)
            .on_click(move |_| {
                if let Some(handler) = &on_shown_change {
                    handler.call(!is_shown);
                }
            })
            .child(CaptionsIcon::new())
    }
}

fn fullscreen_label_of(is_fullscreen: bool) -> &'static str {
    if is_fullscreen {
        return "Exit full screen";
    }
    "Full screen"
}

fn fullscreen_glyph_of(is_fullscreen: bool) -> AnyElement {
    if is_fullscreen {
        return MinimizeIcon::new().into_any_element();
    }
    MaximizeIcon::new().into_any_element()
}

fn picture_label_of(is_in_picture: bool) -> &'static str {
    if is_in_picture {
        return "Leave picture in picture";
    }
    "Picture in picture"
}

pub struct FullscreenButton {
    key: Key,
    player: Option<MediaPlayer>,
    look: Look,
}

component!(FullscreenButton);
ndekoui_gpui::default_new!(FullscreenButton);

impl FullscreenButton {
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

impl RenderOnce for FullscreenButton {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let player = self.player.expect(NEEDS_PLAYER);
        let is_fullscreen = player.is_fullscreen.get();
        let label = fullscreen_label_of(is_fullscreen);
        let glyph = Swap::new()
            .swap_key(label)
            .child(fullscreen_glyph_of(is_fullscreen));
        Button::new()
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Icon)
            .look(self.look)
            .aria_label(label)
            .on_click(move |_| player.toggle_fullscreen())
            .child(glyph)
    }
}

pub struct PictureButton {
    key: Key,
    player: Option<MediaPlayer>,
    look: Look,
}

component!(PictureButton);
ndekoui_gpui::default_new!(PictureButton);

impl PictureButton {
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

impl RenderOnce for PictureButton {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let player = self.player.expect(NEEDS_PLAYER);
        let is_in_picture = player.is_in_picture.get();
        let has_no_picture = !player.is_played_for_real();
        Button::new()
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Icon)
            .look(self.look)
            .disabled(has_no_picture)
            .aria_label(picture_label_of(is_in_picture))
            .aria_pressed(is_in_picture)
            .on_click(move |_| player.toggle_picture())
            .child(PictureInPictureIcon::new())
    }
}
