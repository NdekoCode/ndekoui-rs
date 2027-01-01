#![allow(dead_code, reason = "a project uses only some of the parts")]

use gpui::{ClickEvent, Empty, Role};
use ndekoui_gpui::control;
use ndekoui_gpui::control::{Attributes, use_held};
use ndekoui_gpui::icons::ChevronRightIcon;
use ndekoui_gpui::layer::{Spot, anchor_probe, parts, use_anchor, use_stage};
use ndekoui_gpui::look::Boxed;
use ndekoui_gpui::menu::{
    Content, Edge, Item, MenuCheckboxItem, MenuRoot, MenuTrigger, follow_pointer, menu_content,
    menu_row, toggled, use_menu, use_menu_root,
};
use ndekoui_gpui::popup::OpenChangeReason;
use ndekoui_gpui::prelude::*;

pub use ndekoui_gpui::position::{Align, Side};

use crate::components::lib::recipes::{
    menu_item, menu_item_destructive, menu_label, menu_popup, menu_separator, menu_shortcut,
};
use crate::components::ui::popover::plain_part;
use crate::components::ui::selected_mark::SelectedMark;

const MARK_MS: u64 = 150;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DropdownMenuItemVariant {
    #[default]
    Default,
    Destructive,
}

control! {
    DropdownMenu as "dropdown-menu" {
        props {
            default_open: bool = false,
            modal: bool = true,
            disabled: bool = false,
        }
        options { open: bool }
        events { on_open_change(bool) }
    }
}

impl RenderOnce for DropdownMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let menu = use_menu_root(
            window,
            cx,
            MenuRoot {
                open: self.open,
                default_open: self.default_open,
                on_open_change: self.on_open_change,
                is_modal: self.modal,
                is_disabled: self.disabled,
                parent: None,
            },
        );
        provide(menu.layer, provide(menu, parts(self.children)))
    }
}

control! {
    DropdownMenuTrigger as "dropdown-menu-trigger" {
        props { disabled: bool = false }
        events { on_click(ClickEvent) }
    }
}

impl RenderOnce for DropdownMenuTrigger {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        MenuTrigger::new()
            .attributes(self.attributes)
            .look(self.look)
            .disabled(self.disabled)
            .when_some(self.on_click, |trigger, on_click| {
                trigger.on_click(move |event| on_click.call(event))
            })
            .children(self.children)
    }
}

control! {
    DropdownMenuContent as "dropdown-menu-content" {
        props {
            side: Side = Side::Bottom,
            side_offset: f64 = 6.0,
            align: Align = Align::Start,
            align_offset: f64 = 0.0,
        }
    }
}

impl RenderOnce for DropdownMenuContent {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let menu = use_menu(window, cx);
        let is_open = menu.layer.is_open();
        let content = Content {
            menu,
            look: cn([menu_popup(), self.look]),
            spot: Spot {
                side: self.side,
                side_offset: self.side_offset,
                align: self.align,
                align_offset: self.align_offset,
                is_modal: is_open && menu.is_modal,
                takes_pointer: true,
            },
            attributes: self.attributes,
            children: self.children,
        };
        menu_content(window, cx, content)
    }
}

/// The rows of a group, one under the other.
fn group_box(mut attributes: Attributes, look: Look, children: Vec<AnyElement>) -> Boxed {
    attributes.set_default_role(Role::Group);
    let column = Look::new().flex().flex_col();
    attributes.draw(cn([column, look])).children(children)
}

control! { DropdownMenuGroup as "dropdown-menu-group" {} }

impl RenderOnce for DropdownMenuGroup {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        group_box(self.attributes, self.look, self.children)
    }
}

fn inset_look(is_inset: bool) -> Look {
    if is_inset {
        return Look::new().pl_8();
    }
    Look::new()
}

control! {
    DropdownMenuLabel as "dropdown-menu-label" {
        props { inset: bool = false }
    }
}

impl RenderOnce for DropdownMenuLabel {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let look = cn([menu_label(), inset_look(self.inset), self.look]);
        self.attributes.draw(look).children(self.children)
    }
}

plain_part!(DropdownMenuGroupLabel as "dropdown-menu-group-label", menu_label());

control! {
    DropdownMenuItem as "dropdown-menu-item" {
        props {
            inset: bool = false,
            variant: DropdownMenuItemVariant = DropdownMenuItemVariant::Default,
            disabled: bool = false,
            close_on_click: bool = true,
        }
        texts { label }
        events { on_click(ClickEvent) }
    }
}

