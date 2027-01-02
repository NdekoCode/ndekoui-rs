use ndekoui_gpui::control::stop_propagation;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::PlusIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::popover::{
    Align, OpenChangeReason, Popover, PopoverContent, PopoverTrigger, Side,
};

use super::capitalized::capitalized;
use super::catalog::PaletteEntry;
use super::palette::Palette;

fn trigger_look() -> Look {
    Look::new()
        .bg(theme().card)
        .text_color(theme().muted_foreground)
        .ring(theme().hairline, theme().foreground.opacity(0.15))
        .absolute()
        .top_neg_2()
        .left_neg_2()
        .flex()
        .size_4()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded_full()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.05)).blur_radius(px(2.0))])
        .transition(Moves::COLORS | Moves::SHADOW, 150, Curve::Default)
        .after(|look| look.absolute().inset_neg_2())
        .hover(|look| {
            look.text_color(theme().foreground)
                .ring_color(theme().foreground.opacity(0.3))
        })
        .focus_visible(|look| look.ring(px(2.0), theme().ring))
        .when_data("popup-open", |look| {
            look.bg(theme().primary)
                .text_color(theme().primary_foreground)
                .ring_color(theme().primary)
        })
}

pub struct InsertButton {
    key: Key,
    x: f64,
    y: f64,
    placement: String,
    on_pick: EventHandler<PaletteEntry>,
}

component!(InsertButton);
ndekoui_gpui::default_new!(InsertButton);

#[allow(dead_code)]
impl InsertButton {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            x: 0.0,
            y: 0.0,
            placement: String::new(),
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn x(mut self, x: f64) -> Self {
        self.x = x;
        self
    }

    pub fn y(mut self, y: f64) -> Self {
        self.y = y;
        self
    }

    pub fn placement(mut self, placement: impl Into<String>) -> Self {
        self.placement = placement.into();
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(PaletteEntry) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for InsertButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            x,
            y,
            placement,
            on_pick,
            ..
        } = self;

        let is_open = use_signal(window, cx, || false);
        let anchor_style = Look::new().translate(px(x as f32), px(y as f32));
        let label = format!("Add a step {placement}");
        let shown_placement = capitalized(&placement);
        let pick = {
            let is_open = is_open.clone();
            move |entry: PaletteEntry| {
                is_open.set(false);
                on_pick.call(entry);
            }
        };
        html::tag()
            .look(cn([
                Look::new().absolute().top_0().left_0().size_0(),
                anchor_style,
            ]))
            .on_pointer_down(|_| stop_propagation())
            .child(
                Popover::new()
                    .open(is_open())
                    .on_open_change(move |(next, _reason): (bool, OpenChangeReason)| {
                        is_open.set(next)
                    })
                    .child(
                        PopoverTrigger::new()
                            .look(trigger_look())
                            .aria_label(label)
                            .child(
                                PlusIcon::new()
                                    .look(Look::new().size_2p5())
                                    .stroke_width(2.5),
                            ),
                    )
                    .child(
                        PopoverContent::new()
                            .look(Look::new().flex().max_h_80().w_64().flex_col().p_2())
                            .side(Side::Right)
                            .align(Align::Start)
                            .side_offset(10.0)
                            .child(
                                Palette::new()
                                    .placement(shown_placement)
                                    .pressed(None)
                                    .on_pick(pick),
                            ),
                    ),
            )
    }
}
