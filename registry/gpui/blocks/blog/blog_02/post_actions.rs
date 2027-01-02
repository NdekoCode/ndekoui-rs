use gpui::ClickEvent;
use ndekoui_gpui::icons::{
    CheckIcon, LinkIcon, LinkedinBrandIcon, MailIcon, Share2Icon, TwitterXIcon,
};
use ndekoui_gpui::page;
use ndekoui_gpui::position::Align;
use ndekoui_gpui::prelude::*;

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
};

use super::data::POST;

/// Letters, digits and `-_.~` stay as they are in an address.
fn encoded(text: &str) -> String {
    let mut address = String::new();
    for byte in text.bytes() {
        let is_plain = byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte);
        match is_plain {
            true => address.push(char::from(byte)),
            false => address.push_str(&format!("%{byte:02X}")),
        }
    }
    address
}

fn share_by_email(_: ClickEvent) {
    let subject = encoded(POST.title);
    let body = encoded(POST.link);
    page::open(&format!("mailto:?subject={subject}&body={body}"));
}

fn share_on_linked_in(_: ClickEvent) {
    let url = encoded(POST.link);
    page::open(&format!(
        "https://www.linkedin.com/sharing/share-offsite/?url={url}"
    ));
}

fn share_on_x(_: ClickEvent) {
    let url = encoded(POST.link);
    let text = encoded(POST.title);
    page::open(&format!("https://x.com/intent/post?url={url}&text={text}"));
}

fn copy_label_of(is_copied: bool) -> &'static str {
    if is_copied {
        return "Link copied";
    }
    "Copy link"
}

fn copy_icon_of(is_copied: bool) -> AnyElement {
    if is_copied {
        return CheckIcon::new()
            .look(Look::new().size_3p5())
            .into_any_element();
    }
    LinkIcon::new()
        .look(Look::new().size_3p5())
        .into_any_element()
}

pub struct PostActions {
    key: Key,
    is_link_copied: bool,
    is_copy_pressed: bool,
    on_copy: EventHandler<()>,
}

component!(PostActions);
ndekoui_gpui::default_new!(PostActions);

#[allow(dead_code)]
impl PostActions {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_link_copied: false,
            is_copy_pressed: false,
            on_copy: Callback::new(|_| {}),
        }
    }

    pub fn is_link_copied(mut self, is_link_copied: bool) -> Self {
        self.is_link_copied = is_link_copied;
        self
    }

    pub fn is_copy_pressed(mut self, is_copy_pressed: bool) -> Self {
        self.is_copy_pressed = is_copy_pressed;
        self
    }

    pub fn on_copy(mut self, on_copy: impl Fn(()) + 'static) -> Self {
        self.on_copy = Callback::new(on_copy);
        self
    }
}

impl RenderOnce for PostActions {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            is_link_copied,
            is_copy_pressed,
            on_copy,
            ..
        } = self;

        let pressed_look = pressed_quiet_of(is_copy_pressed);
        let copy_look = cn([Look::new().w(rems(6.5)), pressed_look]);
        let icon_key = is_link_copied.to_string();
        let label = copy_label_of(is_link_copied);
        let share_look = button_variants(ButtonVariant::Outline, ButtonSize::Sm);
        div()
            .look(Look::new().flex().items_center().gap_2())
            .child(
                Button::new()
                    .look(copy_look)
                    .r#type("button")
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .on_click(move |_| on_copy.call(()))
                    .child(
                        Swap::new()
                            .swap_key(icon_key)
                            .content(move || copy_icon_of(is_link_copied)),
                    )
                    .child(Swap::new().swap_key(label).content(move || label)),
            )
            .child(
                DropdownMenu::new()
                    .child(
                        DropdownMenuTrigger::new()
                            .look(share_look)
                            .child(Share2Icon::new().look(Look::new().size_3p5()))
                            .child("Share"),
                    )
                    .child(
                        DropdownMenuContent::new()
                            .look(Look::new().min_w(rems(11.0)))
                            .align(Align::End)
                            .child(
                                DropdownMenuItem::new()
                                    .on_click(share_by_email)
                                    .child(MailIcon::new())
                                    .child("Email"),
                            )
                            .child(
                                DropdownMenuItem::new()
                                    .on_click(share_on_linked_in)
                                    .child(LinkedinBrandIcon::new())
                                    .child("LinkedIn"),
                            )
                            .child(
                                DropdownMenuItem::new()
                                    .on_click(share_on_x)
                                    .child(TwitterXIcon::new())
                                    .child("X"),
                            ),
                    ),
            )
    }
}
