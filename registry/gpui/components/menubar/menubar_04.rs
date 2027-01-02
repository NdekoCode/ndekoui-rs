use gpui::Role;
use ndekoui_gpui::effect::{on_cleanup, start_interval, use_cleanup_effect};
use ndekoui_gpui::icons::{PauseIcon, PlayIcon, SkipBackIcon, SkipForwardIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::menubar::{
    Menubar, MenubarCheckboxItem, MenubarItem, MenubarMenu, MenubarRadioGroup, MenubarRadioItem,
    MenubarSeparator, MenubarSub, MenubarSubContent, MenubarSubTrigger,
};
use crate::components::ui::mesh_tile::MeshTile;

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .min_w_0()
        .max_w_96()
        .flex_col()
        .gap_4()
        .rounded(theme().radius_xl)
        .p_2()
        .pb_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn fill_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .block()
        .h_full()
        .w_full()
        .origin(0.0, 0.5)
        .rounded_full()
        .transition(Moves::MOVE, 200, Curve::Linear)
        .motion_reduce(|look| look.no_transition())
}

const TICK_MS: u64 = 1000;

const SPEEDS: [(&str, &str); 4] = [
    ("0.75", "Slower, 0.75x"),
    ("1", "Normal"),
    ("1.25", "Faster, 1.25x"),
    ("1.5", "Fastest, 1.5x"),
];

#[derive(Clone, Copy, Debug, PartialEq)]
struct Track {
    title: &'static str,
    artist: &'static str,
    seconds: f64,
}

const TRACKS: [Track; 4] = [
    Track {
        title: "Harbour at Low Tide",
        artist: "Quiet Ferries",
        seconds: 214.0,
    },
    Track {
        title: "Paper Lanterns",
        artist: "Ode Marrow",
        seconds: 187.0,
    },
    Track {
        title: "Second Window",
        artist: "The Slow Lifts",
        seconds: 242.0,
    },
    Track {
        title: "Cobalt Morning",
        artist: "Ode Marrow",
        seconds: 168.0,
    },
];

fn clock_of(seconds: f64) -> String {
    let whole = seconds as u32;
    let minutes = whole / 60;
    let rest = whole % 60;
    format!("{minutes}:{rest:02}")
}

fn fill_style_of(elapsed: f64, seconds: f64) -> Look {
    let share = (elapsed / seconds).clamp(0.0, 1.0);
    Look::new().scale_x(share as f32)
}

fn after(index: usize) -> usize {
    (index + 1) % TRACKS.len()
}

fn before(index: usize) -> usize {
    (index + TRACKS.len() - 1) % TRACKS.len()
}

fn play_label_of(is_playing: bool) -> &'static str {
    if is_playing {
        return "Pause";
    }
    "Play"
}

fn speed_of(speed: &str) -> f64 {
    speed.parse().unwrap_or(1.0)
}

pub struct Menubar04 {
    key: Key,
}

component!(Menubar04);
ndekoui_gpui::default_new!(Menubar04);

