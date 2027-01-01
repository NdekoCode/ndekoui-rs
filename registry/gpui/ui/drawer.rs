#![allow(dead_code, reason = "a project uses only some of the parts")]

use gpui::{ClickEvent, KeyDownEvent, Pixels, Role};
use ndekoui_gpui::control;
use ndekoui_gpui::control::{Attributes, use_focus_handle};
use ndekoui_gpui::layer::{BareButton, Layer, bare_button, floating, use_popup_focus, use_stage};
use ndekoui_gpui::motion::use_measured_size;
use ndekoui_gpui::popup::OpenChangeReason;
use ndekoui_gpui::prelude::*;

use crate::components::ui::dialog::{
    Dialog, DialogClose, DialogTrigger, Modal, dialog_description, dialog_shadow, float_modal,
    use_dialog,
};
use crate::components::ui::inline_sheet::{Release, grip, grip_bar, use_pull};
use crate::components::ui::popover::plain_part;

const EXIT_MS: u64 = 200;

const STRETCH: f64 = 0.2;

const THROW_SECONDS: f64 = 0.18;

const CLOSE_SHARE: f64 = 0.35;

const GRIP_HEIGHT: f32 = 28.0;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Landing {
    Snap(usize),
    Close,
}

fn highest_of(snap_points: &[f64]) -> Option<f64> {
    snap_points.iter().copied().reduce(f64::max)
}

fn stretched_of(distance: f64, room_above: f64) -> f64 {
    let past = -room_above - distance;
    if past <= 0.0 {
        return distance;
    }
    -room_above - past * STRETCH
}

fn landing_of(snap_points: &[f64], snap: usize, thrown: f64, panel_height: f64) -> Landing {
    let Some(highest) = highest_of(snap_points) else {
        let is_far = thrown > panel_height * CLOSE_SHARE;
        if is_far {
            return Landing::Close;
        }
        return Landing::Snap(0);
    };
    let viewport = panel_height / highest;
    let shown = snap_points[snap] - thrown / viewport;
    let mut landing = Landing::Close;
    let mut nearest = shown.abs();
    for (index, point) in snap_points.iter().enumerate() {
        let distance = (shown - point).abs();
        if distance < nearest {
            nearest = distance;
            landing = Landing::Snap(index);
        }
    }
    landing
}

fn neighbour_of(snap_points: &[f64], snap: usize, is_up: bool) -> Landing {
    if is_up {
        let last = snap_points.len().saturating_sub(1);
        return Landing::Snap(last.min(snap + 1));
    }
    if snap == 0 {
        return Landing::Close;
    }
    Landing::Snap(snap - 1)
}

fn clicked_of(snap_points: &[f64], snap: usize) -> Landing {
    if snap_points.len() < 2 {
        return Landing::Close;
    }
    let is_highest = snap + 1 == snap_points.len();
    if is_highest {
        return Landing::Snap(0);
    }
    Landing::Snap(snap + 1)
}

/// The share of the window that the panel keeps under its bottom edge.
fn hidden_share_of(snap_points: &[f64], snap: usize) -> f64 {
    let highest = highest_of(snap_points).unwrap_or_default();
    let shown = snap_points.get(snap).copied().unwrap_or_default();
    highest - shown
}

fn window_share(share: f64) -> Pixels {
    let percent = share * 100.0;
    vh(percent as f32)
}

fn grip_label_of(snap_points: &[f64], snap: usize) -> String {
    if snap_points.len() < 2 {
        return "Close the drawer".to_string();
    }
    let shown = snap_points.get(snap).copied().unwrap_or_default();
    let percent = (shown * 100.0).round();
    format!("Resize the drawer, {percent}% of the screen. Use the up and down arrows")
}

pub type Drawer = Dialog;

pub type DrawerTrigger = DialogTrigger;

pub type DrawerClose = DialogClose;

fn drawer_popup() -> Look {
    Look::new()
        .absolute()
        .left_0()
        .right_0()
        .bottom_0()
        .mx_auto()
        .w_full()
        .max_w(rems(32.0))
        .transition(Moves::MOVE, 300, Curve::Drawer)
        .starting(|look| look.translate_y(relative(1.0)))
        .ending(|look| look.translate_y(relative(1.0)).transition_duration(EXIT_MS))
}

fn drawer_panel() -> Look {
    let theme = theme();
    Look::new()
        .relative()
        .flex()
        .max_h(vh(92.0))
        .flex_col()
        .rounded_t(theme.radius_2xl)
        .bg(theme.card)
        .text_color(theme.card_foreground)
        .ring(theme.hairline, theme.border)
        .shadow_css(&dialog_shadow())
        .transition(Moves::MOVE, 300, Curve::Drawer)
        .after(move |look| {
            look.absolute()
                .left_0()
                .right_0()
                .top(relative(1.0))
                .h_40()
                .bg(theme.card)
        })
}

control! {
    DrawerContent as "drawer-content" {
        props {
            snap_points: Vec<f64> = Vec::new(),
            default_snap: usize = 0,
        }
        events { on_snap_change(usize) }
    }
}

