#![allow(dead_code, reason = "a project uses only some of the parts")]

use gpui::{ClickEvent, Role};
use ndekoui_gpui::control;
use ndekoui_gpui::control::use_focus_handle;
use ndekoui_gpui::layer::{floating, use_popup_focus, use_stage};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dialog::{
    DialogClose, DialogRoot, DialogTrigger, EXIT_MS, Modal, dialog_card, dialog_description,
    dialog_footer, dialog_root, dialog_title, float_modal, use_dialog,
};
use crate::components::ui::popover::plain_part;

control! {
    AlertDialog as "alert-dialog" {
        props { default_open: bool = false }
        options { open: bool }
        events { on_open_change(bool) }
    }
}

impl RenderOnce for AlertDialog {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let root = DialogRoot {
            open: self.open,
            default_open: self.default_open,
            on_open_change: self.on_open_change,
            is_alert: true,
            children: self.children,
        };
        dialog_root(window, cx, root)
    }
}

pub type AlertDialogTrigger = DialogTrigger;

fn alert_popup() -> Look {
    Look::new().flex().max_w(rems(28.0)).flex_col().gap_4()
}

control! { AlertDialogContent as "alert-dialog-content" {} }

impl RenderOnce for AlertDialogContent {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = use_dialog(window, cx);
        let layer = context.layer;
        let stage = use_stage(window, cx, layer.is_open(), EXIT_MS);
        let inside = use_focus_handle(window, cx);
        use_popup_focus(window, cx, layer, &inside, None);
        if !stage.is_mounted {
            return floating(None);
        }
        let look = cn([dialog_card(), alert_popup(), self.look]);
        let popup = context
            .popup(self.attributes, look)
            .occlude()
            .children(self.children);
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

plain_part!(AlertDialogHeader as "alert-dialog-header", Look::new().flex().flex_col().gap_1p5());

plain_part!(AlertDialogFooter as "alert-dialog-footer", dialog_footer());

control! { AlertDialogTitle as "alert-dialog-title" {} }

impl RenderOnce for AlertDialogTitle {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let layer = use_dialog(window, cx).layer;
        layer.name_from(&mut self.children);
        let look = cn([dialog_title(), self.look]);
        self.attributes.set_default_role(Role::Heading);
        self.attributes.draw(look).children(self.children)
    }
}

control! { AlertDialogDescription as "alert-dialog-description" {} }

impl RenderOnce for AlertDialogDescription {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let layer = use_dialog(window, cx).layer;
        layer.describe_from(&mut self.children);
        let look = cn([dialog_description(), self.look]);
        self.attributes.draw(look).children(self.children)
    }
}

/// A button of the footer. It closes the dialog after the handler of the caller.
struct Answer {
    look: Look,
    disabled: bool,
    on_click: Option<Callback<ClickEvent>>,
    children: Vec<AnyElement>,
}

impl Answer {
    fn draw(self) -> DialogClose {
        DialogClose::new()
            .look(self.look)
            .disabled(self.disabled)
            .on_click(move |event| {
                if let Some(on_click) = &self.on_click {
                    on_click.call(event);
                }
            })
            .children(self.children)
    }
}

control! {
    AlertDialogAction as "alert-dialog-action" {
        props {
            variant: ButtonVariant = ButtonVariant::default(),
            size: ButtonSize = ButtonSize::Lg,
            disabled: bool = false,
        }
        events { on_click(ClickEvent) }
    }
}

impl RenderOnce for AlertDialogAction {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let answer = Answer {
            look: cn([button_variants(self.variant, self.size), self.look]),
            disabled: self.disabled,
            on_click: self.on_click,
            children: self.children,
        };
        answer.draw()
    }
}

control! {
    AlertDialogCancel as "alert-dialog-cancel" {
        props {
            variant: ButtonVariant = ButtonVariant::Outline,
            size: ButtonSize = ButtonSize::Lg,
            disabled: bool = false,
        }
        events { on_click(ClickEvent) }
    }
}

impl RenderOnce for AlertDialogCancel {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let answer = Answer {
            look: cn([button_variants(self.variant, self.size), self.look]),
            disabled: self.disabled,
            on_click: self.on_click,
            children: self.children,
        };
        answer.draw()
    }
}