#[allow(dead_code)]
impl Menubar04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Menubar04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let index = use_signal(window, cx, || 0_usize);
        let elapsed = use_signal(window, cx, || 48.0_f64);
        let is_playing = use_signal(window, cx, || false);
        let speed = use_signal(window, cx, || "1".to_string());
        let repeats = use_signal(window, cx, || false);
        let go_to = {
            let elapsed = elapsed.clone();
            let index = index.clone();
            move |next: usize| {
                index.set(next);
                elapsed.set(0.0);
            }
        };
        use_cleanup_effect(window, cx, {
            let elapsed = elapsed.clone();
            let go_to = go_to.clone();
            let index = index.clone();
            let is_playing = is_playing.clone();
            let repeats = repeats.clone();
            let speed = speed.clone();
            move || {
                if !is_playing() {
                    return;
                }
                let pace = speed_of(&speed.read());
                let timer = start_interval(
                    {
                        let elapsed = elapsed.clone();
                        let go_to = go_to.clone();
                        let index = index.clone();
                        let repeats = repeats.clone();
                        move || {
                            let current = *index.peek();
                            let next = *elapsed.peek() + pace;
                            if next < TRACKS[current].seconds {
                                elapsed.set(next);
                                return;
                            }
                            if *repeats.peek() {
                                go_to(current);
                                return;
                            }
                            go_to(after(current));
                        }
                    },
                    TICK_MS,
                );
                on_cleanup(move || timer.clear());
            }
        });
        let track = TRACKS[index()];
        let play_label = play_label_of(is_playing());
        div()
            .look(card_look())
            .role(Role::Region)
            .aria_label("Music player")
            .child(
                Menubar::new()
                    .look(
                        Look::new()
                            .bg(transparent_black())
                            .shadow_none()
                            .ring_width(px(0.0)),
                    )
                    .label("Player")
                    .child(
                        MenubarMenu::new()
                            .value("playback")
                            .label("Playback")
                            .child(
                                MenubarItem::new()
                                    .on_click({
                                        let is_playing = is_playing.clone();
                                        move |_| is_playing.toggle()
                                    })
                                    .child(play_label),
                            )
                            .child(
                                MenubarItem::new()
                                    .on_click({
                                        let go_to = go_to.clone();
                                        let index = index.clone();
                                        move |_| go_to(after(index()))
                                    })
                                    .child("Next track"),
                            )
                            .child(
                                MenubarItem::new()
                                    .on_click({
                                        let go_to = go_to.clone();
                                        let index = index.clone();
                                        move |_| go_to(before(index()))
                                    })
                                    .child("Previous track"),
                            )
                            .child(MenubarSeparator::new())
                            .child(
                                MenubarSub::new()
                                    .child(MenubarSubTrigger::new().child("Speed"))
                                    .child(
                                        MenubarSubContent::new().child(
                                            MenubarRadioGroup::new()
                                                .value(speed())
                                                .on_value_change({
                                                    let speed = speed.clone();
                                                    move |next: String| speed.set(next)
                                                })
                                                .children(SPEEDS.into_iter().map(
                                                    |(value, label)| {
                                                        MenubarRadioItem::new()
                                                            .key(value)
                                                            .value(value)
                                                            .child(label)
                                                    },
                                                )),
                                        ),
                                    ),
                            )
                            .child(
                                MenubarCheckboxItem::new()
                                    .checked(repeats())
                                    .on_checked_change(move |next: bool| repeats.set(next))
                                    .child("Repeat this track"),
                            ),
                    )
                    .child(MenubarMenu::new().value("queue").label("Queue").children(
                        TRACKS.into_iter().enumerate().map(|(place, listed)| {
                            MenubarItem::new()
                                .key(listed.title)
                                .disabled(place == index())
                                .on_click({
                                    let go_to = go_to.clone();
                                    move |_| go_to(place)
                                })
                                .child(
                                    div()
                                        .look(Look::new().min_w_0().flex_1().truncate())
                                        .child(listed.title),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .pl_6()
                                                .text_xs()
                                                .line_height(rems(1.0))
                                                .tabular(),
                                        )
                                        .child(clock_of(listed.seconds)),
                                )
                        }),
                    )),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_3().px_2())
                    .child(
                        MeshTile::new()
                            .look(
                                Look::new()
                                    .size_16()
                                    .flex_shrink_0()
                                    .rounded(theme().radius_lg),
                            )
                            .seed(track.title),
                    )
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(track.title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .truncate()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(track.artist),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1p5().px_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.08))
                                    .h_1()
                                    .overflow_hidden()
                                    .rounded_full(),
                            )
                            .child(
                                div().look(cn([
                                    fill_look(),
                                    fill_style_of(elapsed(), track.seconds),
                                ])),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .justify_between()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(div().child(clock_of(elapsed())))
                            .child(div().child(format!("{speed}x")))
                            .child(div().child(clock_of(track.seconds))),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().justify_center().gap_2())
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Icon)
                            .aria_label("Previous track")
                            .on_click({
                                let go_to = go_to.clone();
                                let index = index.clone();
                                move |_| go_to(before(index()))
                            })
                            .child(SkipBackIcon::new()),
                    )
                    .child(
                        Button::new()
                            .size(ButtonSize::IconLg)
                            .aria_label(play_label)
                            .on_click({
                                let is_playing = is_playing.clone();
                                move |_| is_playing.toggle()
                            })
                            .map(|parent| {
                                if is_playing() {
                                    return parent.child(PauseIcon::new());
                                }
                                parent.child(PlayIcon::new())
                            }),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Icon)
                            .aria_label("Next track")
                            .on_click(move |_| go_to(after(index())))
                            .child(SkipForwardIcon::new()),
                    ),
            )
    }
}
