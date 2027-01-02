use ndekoui_gpui::prelude::*;

use crate::components::ui::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
};
use crate::components::ui::button::ButtonVariant;

pub struct Confirm {
    key: Key,
    is_open: bool,
    title: String,
    text: String,
    action: String,
    cancel: String,
    on_close: EventHandler<()>,
    on_confirm: EventHandler<()>,
}

component!(Confirm);
ndekoui_gpui::default_new!(Confirm);

#[allow(dead_code)]
impl Confirm {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_open: false,
            title: String::new(),
            text: String::new(),
            action: String::new(),
            cancel: "Cancel".to_string(),
            on_close: Callback::new(|_| {}),
            on_confirm: Callback::new(|_| {}),
        }
    }

    pub fn is_open(mut self, is_open: bool) -> Self {
        self.is_open = is_open;
        self
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }

    pub fn action(mut self, action: impl Into<String>) -> Self {
        self.action = action.into();
        self
    }

    pub fn cancel(mut self, cancel: impl Into<String>) -> Self {
        self.cancel = cancel.into();
        self
    }

    pub fn on_close(mut self, on_close: impl Fn(()) + 'static) -> Self {
        self.on_close = Callback::new(on_close);
        self
    }

    pub fn on_confirm(mut self, on_confirm: impl Fn(()) + 'static) -> Self {
        self.on_confirm = Callback::new(on_confirm);
        self
    }
}

impl RenderOnce for Confirm {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            is_open,
            title,
            text,
            action,
            cancel,
            on_close,
            on_confirm,
            ..
        } = self;

        let change_open = {
            let on_close = on_close.clone();
            move |next: bool| {
                if !next {
                    on_close.call(());
                }
            }
        };
        let confirm = move |_| {
            on_close.call(());
            on_confirm.call(());
        };
        AlertDialog::new()
            .open(is_open)
            .on_open_change(change_open)
            .child(
                AlertDialogContent::new()
                    .child(
                        AlertDialogHeader::new()
                            .child(AlertDialogTitle::new().child(title))
                            .child(AlertDialogDescription::new().child(text)),
                    )
                    .child(
                        AlertDialogFooter::new()
                            .child(AlertDialogCancel::new().child(cancel))
                            .child(
                                AlertDialogAction::new()
                                    .variant(ButtonVariant::Destructive)
                                    .on_click(confirm)
                                    .child(action),
                            ),
                    ),
            )
    }
}