fn variant_look(variant: DropdownMenuItemVariant) -> Look {
    match variant {
        DropdownMenuItemVariant::Default => Look::new(),
        DropdownMenuItemVariant::Destructive => menu_item_destructive(),
    }
}

impl RenderOnce for DropdownMenuItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let menu = use_menu(window, cx);
        let on_click = self.on_click;
        let look = cn([
            menu_item(),
            variant_look(self.variant),
            inset_look(self.inset),
            self.look,
        ]);
        let item = Item {
            menu,
            attributes: self.attributes,
            role: Role::MenuItem,
            look,
            disabled: self.disabled,
            label: self.label,
            closes: self.close_on_click,
            is_branch: false,
            press: Callback::new(move |event| {
                if let Some(on_click) = &on_click {
                    on_click.call(event);
                }
            }),
        };
        menu_row(item, self.children)
    }
}

fn item_indicator() -> Look {
    Look::new()
        .absolute()
        .right_1p5()
        .top_0()
        .bottom_0()
        .flex()
        .items_center()
        .transition(Moves::OPACITY | Moves::MOVE, MARK_MS, Curve::OutStrong)
        .starting(|look| look.scale(0.75).opacity(0.0))
        .ending(|look| look.scale(0.75).opacity(0.0))
}

/// The mark at the end of a chosen row, which comes and goes.
pub(crate) struct ChosenMark {
    key: Key,
    is_chosen: bool,
}

component!(ChosenMark);

impl ChosenMark {
    #[track_caller]
    pub(crate) fn new(is_chosen: bool) -> Self {
        Self {
            key: Key::here(),
            is_chosen,
        }
    }
}

impl RenderOnce for ChosenMark {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let stage = use_stage(window, cx, self.is_chosen, MARK_MS);
        if !stage.is_mounted {
            return Empty.into_any_element();
        }
        let mark = div().look(item_indicator()).child(SelectedMark::new());
        stage.mark(mark, self.is_chosen).into_any_element()
    }
}

fn checkable_look(look: Look) -> Look {
    cn([menu_item(), Look::new().pr_8(), look])
}

control! {
    DropdownMenuCheckboxItem as "dropdown-menu-checkbox-item" {
        props {
            default_checked: bool = false,
            disabled: bool = false,
            close_on_click: bool = false,
        }
        options { checked: bool }
        texts { label }
        events {
            on_checked_change(bool),
            on_click(ClickEvent),
        }
    }
}

impl RenderOnce for DropdownMenuCheckboxItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let default_checked = self.default_checked;
        let checked = use_held(
            window,
            cx,
            self.checked,
            || default_checked,
            self.on_checked_change,
        );
        let is_checked = checked.get();
        MenuCheckboxItem::new()
            .attributes(self.attributes)
            .look(checkable_look(self.look))
            .disabled(self.disabled)
            .close_on_click(self.close_on_click)
            .checked(is_checked)
            .on_checked_change(move |next| checked.change(next))
            .when_some(self.label, MenuCheckboxItem::label)
            .when_some(self.on_click, |item, on_click| {
                item.on_click(move |event| on_click.call(event))
            })
            .children(self.children)
            .child(ChosenMark::new(is_checked))
    }
}

#[derive(Clone, Copy)]
struct RadioChoice {
    given: CopyValue<Option<String>>,
    own: Signal<Option<String>>,
    on_change: CopyValue<Option<Callback<String>>>,
}

impl RadioChoice {
    fn is_chosen(&self, value: &str) -> bool {
        let given = self.given.get();
        let chosen = given.or_else(|| self.own.get());
        chosen.as_deref() == Some(value)
    }

    fn choose(&self, value: String) {
        self.own.set(Some(value.clone()));
        let on_change = self.on_change.get();
        if let Some(on_change) = on_change {
            on_change.call(value);
        }
    }
}

control! {
    DropdownMenuRadioGroup as "dropdown-menu-radio-group" {
        texts { value, default_value }
        events { on_value_change(String) }
    }
}

impl RenderOnce for DropdownMenuRadioGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let given = self.value.map(String::from);
        let default_value = self.default_value.map(String::from);
        let choice = RadioChoice {
            given: use_hook(window, cx, || CopyValue::new(None)),
            own: use_signal(window, cx, || default_value),
            on_change: use_hook(window, cx, || CopyValue::new(None)),
        };
        choice.given.set(given);
        choice.on_change.set(self.on_value_change);
        let group = group_box(self.attributes, self.look, self.children);
        provide(choice, group)
    }
}

