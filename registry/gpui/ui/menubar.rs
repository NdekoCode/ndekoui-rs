#![allow(
    dead_code,
    unused_imports,
    reason = "a project uses only some of the parts"
)]

use gpui::{FocusHandle, KeyDownEvent, Role};
use ndekoui_gpui::control::{self, Attributes, use_focus_handle};
use ndekoui_gpui::layer::{BareButton, Spot, anchor_probe, button_with_focus, parts, use_anchor};
use ndekoui_gpui::menu::{Content, Edge, Menu, MenuRoot, menu_content, opens_menu, use_menu_root};
use ndekoui_gpui::popup::OpenChangeReason;
use ndekoui_gpui::prelude::*;

use crate::components::lib::recipes::menu_popup;
use crate::components::ui::dropdown_menu::{Align, Side};
pub use crate::components::ui::dropdown_menu::{
    DropdownMenuCheckboxItem as MenubarCheckboxItem, DropdownMenuGroup as MenubarGroup,
    DropdownMenuGroupLabel as MenubarGroupLabel, DropdownMenuItem as MenubarItem,
    DropdownMenuItemVariant as MenubarItemVariant, DropdownMenuLabel as MenubarLabel,
    DropdownMenuRadioGroup as MenubarRadioGroup, DropdownMenuRadioItem as MenubarRadioItem,
    DropdownMenuSeparator as MenubarSeparator, DropdownMenuShortcut as MenubarShortcut,
    DropdownMenuSub as MenubarSub, DropdownMenuSubContent as MenubarSubContent,
    DropdownMenuSubTrigger as MenubarSubTrigger,
};

const SIDE_OFFSET: f64 = 6.0;

fn bar() -> Look {
    let theme = theme();
    Look::new()
        .flex()
        .max_w_full()
        .items_center()
        .gap_0p5()
        .overflow_x_scroll()
        .rounded(theme.radius_lg)
        .bg(theme.card)
        .p_0p5()
        .ring(theme.hairline, theme.border)
}

fn trigger() -> Look {
    let theme = theme();
    let lit = theme.foreground.opacity(0.05);
    let open = theme.foreground.opacity(0.08);
    let ring = theme.ring.opacity(0.25);
    Look::new()
        .flex()
        .h_7()
        .flex_shrink_0()
        .cursor_default()
        .items_center()
        .rounded(theme.radius_md)
        .px_2p5()
        .text_size(px(13.0))
        .whitespace_nowrap()
        .text_color(theme.foreground)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(move |look| look.bg(lit))
        .when_data("popup-open", move |look| look.bg(open))
        .focus_visible(move |look| look.ring(px(3.0), ring))
        .disabled(|look| look.pointer_events_none().opacity(0.5))
}

fn step_of_key(event: &KeyDownEvent) -> Option<isize> {
    match event.keystroke.key.as_str() {
        "left" => Some(-1),
        "right" => Some(1),
        _ => None,
    }
}

#[derive(Clone)]
struct Entry {
    value: SharedString,
    menu: Menu,
    trigger: FocusHandle,
    is_disabled: bool,
}

#[derive(Clone, Copy)]
struct MenubarState {
    open: Signal<Option<SharedString>>,
    entries: CopyValue<Vec<Entry>>,
}

impl MenubarState {
    fn list(&self, entry: Entry) {
        let mut entries = self.entries.write();
        let known = entries.iter_mut().find(|kept| kept.value == entry.value);
        match known {
            Some(known) => *known = entry,
            None => entries.push(entry),
        }
    }

    fn forget(&self, value: &SharedString) {
        let Ok(mut entries) = self.entries.try_write() else {
            return;
        };
        entries.retain(|entry| entry.value != *value);
    }

    fn is_open(&self, value: &SharedString) -> bool {
        let open = self.open.get();
        open.as_ref() == Some(value)
    }

    fn change(&self, value: &SharedString, is_open: bool) {
        if is_open {
            self.open.set(Some(value.clone()));
            return;
        }
        let is_still_own = self.open.peek().as_ref() == Some(value);
        if is_still_own {
            self.open.set(None);
        }
    }

