use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::icons::{ChevronLeftIcon, ChevronRightIcon, PauseIcon, PlayIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::tabs::{
    Tabs as TabsPrimitive, TabsList as TabsListPrimitive, TabsTab as TabsTabPrimitive,
};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::timer_ring::{TimerRing, TimerRingSize};

use super::data::{SLIDES, Slide};

fn tab_look() -> Look {
    Look::new()
        .group("dot")
        .flex()
        .h_8()
        .cursor_pointer()
        .items_center()
        .rounded_full()
        .px_2()
        .focus_visible(|look| {
            look.ring(px(2.0), theme().ring)
                .ring_offset(px(2.0), theme().background)
        })
}

fn dot_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.15))
        .size_2()
        .rounded_full()
        .transition(Moves::COLORS, 150, Curve::Default)
        .group_hover("dot", |look| look.bg(theme().foreground.opacity(0.25)))
        .group_data("dot", "active", |look| look.bg(theme().foreground))
}

fn rotation_label_of(is_rotating: bool) -> &'static str {
    if is_rotating {
        return "Pause the quotes";
    }
    "Play the quotes"
}

fn is_slide_id(value: &str) -> bool {
    SLIDES.iter().any(|slide| slide.id == value)
}

fn tab_label_of(position: usize, slide: &Slide) -> String {
    let count = SLIDES.len();
    format!("Quote {position} of {count}, {}", slide.person.name)
}

pub struct CarouselControls {
    key: Key,
    active_id: &'static str,
    is_rotating: bool,
    is_clock_running: bool,
    seconds: f64,
    on_pick: EventHandler<String>,
    on_previous: EventHandler<()>,
    on_next: EventHandler<()>,
    on_toggle_rotation: EventHandler<()>,
}

component!(CarouselControls);
ndekoui_gpui::default_new!(CarouselControls);

#[allow(dead_code)]
impl CarouselControls {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            active_id: "",
            is_rotating: false,
            is_clock_running: false,
            seconds: 0.0,
            on_pick: Callback::new(|_| {}),
            on_previous: Callback::new(|_| {}),
            on_next: Callback::new(|_| {}),
            on_toggle_rotation: Callback::new(|_| {}),
        }
    }

    pub fn active_id(mut self, active_id: &'static str) -> Self {
        self.active_id = active_id;
        self
    }

    pub fn is_rotating(mut self, is_rotating: bool) -> Self {
        self.is_rotating = is_rotating;
        self
    }

    /// Whether the ring fills now. It fills in `seconds`, once for each quote.
    pub fn is_clock_running(mut self, is_clock_running: bool) -> Self {
        self.is_clock_running = is_clock_running;
        self
    }

    pub fn seconds(mut self, seconds: f64) -> Self {
        self.seconds = seconds;
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(String) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }

    pub fn on_previous(mut self, on_previous: impl Fn(()) + 'static) -> Self {
        self.on_previous = Callback::new(on_previous);
        self
    }

    pub fn on_next(mut self, on_next: impl Fn(()) + 'static) -> Self {
        self.on_next = Callback::new(on_next);
        self
    }

    pub fn on_toggle_rotation(mut self, on_toggle_rotation: impl Fn(()) + 'static) -> Self {
        self.on_toggle_rotation = Callback::new(on_toggle_rotation);
        self
    }
}

impl RenderOnce for CarouselControls {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            active_id,
            is_rotating,
            is_clock_running,
            seconds,
            on_pick,
            on_previous,
            on_next,
            on_toggle_rotation,
            ..
        } = self;

        let pick_tab = move |value: String| {
            if is_slide_id(&value) {
                on_pick.call(value);
            }
        };
        let swap_key = is_rotating.to_string();
        let ring_share = match is_rotating {
            true => 1.0,
            false => 0.0,
        };
        let rotation_label = rotation_label_of(is_rotating);
        div()
            .look(Look::new().flex().items_center().gap_1())
            .child(
                Button::new()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .rounded_full(),
                    )
                    .r#type("button")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label(rotation_label)
                    .on_click(move |_| on_toggle_rotation.call(()))
                    .child(
                        TimerRing::new()
                            .key((active_id, u32::from(is_rotating)))
                            .look(Look::new().text_color(theme().foreground))
                            .size(TimerRingSize::Around)
                            .from(0.0)
                            .share(ring_share)
                            .seconds(seconds)
                            .is_running(is_clock_running),
                    )
                    .child(Swap::new().swap_key(swap_key).content(move || {
                        Roots::new()
                            .when(is_rotating, |parent| {
                                parent.child(PauseIcon::new().look(Look::new().size_3()))
                            })
                            .when(!is_rotating, |parent| {
                                parent.child(PlayIcon::new().look(Look::new().size_3()))
                            })
                    })),
            )
            .child(
                Button::new()
                    .r#type("button")
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::IconSm)
                    .aria_label("Show the previous quote")
                    .on_click(move |_| on_previous.call(()))
                    .child(ChevronLeftIcon::new()),
            )
            .child(
                TabsPrimitive::new()
                    .value(active_id)
                    .on_value_change(pick_tab)
                    .child(
                        TabsListPrimitive::new()
                            .look(Look::new().flex().items_center().px_1())
                            .activate_on_focus(true)
                            .aria_label("Choose a quote")
                            .children(SLIDES.iter().enumerate().map(|(index, slide)| {
                                TabsTabPrimitive::new()
                                    .key(slide.id)
                                    .look(tab_look())
                                    .value(slide.id)
                                    .aria_label(tab_label_of(index + 1, slide))
                                    .child(div().look(dot_look()))
                            })),
                    ),
            )
            .child(
                Button::new()
                    .r#type("button")
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::IconSm)
                    .aria_label("Show the next quote")
                    .on_click(move |_| on_next.call(()))
                    .child(ChevronRightIcon::new()),
            )
    }
}
