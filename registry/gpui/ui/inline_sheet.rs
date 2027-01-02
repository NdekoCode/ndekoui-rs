#![allow(dead_code, reason = "a project uses only some of the parts")]

use gpui::{ClickEvent, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Role, canvas};
use ndekoui_gpui::control;
use ndekoui_gpui::control::{Attributes, use_focus_handle};
use ndekoui_gpui::focus_trap::InitialFocusTarget;
use ndekoui_gpui::icons::XIcon;
use ndekoui_gpui::layer::{BareButton, Layer, bare_button, use_popup_focus, use_stage};
use ndekoui_gpui::look::Boxed;
use ndekoui_gpui::motion::ValueVelocity;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::dialog::dialog_shadow;

const CLOSE_AFTER_PX: f64 = 80.0;

const DRAG_SLACK_PX: f64 = 4.0;

const EXIT_MS: u64 = 300;

/// The gap between the panel and the box around it, crossed too when the panel comes and goes.
const GAP: Pixels = px(16.0);

/// A grip pulled up or down with the pointer.
#[derive(Clone, Copy)]
pub(crate) struct Pull {
    start: CopyValue<Option<f64>>,
    distance: Signal<Option<f64>>,
    speed: CopyValue<ValueVelocity>,
    was_dragged: CopyValue<bool>,
}

#[derive(Clone, Copy)]
pub(crate) struct Release {
    pub distance: f64,
    /// Pixels in a second.
    pub velocity: f64,
}

#[track_caller]
pub(crate) fn use_pull(window: &mut Window, cx: &mut App) -> Pull {
    Pull {
        start: use_hook(window, cx, || CopyValue::new(None)),
        distance: use_signal(window, cx, || None),
        speed: use_hook(window, cx, || CopyValue::new(ValueVelocity::new(0.0, 0.0))),
        was_dragged: use_hook(window, cx, || CopyValue::new(false)),
    }
}

impl Pull {
    /// How far the grip is from where it was pressed, while it is held.
    pub(crate) fn distance(&self) -> Option<f64> {
        self.distance.get()
    }

    pub(crate) fn start(&self, event: &MouseDownEvent) {
        self.start.set(Some(height_of(event.position.y)));
        self.speed.set(ValueVelocity::new(0.0, now_ms()));
        self.was_dragged.set(false);
    }

    /// Whether the press that ends moved the grip. Asked once by press.
    pub(crate) fn take_was_dragged(&self) -> bool {
        let was_dragged = self.was_dragged.get();
        self.was_dragged.set(false);
        was_dragged
    }

    fn move_to(&self, place: f64) {
        let Some(start) = self.start.get() else {
            return;
        };
        let distance = place - start;
        self.speed.with_mut(|speed| speed.set(distance, now_ms()));
        let is_drag = distance.abs() > DRAG_SLACK_PX;
        if is_drag {
            self.was_dragged.set(true);
        }
        self.distance.set(Some(distance));
    }

    fn end(&self) -> Option<Release> {
        self.start.get()?;
        self.start.set(None);
        let distance = self.distance.get().unwrap_or_default();
        let velocity = self.speed.with(|speed| speed.velocity(now_ms()));
        self.distance.set(None);
        Some(Release { distance, velocity })
    }

    /// Goes in the grip, as one of its children: the pointer is followed out of the grip too.
    pub(crate) fn probe(&self, on_release: Callback<Release>) -> impl IntoElement + use<> {
        let pull = *self;
        canvas(
            |_, _, _| {},
            move |_, (), window, _| {
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, _| {
                    if phase.capture() {
                        pull.move_to(height_of(event.position.y));
                    }
                });
                window.on_mouse_event(move |_: &MouseUpEvent, phase, _, _| {
                    if !phase.capture() {
                        return;
                    }
                    if let Some(release) = pull.end() {
                        on_release.call(release);
                    }
                });
            },
        )
        .absolute()
        .size_0()
    }
}

fn height_of(place: Pixels) -> f64 {
    f64::from(f32::from(place))
}

