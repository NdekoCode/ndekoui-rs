#![allow(dead_code, reason = "a project uses only some of the parts")]

use std::rc::Rc;

use gpui::{ClickEvent, Role};
use ndekoui_gpui::control::{Attributes, text_of, use_focus_handle};
use ndekoui_gpui::focus_trap::InitialFocusTarget;
use ndekoui_gpui::icons::ChevronsUpDownIcon;
use ndekoui_gpui::layer::{
    EXIT_MS, Row, Rows, Spot, float_beside, floating, typeahead_entries, use_focus_out,
    use_popup_focus, use_stage,
};
use ndekoui_gpui::look::Boxed;
use ndekoui_gpui::popup::OpenChangeReason;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::select::{
    SelectContext, SelectTrigger as SelectTriggerPrimitive, SelectValue as SelectValuePrimitive,
};
use ndekoui_gpui::typeahead::{TypeaheadOptions, use_typeahead};

pub use ndekoui_gpui::position::{Align, Side};
pub use ndekoui_gpui::select::{ItemLabel, SelectRoot as Select};

use crate::components::lib::recipes::{
    ControlSize, control_recipe, menu_item, menu_label, menu_popup, menu_separator,
};
use crate::components::ui::dropdown_menu::ChosenMark;
use crate::components::ui::popover::plain_part;

fn select_trigger() -> Look {
    let theme = theme();
    Look::new()
        .flex()
        .cursor_pointer()
        .items_center()
        .justify_between()
        .gap_2()
        .text_left()
        .when_data("popup-open", move |look| {
            look.border_color(theme.foreground.opacity(0.3))
        })
        .when_data("placeholder", move |look| {
            look.text_color(theme.muted_foreground.opacity(0.75))
        })
        .svg_look(|look| look.flex_shrink_0())
        .svg_default(|look| look.size_4())
}

ndekoui_gpui::control! {
    SelectTrigger as "select-trigger" {
        props {
            size: ControlSize = ControlSize::default(),
            disabled: bool = false,
        }
    }
}

impl RenderOnce for SelectTrigger {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let look = cn([
            control_recipe(),
            self.size.look(),
            select_trigger(),
            self.look,
        ]);
        let icon_look = Look::new().size_3p5().text_color(theme().muted_foreground);
        SelectTriggerPrimitive::new()
            .attributes(self.attributes)
            .look(look)
            .disabled(self.disabled)
            .children(self.children)
            .child(ChevronsUpDownIcon::new().look(icon_look))
    }
}

ndekoui_gpui::control! {
    SelectValue as "select-value" {
        texts { placeholder }
    }
}

impl RenderOnce for SelectValue {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let look = Look::new().flex_1().min_w_0().truncate();
        SelectValuePrimitive::new()
            .attributes(self.attributes)
            .look(cn([look, self.look]))
            .when_some(self.placeholder, SelectValuePrimitive::placeholder)
    }
}

ndekoui_gpui::control! {
    SelectContent as "select-content" {
        props {
            side: Side = Side::Bottom,
            side_offset: f64 = 6.0,
            align: Align = Align::Start,
        }
    }
}

/// At least as wide as the control the list hangs from.
pub(crate) fn as_wide_as_anchor() -> Look {
    Look::new().using(|look, vars| look.min_w(vars.px("anchor-width")))
}

impl RenderOnce for SelectContent {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = use_context::<SelectContext>(window, cx);
        let layer = context.layer;
        let rows = context.rows;
        let is_open = layer.is_open();
        let stage = use_stage(window, cx, is_open, EXIT_MS);
        let inside = use_focus_handle(window, cx);
        let choose = Callback::new(|_| InitialFocusTarget::Popup);
        use_popup_focus(window, cx, layer, &inside, Some(choose));
        use_focus_out(window, cx, layer, &inside, move || {
            layer.change(false, OpenChangeReason::FocusOut);
        });
        let mut last_rows = Vec::new();
        if stage.is_mounted {
            last_rows = rows.start_draw();
        }
        let mut typing = TypeaheadOptions::new(Callback::new(move |index: usize| {
            rows.reach(Some(index));
        }));
        typing.open = is_open;
        typing.items = typeahead_entries(&last_rows);
        typing.active = rows.active();
        typing.selected = context.chosen_row();
        let typeahead = use_typeahead(window, cx, typing);
        use_reactive_effect(window, cx, is_open, move |is_open| {
            if !is_open {
                rows.set_active(None);
                context.starts.set(true);
            }
        });
        if !stage.is_mounted {
            return floating(None);
        }
        context.start_on_choice(&last_rows, stage.is_first, window);
        context.values.set(Vec::new());
        let look = cn([menu_popup(), as_wide_as_anchor(), layer.origin(), self.look]);
        let popup = layer
            .described(self.attributes, Role::ListBox)
            .draw(look)
            .track_focus(&inside.tab_stop(false))
            .track_scroll(&rows.scroll())
            .when(is_open, |popup| {
                popup.on_mouse_down_out(move |event, _, _| layer.press_outside(event))
            })
            .on_key_down(move |event, window, cx| {
                layer.close_on_escape(event, cx);
                let is_typed = typeahead.key_down(event, window, cx);
                if is_typed {
                    return;
                }
                let is_handled = context.key_down(event);
                if is_handled {
                    cx.stop_propagation();
                }
            })
            .children(self.children);
        let popup = stage.mark(popup, is_open);
        let spot = Spot {
            side: self.side,
            side_offset: self.side_offset,
            align: self.align,
            is_modal: is_open && context.is_modal,
            ..Spot::default()
        };
        float_beside(layer, layer.anchor_bounds(), spot, popup, window)
    }
}

