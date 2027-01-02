#![allow(dead_code, reason = "a project uses only some of the parts")]

use gpui::{Pixels, Role};
use ndekoui_gpui::control;
use ndekoui_gpui::control::use_focus_handle;
use ndekoui_gpui::icons::XIcon;
use ndekoui_gpui::layer::{floating, use_popup_focus, use_stage};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dialog::{
    Dialog, DialogClose, DialogTrigger, Modal, dialog_description, dialog_shadow, float_modal,
    use_dialog,
};
use crate::components::ui::popover::plain_part;

const EXIT_MS: u64 = 200;

/// The gap between the sheet and the window, crossed too when the sheet comes and goes.
const GAP: Pixels = px(16.0);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SheetSide {
    #[default]
    Right,
    Left,
    Top,
    Bottom,
}

impl SheetSide {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Right => "right",
            Self::Left => "left",
            Self::Top => "top",
            Self::Bottom => "bottom",
        }
    }

    fn data(self) -> &'static str {
        match self {
            Self::Right => "side=right",
            Self::Left => "side=left",
            Self::Top => "side=top",
            Self::Bottom => "side=bottom",
        }
    }

    fn place(self) -> Look {
        let look = Look::new();
        let upright = Look::new()
            .top_2()
            .bottom_2()
            .w_calc(1.0, -GAP)
            .max_w(rems(24.0));
        let flat = Look::new().left_2().right_2().max_h(vh(90.0));
        match self {
            Self::Right => cn([upright, look.right_2()]),
            Self::Left => cn([upright, look.left_2()]),
            Self::Top => cn([flat, look.top_2()]),
            Self::Bottom => cn([flat, look.bottom_2()]),
        }
    }

    /// Out of the window, on its own side.
    fn away(self, look: Look) -> Look {
        match self {
            Self::Right => look.translate_x_calc(1.0, GAP),
            Self::Left => look.translate_x_calc(-1.0, -GAP),
            Self::Top => look.translate_y_calc(-1.0, -GAP),
            Self::Bottom => look.translate_y_calc(1.0, GAP),
        }
    }

    fn look(self) -> Look {
        self.place()
            .starting(move |look| self.away(look))
            .ending(move |look| self.away(look).transition_duration(EXIT_MS))
    }
}

pub type Sheet = Dialog;

pub type SheetTrigger = DialogTrigger;

pub type SheetClose = DialogClose;

fn sheet_popup() -> Look {
    let theme = theme();
    Look::new()
        .absolute()
        .flex()
        .flex_col()
        .gap_4()
        .overflow_y_scroll()
        .rounded(theme.radius_2xl)
        .bg(theme.card)
        .p_6()
        .text_color(theme.card_foreground)
        .ring(theme.hairline, theme.border)
        .shadow_css(&dialog_shadow())
        .transition(Moves::MOVE | Moves::OPACITY, 300, Curve::Drawer)
}

fn close_button() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .absolute()
        .top_3()
        .right_3()
}

control! {
    SheetContent as "sheet-content" {
        props {
            side: SheetSide = SheetSide::default(),
            show_close_button: bool = true,
        }
        texts { close_label }
    }
}

impl RenderOnce for SheetContent {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = use_dialog(window, cx);
        let layer = context.layer;
        let stage = use_stage(window, cx, layer.is_open(), EXIT_MS);
        let inside = use_focus_handle(window, cx);
        use_popup_focus(window, cx, layer, &inside, None);
        if !stage.is_mounted {
            return floating(None);
        }
        let close_look = cn([
            button_variants(ButtonVariant::Ghost, ButtonSize::IconSm),
            close_button(),
        ]);
        let close_label = self.close_label.unwrap_or_else(|| "Close".into());
        let close = DialogClose::new()
            .look(close_look)
            .aria_label(close_label)
            .child(XIcon::new());
        let look = cn([sheet_popup(), self.side.look(), self.look]);
        let popup = context
            .popup(self.attributes, look)
            .occlude()
            .data(self.side.data(), true)
            .children(self.children)
            .when(self.show_close_button, |popup| popup.child(close));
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

plain_part!(SheetHeader as "sheet-header", Look::new().flex().flex_col().gap_1p5().pr_8());

plain_part!(SheetFooter as "sheet-footer", Look::new().mt_auto().flex().flex_col().gap_2());

fn sheet_title() -> Look {
    Look::new()
        .text_size(rems(1.125))
        .line_height(relative(1.25))
        .font_weight(FontWeight::SEMIBOLD)
}

control! { SheetTitle as "sheet-title" {} }

impl RenderOnce for SheetTitle {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let layer = use_dialog(window, cx).layer;
        layer.name_from(&mut self.children);
        let look = cn([sheet_title(), self.look]);
        self.attributes.set_default_role(Role::Heading);
        self.attributes.draw(look).children(self.children)
    }
}

control! { SheetDescription as "sheet-description" {} }

impl RenderOnce for SheetDescription {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let layer = use_dialog(window, cx).layer;
        layer.describe_from(&mut self.children);
        let look = cn([dialog_description(), self.look]);
        self.attributes.draw(look).children(self.children)
    }
}