    fn neighbour(&self, value: &SharedString, step: isize) -> Option<Entry> {
        let entries = self.entries.get();
        let place = entries.iter().position(|entry| entry.value == *value)?;
        let count = entries.len() as isize;
        let mut index = place as isize;
        for _ in 1..count {
            index = (index + step).rem_euclid(count);
            let entry = &entries[index as usize];
            if !entry.is_disabled {
                return Some(entry.clone());
            }
        }
        None
    }

    /// Goes to the next menu, which opens when one is open. The focus goes to its trigger first,
    /// where it comes back once the menu is closed.
    fn step(&self, value: &SharedString, step: isize) {
        let Some(next) = self.neighbour(value, step) else {
            return;
        };
        let is_showing = self.open.peek().is_some();
        control::focus(&next.trigger);
        if is_showing {
            next.menu
                .open(Some(Edge::First), OpenChangeReason::ListNavigation);
        }
    }

    /// Once a menu is open, the pointer opens the others as it goes along the bar.
    fn slide_to(&self, value: &SharedString) {
        let open = self.open.peek().clone();
        let is_other_open = open.is_some_and(|open| open != *value);
        if !is_other_open {
            return;
        }
        let entries = self.entries.get();
        let entry = entries.iter().find(|entry| entry.value == *value);
        let Some(entry) = entry.filter(|entry| !entry.is_disabled) else {
            return;
        };
        control::focus(&entry.trigger);
        entry.menu.open(None, OpenChangeReason::TriggerPress);
    }
}

ndekoui_gpui::control! {
    Menubar as "menubar" {
        texts { label }
    }
}

impl RenderOnce for Menubar {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = MenubarState {
            open: use_signal(window, cx, || None),
            entries: use_hook(window, cx, || CopyValue::new(Vec::new())),
        };
        self.attributes.set_default_role(Role::MenuBar);
        self.attributes.set_default_label(self.label);
        let bar = self
            .attributes
            .draw(cn([bar(), self.look]))
            .children(self.children);
        // The row keeps the bar as wide as its menus.
        let row = Look::new().flex().max_w_full();
        provide(state, div().look(row).child(bar))
    }
}

ndekoui_gpui::control! {
    MenubarMenu as "menubar-menu" {
        props { disabled: bool = false }
        texts { value, label }
    }
}

impl RenderOnce for MenubarMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = use_context::<MenubarState>(window, cx);
        let value = self.value.unwrap_or_default();
        let is_disabled = self.disabled;
        let is_open = state.is_open(&value);
        let changed = value.clone();
        let menu = use_menu_root(
            window,
            cx,
            MenuRoot {
                open: Some(is_open),
                default_open: false,
                on_open_change: Some(Callback::new(move |next| state.change(&changed, next))),
                is_modal: false,
                is_disabled,
                parent: None,
            },
        );
        let stepped = value.clone();
        let step_aside = Callback::new(move |step| state.step(&stepped, step));
        menu.step_aside.set(Some(step_aside));
        let focus = use_focus_handle(window, cx);
        state.list(Entry {
            value: value.clone(),
            menu,
            trigger: focus.clone(),
            is_disabled,
        });
        let gone = value.clone();
        use_drop(window, cx, move || state.forget(&gone));
        let anchor = use_anchor(window, cx, menu.layer);
        let mut attributes = Attributes::new("trigger");
        attributes.set_role(Role::MenuItem);
        let button = BareButton {
            attributes,
            look: trigger(),
            disabled: is_disabled,
            focusable_when_disabled: false,
        };
        let button = button_with_focus(window, cx, button, &focus, |_, _, _| {});
        let pressed = value.clone();
        let button = opens_menu(button, menu, is_disabled)
            .on_key_down(move |event, _, cx| {
                let Some(step) = step_of_key(event) else {
                    return;
                };
                cx.stop_propagation();
                state.step(&pressed, step);
            })
            .children(self.label)
            .child(anchor_probe(anchor));
        let item = div()
            .id("item")
            .look(Look::new().flex().flex_shrink_0())
            .on_hover(move |is_over, _, _| {
                if *is_over {
                    state.slide_to(&value);
                }
            })
            .child(button);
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
        let whole = parts(vec![item.into_any_element(), floating.into_any_element()]);
        provide(menu.layer, provide(menu, whole))
    }
}