control! {
    DropdownMenuRadioItem as "dropdown-menu-radio-item" {
        props {
            disabled: bool = false,
            close_on_click: bool = false,
        }
        texts { value, label }
    }
}

impl RenderOnce for DropdownMenuRadioItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let menu = use_menu(window, cx);
        let choice = use_context::<RadioChoice>(window, cx);
        let value = self.value.map(String::from).unwrap_or_default();
        let is_chosen = choice.is_chosen(&value);
        let item = Item {
            menu,
            attributes: self.attributes,
            role: Role::MenuItemRadio,
            look: checkable_look(self.look),
            disabled: self.disabled,
            label: self.label,
            closes: self.close_on_click,
            is_branch: false,
            press: Callback::new(move |_| choice.choose(value.clone())),
        };
        menu_row(item, self.children)
            .aria_toggled(toggled(is_chosen))
            .child(ChosenMark::new(is_chosen))
    }
}

plain_part!(DropdownMenuSeparator as "dropdown-menu-separator", menu_separator().flex_shrink_0());

plain_part!(DropdownMenuShortcut as "dropdown-menu-shortcut", menu_shortcut());

control! {
    DropdownMenuSub as "dropdown-menu-sub" {
        props { default_open: bool = false }
        options { open: bool }
        events { on_open_change(bool) }
    }
}

impl RenderOnce for DropdownMenuSub {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let parent = use_menu(window, cx);
        let menu = use_menu_root(
            window,
            cx,
            MenuRoot {
                open: self.open,
                default_open: self.default_open,
                on_open_change: self.on_open_change,
                is_modal: false,
                is_disabled: false,
                parent: Some(parent),
            },
        );
        provide(menu.layer, provide(menu, parts(self.children)))
    }
}

fn sub_trigger() -> Look {
    let color = theme().foreground.opacity(0.05);
    Look::new().when_data("popup-open", move |look| look.bg(color))
}

control! {
    DropdownMenuSubTrigger as "dropdown-menu-sub-trigger" {
        props {
            inset: bool = false,
            disabled: bool = false,
        }
        texts { label }
    }
}

impl RenderOnce for DropdownMenuSubTrigger {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let menu = use_menu(window, cx);
        let parent = menu.parent.get();
        let parent = parent.expect("a sub-menu trigger is drawn inside DropdownMenuSub");
        let anchor = use_anchor(window, cx, menu.layer);
        let is_open = menu.layer.is_open();
        let is_enabled = !self.disabled;
        let look = cn([
            menu_item(),
            sub_trigger(),
            inset_look(self.inset),
            self.look,
        ]);
        let item = Item {
            menu: parent,
            attributes: self.attributes,
            role: Role::MenuItem,
            look,
            disabled: self.disabled,
            label: self.label,
            closes: false,
            is_branch: true,
            press: Callback::new(move |event: ClickEvent| {
                let edge = event.is_keyboard().then_some(Edge::First);
                menu.open(edge, OpenChangeReason::TriggerPress);
            }),
        };
        let chevron = ChevronRightIcon::new().look(Look::new().ml_auto().size_3p5());
        let row = menu_row(item, self.children)
            .data("popup-open", is_open)
            .aria_expanded(is_open)
            .child(chevron)
            .child(anchor_probe(anchor));
        menu.trigger_row.set(parent.rows.last_index());
        if !is_enabled {
            return row;
        }
        follow_pointer(row, menu, parent)
    }
}

control! {
    DropdownMenuSubContent as "dropdown-menu-sub-content" {
        props {
            side_offset: f64 = 2.0,
            align_offset: f64 = -4.0,
        }
    }
}

impl RenderOnce for DropdownMenuSubContent {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let menu = use_menu(window, cx);
        let content = Content {
            menu,
            look: cn([menu_popup(), Look::new().min_w_40(), self.look]),
            spot: Spot {
                side: Side::Right,
                side_offset: self.side_offset,
                align: Align::Start,
                align_offset: self.align_offset,
                is_modal: false,
                takes_pointer: true,
            },
            attributes: self.attributes,
            children: self.children,
        };
        menu_content(window, cx, content)
    }
}