/// A row of a list of choices, in a select or a combobox.
pub(crate) struct Choice {
    pub rows: Rows,
    pub attributes: Attributes,
    pub look: Look,
    pub disabled: bool,
    pub label: Option<SharedString>,
    pub is_chosen: bool,
    /// Whether the press that opened the list may still be going on.
    pub is_just_open: Rc<dyn Fn() -> bool>,
    pub choose: Rc<dyn Fn()>,
}

pub(crate) fn choice_row(choice: Choice, children: Vec<AnyElement>) -> Boxed {
    let rows = choice.rows;
    let pressed = choice.choose.clone();
    let index = rows.join(Row {
        label: choice.label.clone(),
        disabled: choice.disabled,
        is_branch: false,
        press: Callback::new(move |_: ClickEvent| pressed()),
    });
    let is_active = rows.is_active(index);
    let is_enabled = !choice.disabled;
    let is_just_open = choice.is_just_open;
    let choose = choice.choose;
    let mut attributes = choice.attributes;
    attributes.set_default_role(Role::ListBoxOption);
    let spoken = attributes.label().or(choice.label);
    if let Some(spoken) = spoken {
        attributes.set_label(spoken);
    }
    attributes
        .draw(choice.look)
        .aria_selected(choice.is_chosen)
        .when(is_active, |row| row.aria_active_descendant())
        .data("highlighted", is_active)
        .data("selected", choice.is_chosen)
        .data("disabled", choice.disabled)
        .children(children)
        .child(ChosenMark::new(choice.is_chosen))
        .child(rows.probe(index))
        .when(is_enabled, |row| {
            row.on_mouse_move(move |_, _, _| rows.set_active(Some(index)))
                .on_mouse_up(MouseButton::Left, move |_, _, _| {
                    if is_just_open() {
                        return;
                    }
                    choose();
                })
        })
}

ndekoui_gpui::control! {
    SelectItem as "select-item" {
        props { disabled: bool = false }
        texts { value, label }
    }
}

impl RenderOnce for SelectItem {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = use_context::<SelectContext>(window, cx);
        let value = self.value.map(String::from).unwrap_or_default();
        let is_chosen = context.value.get().as_ref() == Some(&value);
        let label = self.label.or_else(|| text_of(&mut self.children));
        context.values.write().push(value.clone());
        let choice = Choice {
            rows: context.rows,
            attributes: self.attributes,
            look: cn([menu_item(), Look::new().pr_8(), self.look]),
            disabled: self.disabled,
            label,
            is_chosen,
            is_just_open: Rc::new(move || context.is_just_open()),
            choose: Rc::new(move || context.choose(&value)),
        };
        let text = Look::new()
            .flex()
            .min_w_0()
            .flex_1()
            .items_center()
            .gap_2p5()
            .truncate();
        let text = div().look(text).children(self.children);
        choice_row(choice, vec![text.into_any_element()])
    }
}

ndekoui_gpui::control! { SelectGroup as "select-group" {} }

impl RenderOnce for SelectGroup {
    fn render(mut self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        self.attributes.set_default_role(Role::Group);
        let column = Look::new().flex().flex_col();
        let look = cn([column, self.look]);
        self.attributes.draw(look).children(self.children)
    }
}

plain_part!(SelectLabel as "select-label", menu_label());

plain_part!(SelectSeparator as "select-separator", menu_separator().flex_shrink_0());
