#![allow(
    dead_code,
    unused_imports,
    reason = "a project uses only some of the parts"
)]

use gpui::{Bounds, KeyDownEvent, LongPressEvent, Pixels, Point, TouchPhase, canvas, size};
use ndekoui_gpui::layer::{Anchor, Spot, parts};
use ndekoui_gpui::menu::{Content, Edge, Menu, MenuRoot, menu_content, use_menu_root};
use ndekoui_gpui::popup::OpenChangeReason;
use ndekoui_gpui::prelude::*;

use crate::components::lib::recipes::menu_popup;
use crate::components::ui::dropdown_menu::{Align, Side};
pub use crate::components::ui::dropdown_menu::{
    DropdownMenuCheckboxItem as ContextMenuCheckboxItem, DropdownMenuGroup as ContextMenuGroup,
    DropdownMenuGroupLabel as ContextMenuGroupLabel, DropdownMenuItem as ContextMenuItem,
    DropdownMenuItemVariant as ContextMenuItemVariant, DropdownMenuLabel as ContextMenuLabel,
    DropdownMenuRadioGroup as ContextMenuRadioGroup, DropdownMenuRadioItem as ContextMenuRadioItem,
    DropdownMenuSeparator as ContextMenuSeparator, DropdownMenuShortcut as ContextMenuShortcut,
    DropdownMenuSub as ContextMenuSub, DropdownMenuSubContent as ContextMenuSubContent,
    DropdownMenuSubTrigger as ContextMenuSubTrigger,
};

const SIDE_OFFSET: f64 = 2.0;

#[derive(Clone, Copy)]
struct ContextMenuState {
    menu: Menu,
    /// The point that was pressed, which the menu hangs from.
    place: Anchor,
    area: CopyValue<Bounds<Pixels>>,
}

impl ContextMenuState {
    fn open_at(&self, place: Point<Pixels>, edge: Option<Edge>) {
        let menu = self.menu;
        menu.layer.close_inner(OpenChangeReason::None);
        menu.rows.set_active(None);
        let point = Bounds::new(place, size(px(1.0), px(1.0)));
        self.place.set(point);
        menu.open(edge, OpenChangeReason::TriggerPress);
    }

    /// The keys open the menu at the top of the area.
    fn open_from_keys(&self) {
        let area = self.area.get();
        self.open_at(area.origin, Some(Edge::First));
    }
}

ndekoui_gpui::control! {
    ContextMenu as "context-menu" {
        events { on_open_change(bool) }
    }
}

impl RenderOnce for ContextMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let menu = use_menu_root(
            window,
            cx,
            MenuRoot {
                open: None,
                default_open: false,
                on_open_change: self.on_open_change,
                is_modal: false,
                is_disabled: false,
                parent: None,
            },
        );
        let state = ContextMenuState {
            menu,
            place: use_signal(window, cx, Bounds::default),
            area: use_hook(window, cx, || CopyValue::new(Bounds::default())),
        };
        menu.layer.hang_from(state.place);
        provide(state, parts(self.children))
    }
}

ndekoui_gpui::control! {
    ContextMenuTrigger as "context-menu-trigger" {
        props { disabled: bool = false }
    }
}

fn is_menu_key(event: &KeyDownEvent) -> bool {
    let key = event.keystroke.key.as_str();
    let is_shift_f10 = key == "f10" && event.keystroke.modifiers.shift;
    let is_menu = key == "menu";
    is_shift_f10 || is_menu
}

/// Follows the box of the area, and opens the menu when a finger stays on it.
fn touch_probe(state: ContextMenuState, is_enabled: bool) -> impl IntoElement {
    canvas(
        move |bounds, _, _| state.area.set(bounds),
        move |bounds, (), window, _| {
            if !is_enabled {
                return;
            }
            window.on_mouse_event(move |event: &LongPressEvent, phase, window, cx| {
                let is_start = phase.bubble() && event.phase == TouchPhase::Started;
                let is_here = bounds.contains(&event.position);
                if !is_start || !is_here {
                    return;
                }
                window.prevent_default();
                cx.stop_propagation();
                state.open_at(event.position, None);
            });
        },
    )
    .absolute()
    .inset(px(0.0))
}

impl RenderOnce for ContextMenuTrigger {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = use_context::<ContextMenuState>(window, cx);
        let is_open = state.menu.layer.is_open();
        let is_enabled = !self.disabled;
        let area = Look::new().relative();
        self.attributes
            .draw(cn([area, self.look]))
            .data("popup-open", is_open)
            .when(is_enabled, |area| {
                area.on_mouse_down(MouseButton::Right, move |event, _, cx| {
                    cx.stop_propagation();
                    state.open_at(event.position, None);
                })
                .on_key_down(move |event, _, cx| {
                    if !is_menu_key(event) {
                        return;
                    }
                    cx.stop_propagation();
                    state.open_from_keys();
                })
            })
            .children(self.children)
            .child(touch_probe(state, is_enabled))
    }
}

ndekoui_gpui::control! {
    ContextMenuContent as "context-menu-content" {
        texts { label }
    }
}

impl RenderOnce for ContextMenuContent {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = use_context::<ContextMenuState>(window, cx);
        let menu = state.menu;
        let default_label = SharedString::from("Context menu");
        let label = self.label.unwrap_or(default_label);
        self.attributes.set_default_label(Some(label));
        let content = Content {
            menu,
            look: cn([menu_popup(), self.look]),
            spot: Spot {
                side: Side::Bottom,
                side_offset: SIDE_OFFSET,
                align: Align::Start,
                align_offset: 0.0,
                is_modal: false,
                takes_pointer: true,
            },
            attributes: self.attributes,
            children: self.children,
        };
        let floating = menu_content(window, cx, content);
        provide(menu.layer, provide(menu, floating))
    }
}