impl RenderOnce for DrawerContent {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = use_dialog(window, cx);
        let layer = context.layer;
        let stage = use_stage(window, cx, layer.is_open(), EXIT_MS);
        let inside = use_focus_handle(window, cx);
        use_popup_focus(window, cx, layer, &inside, None);
        if !stage.is_mounted {
            return floating(None);
        }
        let panel = DrawerPanel {
            key: Key::here(),
            layer,
            snap_points: self.snap_points,
            default_snap: self.default_snap,
            on_snap_change: self.on_snap_change,
            children: self.children,
        };
        let look = cn([drawer_popup(), self.look]);
        let popup = context.popup(self.attributes, look).child(panel);
        let modal = Modal {
            context,
            stage,
            inside,
            veil: Look::new(),
            popup,
        };
        float_modal(modal, window)
    }
}

struct DrawerPanel {
    key: Key,
    layer: Layer,
    snap_points: Vec<f64>,
    default_snap: usize,
    on_snap_change: Option<Callback<usize>>,
    children: Vec<AnyElement>,
}

component!(DrawerPanel);

impl RenderOnce for DrawerPanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let layer = self.layer;
        let default_snap = self.default_snap;
        let snap = use_signal(window, cx, || default_snap);
        let measured = use_measured_size(window, cx);
        let pull = use_pull(window, cx);
        let points = self.snap_points;
        let on_snap_change = self.on_snap_change;
        let land = Callback::new(move |landing: Landing| match landing {
            Landing::Close => layer.change(false, OpenChangeReason::ClosePress),
            Landing::Snap(next) => {
                let is_same = *snap.peek() == next;
                if is_same {
                    return;
                }
                snap.set(next);
                if let Some(on_snap_change) = &on_snap_change {
                    on_snap_change.call(next);
                }
            }
        });
        let panel_height = measured.size().map(|size| size.height);
        let panel_height = panel_height.unwrap_or_default();
        let at = snap.get();
        let highest = highest_of(&points);
        let hidden = hidden_share_of(&points, at);
        let whole_height = panel_height / highest.unwrap_or(1.0);
        let room_above = whole_height * hidden;
        let mut attributes = Attributes::new("grip");
        attributes.set_label(grip_label_of(&points, at).into());
        let button = BareButton {
            attributes,
            look: cn([grip(), Look::new().rounded_t(theme().radius_2xl)]),
            disabled: false,
            focusable_when_disabled: false,
        };
        let click_points = points.clone();
        let click = land.clone();
        let button = bare_button(window, cx, button, move |_: &ClickEvent, _, _| {
            let was_dragged = pull.take_was_dragged();
            if !was_dragged {
                click.call(clicked_of(&click_points, at));
            }
        });
        let release_points = points.clone();
        let release = land.clone();
        let on_release = Callback::new(move |released: Release| {
            let distance = stretched_of(released.distance, room_above);
            let thrown = distance + released.velocity * THROW_SECONDS;
            release.call(landing_of(&release_points, at, thrown, panel_height));
        });
        let key_points = points.clone();
        let press_key = move |event: &KeyDownEvent, _: &mut Window, cx: &mut App| {
            let is_up = event.keystroke.key == "up";
            let is_down = event.keystroke.key == "down";
            if !is_up && !is_down {
                return;
            }
            cx.stop_propagation();
            land.call(neighbour_of(&key_points, at, is_up));
        };
        let bar = grip_bar().group_hover("grip", |look| look.bg(theme().foreground.opacity(0.35)));
        let button = button
            .on_mouse_down(MouseButton::Left, move |event, _, _| pull.start(event))
            .on_key_down(press_key)
            .child(div().look(bar))
            .child(pull.probe(on_release));
        let mut down = window_share(hidden);
        let mut look = drawer_panel();
        if let Some(distance) = pull.distance() {
            down += px(stretched_of(distance, room_above) as f32);
            look = look.no_transition();
        }
        look = look.translate_y(down);
        if let Some(highest) = highest {
            look = look.h(window_share(highest));
        }
        let mut body = Look::new().flex().min_h_0().flex_col();
        if let Some(shown) = points.get(at) {
            body = body.h(window_share(*shown) - px(GRIP_HEIGHT));
        }
        div()
            .id("panel")
            .look(look)
            .occlude()
            .child(measured.probe())
            .child(button)
            .child(div().look(body).children(self.children))
    }
}

plain_part!(
    DrawerHeader as "drawer-header",
    Look::new().flex().flex_shrink_0().flex_col().gap_1().px_5().pb_3()
);

plain_part!(
    DrawerBody as "drawer-body",
    Look::new().min_h_0().flex_1().overflow_y_scroll().px_5().pb_4()
);

plain_part!(
    DrawerFooter as "drawer-footer",
    Look::new().flex().flex_shrink_0().flex_col().gap_2().px_5().pt_3().pb_5()
);

fn drawer_title() -> Look {
    Look::new()
        .text_size(rems(1.0))
        .line_height(relative(1.5))
        .font_weight(FontWeight::SEMIBOLD)
        .balance()
}

control! { DrawerTitle as "drawer-title" {} }

impl RenderOnce for DrawerTitle {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let layer = use_dialog(window, cx).layer;
        layer.name_from(&mut self.children);
        let look = cn([drawer_title(), self.look]);
        self.attributes.set_default_role(Role::Heading);
        self.attributes.draw(look).children(self.children)
    }
}

control! { DrawerDescription as "drawer-description" {} }

impl RenderOnce for DrawerDescription {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let layer = use_dialog(window, cx).layer;
        layer.describe_from(&mut self.children);
        let look = cn([dialog_description(), self.look]);
        self.attributes.draw(look).children(self.children)
    }
}