pub(crate) fn grip() -> Look {
    Look::new()
        .group("grip")
        .flex()
        .h_7()
        .w_full()
        .flex_shrink_0()
        .cursor_grab()
        .items_center()
        .justify_center()
        .active(|look| look.cursor_grabbing())
}

pub(crate) fn grip_bar() -> Look {
    let theme = theme();
    Look::new()
        .h_1()
        .w_9()
        .rounded_full()
        .bg(theme.foreground.opacity(0.2))
        .group_focus_visible("grip", move |look| look.bg(theme.primary))
        .transition(Moves::COLORS, 150, Curve::Default)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InlineSheetSide {
    #[default]
    Bottom,
    Start,
    Center,
}

impl InlineSheetSide {
    fn place(self) -> Look {
        let look = Look::new().absolute();
        match self {
            Self::Bottom => look
                .left_2()
                .right_2()
                .bottom_2()
                .flex()
                .flex_col()
                .transition(Moves::MOVE, 300, Curve::Drawer),
            Self::Start => look
                .top_2()
                .bottom_2()
                .left_2()
                .flex()
                .w(rems(19.0))
                .max_w_calc(1.0, px(-56.0))
                .flex_col()
                .transition(Moves::MOVE, 300, Curve::Drawer),
            Self::Center => look
                .top(relative(0.5))
                .left(relative(0.5))
                .max_h_calc(1.0, px(-32.0))
                .w_calc(1.0, px(-32.0))
                .max_w(rems(28.0))
                .translate(relative(-0.5), relative(-0.5))
                .overflow_x_hidden()
                .overflow_y_scroll()
                .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong),
        }
    }

    fn shut(self, look: Look) -> Look {
        match self {
            Self::Bottom => look.translate_y_calc(1.0, GAP),
            Self::Start => look.translate_x_calc(-1.0, -GAP),
            Self::Center => look.scale(0.95).opacity(0.0),
        }
    }

    fn shutting(self, look: Look) -> Look {
        let look = self.shut(look);
        let is_center = self == Self::Center;
        if is_center {
            return look.transition_duration(150);
        }
        look
    }

    fn look(self) -> Look {
        self.place()
            .starting(move |look| self.shut(look))
            .ending(move |look| self.shutting(look))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InlineSheetCloser {
    #[default]
    Button,
    Grip,
    None,
}

control! {
    InlineSheet as "inline-sheet" {
        props {
            side: InlineSheetSide = InlineSheetSide::default(),
            is_open: bool = false,
            closer: InlineSheetCloser = InlineSheetCloser::default(),
            is_modal: bool = true,
            panel_look: Look = Look::new(),
        }
        texts { label, labelled_by, described_by, close_label, name }
        events { on_close(()) }
    }
}

fn backdrop() -> Look {
    Look::new()
        .absolute()
        .inset_0()
        .cursor_default()
        .bg(black().opacity(0.4))
        .transition(Moves::OPACITY, 200, Curve::Default)
        .starting(|look| look.opacity(0.0))
        .ending(|look| look.opacity(0.0))
}

fn panel() -> Look {
    let theme = theme();
    Look::new()
        .bg(theme.card)
        .ring(theme.hairline, theme.border)
        .rounded(theme.radius_2xl)
        .shadow_css(&dialog_shadow())
}

struct Closing {
    label: SharedString,
    name: Option<SharedString>,
    close: Callback<()>,
}

impl Closing {
    /// What `[data-sheet-close="name"]` finds.
    fn mark(&self) -> SharedString {
        let name = self.name.clone().unwrap_or_default();
        format!("sheet-close={name}").into()
    }
}

/// The grip closes the sheet when it is pressed, and when it is pulled far enough.
#[track_caller]
fn use_grip(window: &mut Window, cx: &mut App, pull: Pull, closing: &Closing) -> Boxed {
    let mut attributes = Attributes::new("grip");
    attributes.set_label(closing.label.clone());
    if let Some(name) = &closing.name {
        attributes.set_name(name.clone());
    }
    attributes.mark(closing.mark(), true);
    let button = BareButton {
        attributes,
        look: grip(),
        disabled: false,
        focusable_when_disabled: false,
    };
    let close = closing.close.clone();
    let button = bare_button(window, cx, button, move |_: &ClickEvent, _, _| {
        let was_dragged = pull.take_was_dragged();
        if !was_dragged {
            close.call(());
        }
    });
    let close = closing.close.clone();
    let on_release = Callback::new(move |release: Release| {
        let is_far_enough = release.distance > CLOSE_AFTER_PX;
        if is_far_enough {
            close.call(());
        }
    });
    button
        .on_mouse_down(MouseButton::Left, move |event, _, _| pull.start(event))
        .child(div().look(grip_bar()))
        .child(pull.probe(on_release))
}

fn close_row(closing: &Closing) -> impl IntoElement {
    let close = closing.close.clone();
    let row = Look::new().flex().flex_shrink_0().justify_end();
    let button = Button::new()
        .variant(ButtonVariant::Ghost)
        .size(ButtonSize::IconSm)
        .on_click(move |_| close.call(()))
        .look(Look::new().text_color(theme().muted_foreground))
        .aria_label(closing.label.clone())
        .data(closing.mark(), true)
        .child(XIcon::new());
    div().look(row).child(button)
}

impl RenderOnce for InlineSheet {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_open = self.is_open;
        let layer = use_hook(window, cx, || Layer::new(false));
        layer.follow(Some(is_open), None);
        let stage = use_stage(window, cx, is_open, EXIT_MS);
        let inside = use_focus_handle(window, cx);
        // A sheet that is open with its page does not take the focus from it.
        let came_with_page = use_hook(window, cx, || CopyValue::new(is_open));
        if !is_open {
            came_with_page.set(false);
        }
        let choose = Callback::new(move |_| {
            if came_with_page.get() {
                return InitialFocusTarget::Unchanged;
            }
            InitialFocusTarget::FirstTabbable
        });
        use_popup_focus(window, cx, layer, &inside, Some(choose));
        let pull = use_pull(window, cx);
        let on_close = self.on_close;
        let closing = Closing {
            label: self.close_label.unwrap_or_default(),
            name: self.name,
            close: Callback::new(move |()| {
                if let Some(on_close) = &on_close {
                    on_close.call(());
                }
            }),
        };
        let is_bottom = self.side == InlineSheetSide::Bottom;
        let shows_grip = is_bottom && self.closer == InlineSheetCloser::Grip;
        let shows_button = self.closer == InlineSheetCloser::Button;
        let grip = use_grip(window, cx, pull, &closing);
        if !stage.is_mounted {
            return gpui::Empty.into_any_element();
        }
        let mut panel_look = cn([panel(), self.side.look(), self.panel_look]);
        if let Some(distance) = pull.distance() {
            let down = px(distance.max(0.0) as f32);
            panel_look = panel_look.no_transition().translate_y(down);
        }
        let shut = closing.close.clone();
        let backdrop = div()
            .id("backdrop")
            .look(backdrop())
            .occlude()
            .on_click(move |_, _, _| shut.call(()));
        let panel = div()
            .id("panel")
            .role(Role::Dialog)
            .when_some(self.label, |panel, label| panel.aria_label(label))
            .look(panel_look)
            .occlude()
            .track_focus(&inside.tab_stop(false))
            .when(shows_grip, |panel| panel.child(grip))
            .when(shows_button, |panel| panel.child(close_row(&closing)))
            .children(self.children);
        let shut = closing.close.clone();
        let whole = Look::new().absolute().inset_0().z(20);
        self.attributes
            .draw(cn([whole, self.look]))
            .on_key_down(move |event, _, cx| {
                let is_escape = event.keystroke.key == "escape";
                if is_escape {
                    cx.stop_propagation();
                    shut.call(());
                }
            })
            .child(stage.mark(backdrop, is_open))
            .child(stage.mark(panel, is_open))
            .into_any_element()
    }
}
