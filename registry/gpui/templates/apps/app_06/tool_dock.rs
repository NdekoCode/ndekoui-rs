use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{
    CircleIcon, Icon, MousePointerIcon, SquareIcon, TriangleIcon, TypeIcon, ZoomInIcon, ZoomOutIcon,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::model::{Kind, Tool};
use super::store::{Store, act};

fn dock_look() -> Look {
    Look::new()
        .bg(theme().popover)
        .ring(theme().hairline, theme().border)
        .flex()
        .items_center()
        .gap_0p5()
        .rounded_full()
        .p_1()
        .shadow_css(&[
            BoxShadow::new(px(0.0), px(10.0), black().opacity(0.08))
                .blur_radius(px(15.0))
                .spread_radius(px(-3.0)),
            BoxShadow::new(px(0.0), px(4.0), black().opacity(0.08))
                .blur_radius(px(6.0))
                .spread_radius(px(-4.0)),
        ])
}

fn tool_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .rounded_full()
        .when_data("aria-pressed", |look| {
            look.bg(theme().primary.opacity(0.1))
                .text_color(theme().primary_ink)
        })
}

const TOOLS: [(Tool, &str, &str); 5] = [
    (Tool::Select, "Select", "V"),
    (Tool::Draw(Kind::Rectangle), "Rectangle", "R"),
    (Tool::Draw(Kind::Ellipse), "Ellipse", "O"),
    (Tool::Draw(Kind::Triangle), "Triangle", "G"),
    (Tool::Draw(Kind::Text), "Text", "T"),
];

pub fn icon_of(tool: Tool) -> Icon {
    match tool {
        Tool::Select => MousePointerIcon,
        Tool::Draw(Kind::Rectangle) => SquareIcon,
        Tool::Draw(Kind::Ellipse) => CircleIcon,
        Tool::Draw(Kind::Triangle) => TriangleIcon,
        Tool::Draw(Kind::Text) => TypeIcon,
    }
}

pub struct ToolDock {
    key: Key,
    store: Store,
}

component!(ToolDock);

#[allow(dead_code)]
impl ToolDock {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
        }
    }
}

impl RenderOnce for ToolDock {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, .. } = self;

        let studio = store.read();
        let percent = (studio.zoom * 100.0).round();
        div()
            .look(
                Look::new()
                    .pointer_events_none()
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom_3()
                    .z(10)
                    .flex()
                    .flex_wrap()
                    .justify_center()
                    .gap_2()
                    .px_3(),
            )
            .child(
                div()
                    .look(dock_look())
                    .role(Role::Toolbar)
                    .aria_label("Tools")
                    .children(TOOLS.into_iter().map(|(tool, name, key)| {
                        Button::new()
                            .key(name)
                            .look(tool_look())
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Icon)
                            .title(format!("{name} ({key})"))
                            .aria_label(name)
                            .aria_keyshortcuts(key)
                            .aria_pressed(studio.tool == tool)
                            .on_click({
                                let store = store.clone();
                                let tool = tool.clone();
                                move |_| act(store, |studio| studio.tool = tool)
                            })
                            .child((icon_of(tool)).draw().into_any_element())
                    })),
            )
            .child(
                div()
                    .look(dock_look())
                    .role(Role::Group)
                    .aria_label("Zoom")
                    .child(
                        Button::new()
                            .look(tool_look())
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Icon)
                            .aria_label("Zoom out")
                            .on_click({
                                let store = store.clone();
                                move |_| act(store, |studio| studio.zoom_by(false))
                            })
                            .child(ZoomOutIcon::new()),
                    )
                    .child(
                        html::button()
                            .look(
                                Look::new()
                                    .h_9()
                                    .w(rems(3.5))
                                    .cursor_pointer()
                                    .rounded_full()
                                    .text_size(px(13.0))
                                    .tabular()
                                    .transition(Moves::COLORS, 150, Curve::Default)
                                    .hover(|look| look.bg(theme().foreground.opacity(0.05)))
                                    .focus_visible(|look| {
                                        look.ring(px(3.0), theme().ring.opacity(0.4))
                                    }),
                            )
                            .title("Fit the page")
                            .aria_label(format!("{percent} percent. Fit the page"))
                            .on_click({
                                let store = store.clone();
                                move |_| act(store, |studio| studio.is_fitted = true)
                            })
                            .child(format!("{percent}%")),
                    )
                    .child(
                        Button::new()
                            .look(tool_look())
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Icon)
                            .aria_label("Zoom in")
                            .on_click(move |_| act(store, |studio| studio.zoom_by(true)))
                            .child(ZoomInIcon::new()),
                    ),
            )
    }
}
