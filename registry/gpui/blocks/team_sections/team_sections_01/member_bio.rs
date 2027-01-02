use ndekoui_gpui::html;
use ndekoui_gpui::html::ResizeEvent;
use ndekoui_gpui::prelude::*;

use crate::components::core::word_roll::WordRoll;
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const TOGGLE_LABELS: [&str; 2] = ["Read more", "Show less"];

fn bio_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .text_size(px(13.0))
        .line_height(rems(1.25))
}

/// Three lines, what `line_clamp` leaves.
const CUT_HEIGHT: f64 = 60.0;

/// The whole text, unseen behind the cut one: its height tells whether something is cut.
fn whole_bio_look() -> Look {
    cn([
        bio_look(),
        Look::new().absolute().top_0().left_0().w_full().invisible(),
    ])
}

fn toggle_look() -> Look {
    Look::new().mx_neg_1().h_6().px_1().text_size(px(13.0))
}

fn toggle_label_of(is_open: bool) -> &'static str {
    if is_open {
        return "Show less";
    }
    "Read more"
}

fn clamp_of(is_open: bool) -> Look {
    if is_open {
        return Look::new();
    }
    Look::new().line_clamp(3)
}

pub struct MemberBio {
    key: Key,
    name: &'static str,
    bio: &'static str,
    is_open: bool,
    is_pressed: bool,
    on_toggle: EventHandler<()>,
}

component!(MemberBio);
ndekoui_gpui::default_new!(MemberBio);

#[allow(dead_code)]
impl MemberBio {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            name: "",
            bio: "",
            is_open: false,
            is_pressed: false,
            on_toggle: Callback::new(|_| {}),
        }
    }

    pub fn name(mut self, name: &'static str) -> Self {
        self.name = name;
        self
    }

    pub fn bio(mut self, bio: &'static str) -> Self {
        self.bio = bio;
        self
    }

    pub fn is_open(mut self, is_open: bool) -> Self {
        self.is_open = is_open;
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(()) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }
}

impl RenderOnce for MemberBio {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            name,
            bio,
            is_open,
            is_pressed,
            on_toggle,
            ..
        } = self;

        let bio_id = use_id(window, cx);
        let can_expand = use_signal(window, cx, || true);
        let measure = {
            let can_expand = can_expand.clone();
            move |event: ResizeEvent| {
                let Ok(whole) = event.get_border_box_size();
                can_expand.set(whole.height > CUT_HEIGHT + 1.0);
            }
        };
        let shows_toggle = can_expand() || is_open;
        let text_look = cn([bio_look(), clamp_of(is_open)]);
        let own_toggle_look = cn([toggle_look(), pressed_quiet_of(is_pressed)]);
        let labels = TOGGLE_LABELS.iter().map(|label| label.to_string());
        let labels: Vec<String> = labels.collect();
        div()
            .look(
                Look::new()
                    .relative()
                    .flex()
                    .flex_col()
                    .items_start()
                    .gap_1(),
            )
            .child(
                html::tag()
                    .look(whole_bio_look())
                    .data("aria-hidden", true)
                    .on_resize(measure)
                    .child(bio),
            )
            .child(
                AnimatedSize::new()
                    .look(Look::new().w_full())
                    .child(html::tag().look(text_look).id(bio_id).child(bio)),
            )
            .when(shows_toggle, |parent| {
                parent.child(
                    Button::new()
                        .look(own_toggle_look)
                        .r#type("button")
                        .variant(ButtonVariant::Link)
                        .size(ButtonSize::Sm)
                        .aria_expanded(is_open)
                        .on_click(move |_| on_toggle.call(()))
                        .child(
                            WordRoll::new()
                                .text(toggle_label_of(is_open))
                                .labels(labels),
                        )
                        .child(
                            div()
                                .look(Look::new().sr_only())
                                .child(format!(" about {name}")),
                        ),
                )
            })
    }
}
