use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::CheckIcon;
use ndekoui_gpui::prelude::*;

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::recipes::focus_ring;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};

use super::data::{TOOLS, Tool, ToolId, name_of};

fn pill_look() -> Look {
    Look::new()
        .flex()
        .h_7()
        .cursor_pointer()
        .items_center()
        .gap_1p5()
        .rounded_full()
        .pl_1p5()
        .pr_2p5()
        .text_xs()
        .line_height(rems(1.0))
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::OutStrong)
        .active(|look| look.scale(0.97))
}

fn connected_pill_look() -> Look {
    Look::new()
        .bg(theme().success.opacity(0.1))
        .text_color(theme().success_foreground)
}

fn waiting_pill_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.05))
        .text_color(theme().foreground)
        .hover(|look| look.bg(theme().foreground.opacity(0.08)))
}

fn tone_of(is_connected: bool) -> Look {
    if is_connected {
        return connected_pill_look();
    }
    waiting_pill_look()
}

struct ToolPill {
    key: Key,
    tool: &'static Tool,
    is_connected: bool,
    is_open: bool,
    is_pressed: bool,
    on_pick: EventHandler<ToolId>,
}

component!(ToolPill);

impl ToolPill {
    #[track_caller]
    pub fn new(tool: &'static Tool) -> Self {
        Self {
            key: Key::here(),
            tool,
            is_connected: false,
            is_open: false,
            is_pressed: false,
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn is_connected(mut self, is_connected: bool) -> Self {
        self.is_connected = is_connected;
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

    pub fn on_pick(mut self, on_pick: impl Fn(ToolId) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for ToolPill {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            tool,
            is_connected,
            is_open,
            is_pressed,
            on_pick,
            ..
        } = self;

        let id = tool.id;
        let name = name_of(tool);
        let look = cn([
            pill_look(),
            tone_of(is_connected),
            pressed_quiet_of(is_pressed),
            focus_ring(),
        ]);
        div().child(
            html::button()
                .look(look)
                .data(format!("tool={}", tool.slug), true)
                .aria_expanded(is_open)
                .on_click({
                    let id = id.clone();
                    move |_| on_pick.call(id)
                })
                .child(BrandTile::new().brand(id).size(BrandTileSize::Sm))
                .child(name)
                .when(is_connected, |parent| {
                    parent.child(CheckIcon::new().look(Look::new().size_3()))
                })
                .when(is_connected, |parent| {
                    parent.child(div().look(Look::new().sr_only()).child(", connected"))
                }),
        )
    }
}

pub struct ToolPills {
    key: Key,
    connected: Vec<ToolId>,
    open_id: Option<ToolId>,
    pressed: Option<&'static str>,
    on_pick: EventHandler<ToolId>,
}

component!(ToolPills);

#[allow(dead_code)]
impl ToolPills {
    #[track_caller]
    pub fn new(connected: Vec<ToolId>) -> Self {
        Self {
            key: Key::here(),
            connected,
            open_id: None,
            pressed: None,
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn open_id(mut self, open_id: ToolId) -> Self {
        self.open_id = Some(open_id);
        self
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(ToolId) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for ToolPills {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            connected,
            open_id,
            pressed,
            on_pick,
            ..
        } = self;

        div()
            .look(
                Look::new()
                    .flex()
                    .max_w(rems(48.0))
                    .flex_wrap()
                    .justify_center()
                    .gap_1p5(),
            )
            .role(Role::List)
            .aria_label("Tools to connect")
            .children(TOOLS.iter().map(|tool| {
                ToolPill::new(tool)
                    .key(tool.slug)
                    .is_connected(connected.contains(&tool.id))
                    .is_open(open_id == Some(tool.id))
                    .is_pressed(pressed == Some(tool.press))
                    .on_pick({
                        let on_pick = on_pick.clone();
                        move |event| on_pick.call(event)
                    })
            }))
    }
}
