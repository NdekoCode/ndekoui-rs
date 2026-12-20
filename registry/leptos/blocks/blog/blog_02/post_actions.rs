use leptos::ev::MouseEvent;
use leptos::prelude::*;
use leptos::web_sys::js_sys;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
    CheckIcon, LinkIcon, LinkedinBrandIcon, MailIcon, Share2Icon, TwitterXIcon,
};
use ndekoui_leptos::position::Align;

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
};

use super::data::POST;

fn encoded(text: &str) -> String {
    let encoded = js_sys::encode_uri_component(text);
    encoded.into()
}

fn open_in_new_tab(address: &str) {
    let _ =
        window().open_with_url_and_target_and_features(address, "_blank", "noopener,noreferrer");
}

fn share_by_email(_: MouseEvent) {
    let subject = encoded(POST.title);
    let body = encoded(POST.link);
    let address = format!("mailto:?subject={subject}&body={body}");
    let _ = window().location().set_href(&address);
}

fn share_on_linked_in(_: MouseEvent) {
    let link = encoded(POST.link);
    let address = format!("https://www.linkedin.com/sharing/share-offsite/?url={link}");
    open_in_new_tab(&address);
}

fn share_on_x(_: MouseEvent) {
    let link = encoded(POST.link);
    let text = encoded(POST.title);
    let address = format!("https://x.com/intent/post?url={link}&text={text}");
    open_in_new_tab(&address);
}

fn copy_label_of(is_copied: bool) -> &'static str {
    if is_copied {
        return "Link copied";
    }
    "Copy link"
}

fn copy_icon_of(is_copied: bool) -> AnyView {
    if is_copied {
        return view! { <CheckIcon class="size-3.5" /> }.into_any();
    }
    view! { <LinkIcon class="size-3.5" /> }.into_any()
}

/// Copies the link of the post, its icon and its label swapping while it says so, and shares the
/// post by email, on LinkedIn or on X.
#[component]
pub fn PostActions(
    #[prop(into)] is_link_copied: Signal<bool>,
    #[prop(into)] is_copy_pressed: Signal<bool>,
    on_copy: Callback<()>,
) -> impl IntoView {
    let copy_class = Signal::derive(move || {
        let pressed_look = pressed_quiet_of(is_copy_pressed.get());
        cn(&["w-[6.5rem]", pressed_look])
    });
    let icon_key = Signal::derive(move || is_link_copied.get().to_string());
    let label = Signal::derive(move || copy_label_of(is_link_copied.get()).to_string());
    let copy_icon = move || copy_icon_of(is_link_copied.get());
    let copy_label = move || label.get();
    let share_look = button_variants(ButtonVariant::Outline, ButtonSize::Sm);
    let share_class = cn(&[&share_look]);
    let copy = move |_: MouseEvent| on_copy.run(());
    view! {
        <div class="flex items-center gap-2">
            <Button
                r#type="button"
                variant=ButtonVariant::Outline
                size=ButtonSize::Sm
                on_click=copy
                class=copy_class
            >
                <Swap swap_key=icon_key>{copy_icon}</Swap>
                <Swap swap_key=label>{copy_label}</Swap>
            </Button>
            <DropdownMenu>
                <DropdownMenuTrigger class=share_class>
                    <Share2Icon class="size-3.5" />
                    "Share"
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::End class="min-w-44">
                    <DropdownMenuItem on_click=share_by_email>
                        <MailIcon />
                        "Email"
                    </DropdownMenuItem>
                    <DropdownMenuItem on_click=share_on_linked_in>
                        <LinkedinBrandIcon />
                        "LinkedIn"
                    </DropdownMenuItem>
                    <DropdownMenuItem on_click=share_on_x>
                        <TwitterXIcon />
                        "X"
                    </DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
        </div>
    }
}
