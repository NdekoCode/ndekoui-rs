use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::ShuffleIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar_art::{ArtOptions, ArtStyle, AvatarArt};
use crate::components::ui::button::Button;
use crate::components::ui::input::Input;

use super::parts::art_option::{ArtOption, card_look, enter_look};

const FIRST_WORDS: [&str; 9] = [
    "quiet", "amber", "north", "early", "velvet", "salt", "paper", "tidal", "clever",
];

const LAST_WORDS: [&str; 8] = [
    "otter", "lantern", "maple", "harbour", "comet", "thistle", "sparrow", "pebble",
];

const MOST_RECENT: usize = 6;

const FALLBACK_SEED: &str = "nobody";

fn seed_of(number: usize) -> String {
    let first = FIRST_WORDS[number % FIRST_WORDS.len()];
    let last = LAST_WORDS[number * 3 % LAST_WORDS.len()];
    format!("{first} {last}")
}

fn art_of(seed: &str, style: ArtStyle) -> ArtOptions {
    let typed = seed.trim();
    let shown = match typed.is_empty() {
        true => FALLBACK_SEED,
        false => typed,
    };
    ArtOptions::new(shown, style)
}

fn remember(recent: &mut Vec<String>, seed: String) {
    let is_blank = seed.trim().is_empty();
    if is_blank {
        return;
    }
    recent.retain(|kept| *kept != seed);
    recent.insert(0, seed);
    recent.truncate(MOST_RECENT);
}

pub struct AvatarGenerator01 {
    key: Key,
}

component!(AvatarGenerator01);
ndekoui_gpui::default_new!(AvatarGenerator01);

#[allow(dead_code)]
impl AvatarGenerator01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AvatarGenerator01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let number = use_signal(window, cx, || 0_usize);
        let seed = use_signal(window, cx, || seed_of(0));
        let style = use_signal(window, cx, || ArtStyle::Critter);
        let recent = use_signal(window, cx, Vec::<String>::new);
        let shown = seed();
        let shuffle = {
            let recent = recent.clone();
            let seed = seed.clone();
            move |_| {
                let next = *number.peek() + 1;
                remember(&mut recent.write(), seed.peek().clone());
                number.set(next);
                seed.set(seed_of(next));
            }
        };
        div()
            .look(cn([
                card_look(),
                Look::new()
                    .flex()
                    .w_full()
                    .max_w_96()
                    .flex_col()
                    .gap_5()
                    .p_5(),
            ]))
            .role(Role::Region)
            .aria_label("Avatar generator")
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.03))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(theme().radius_lg)
                            .py_8(),
                    )
                    .child(
                        div()
                            .id(format!("{shown}-{}", style().label()))
                            .look(enter_look())
                            .child(
                                AvatarArt::new()
                                    .look(Look::new().size(rems(7.0)))
                                    .options(art_of(&shown, style()))
                                    .label(format!("Avatar of {shown}")),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().gap_2())
                    .child(
                        Input::new()
                            .look(Look::new().min_w_0().flex_1())
                            .aria_label("Seed")
                            .placeholder("Type a name or any words")
                            .value(shown.clone())
                            .on_value_change({
                                let seed = seed.clone();
                                move |next: String| seed.set(next)
                            }),
                    )
                    .child(
                        Button::new()
                            .on_click(shuffle)
                            .child(ShuffleIcon::new())
                            .child("Shuffle"),
                    ),
            )
            .child(
                div()
                    .look(Look::new().grid().grid_cols(3).gap_1())
                    .role(Role::Group)
                    .aria_label("Style")
                    .children(ArtStyle::ALL.into_iter().map(|choice| {
                        ArtOption::new(art_of(&shown, choice))
                            .key(choice.label())
                            .label(choice.label())
                            .is_selected(style() == choice)
                            .on_pick({
                                let style = style.clone();
                                move |_| style.set(choice)
                            })
                    })),
            )
            .child(
                div()
                    .look(Look::new().flex().min_h_10().items_center().gap_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .map(|parent| {
                                if recent.read().is_empty() {
                                    return parent
                                        .child("The same words always draw the same avatar.");
                                }
                                parent.child("Before")
                            }),
                    )
                    .children(recent().into_iter().map(|past| {
                        html::button()
                            .key(past.clone())
                            .look(
                                Look::new()
                                    .cursor_pointer()
                                    .rounded_full()
                                    .transition(Moves::MOVE, 150, Curve::Default)
                                    .focus_visible(|look| {
                                        look.ring(px(3.0), theme().ring.opacity(0.4))
                                    })
                                    .active(|look| look.scale(0.95)),
                            )
                            .aria_label(format!("Go back to {past}"))
                            .on_click({
                                let past = past.clone();
                                {
                                    let seed = seed.clone();
                                    move |_| seed.set(past.clone())
                                }
                            })
                            .child(
                                AvatarArt::new()
                                    .look(Look::new().size_8())
                                    .options(art_of(&past, style())),
                            )
                    })),
            )
    }
}
