use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{ArrowUpRightIcon, EyeIcon, EyeOffIcon, QrCodeIcon};
use ndekoui_leptos::toast::ToastOptions;
use ndekoui_leptos::{cn, toast};

use super::chart::TrendChart;
use super::data::{change_words, history, total_value};
use super::panel::{Illustrative, SURFACE};
use super::wallet::usd_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;

const MASK: &str = "••••••";

fn hide_label_of(is_hidden: bool) -> &'static str {
    if is_hidden {
        return "Show amounts";
    }
    "Hide amounts"
}

fn hide_glyph(is_hidden: bool) -> AnyView {
    if is_hidden {
        return view! { <EyeOffIcon /> }.into_any();
    }
    view! { <EyeIcon /> }.into_any()
}

fn total_view(is_hidden: bool) -> AnyView {
    if is_hidden {
        return view! { <span aria-label="Amount hidden">{MASK}</span> }.into_any();
    }
    usd_of(total_value()).into_any()
}

#[component]
pub fn Balance(is_hidden: RwSignal<bool>, on_receive: Callback<()>) -> impl IntoView {
    let swap_key = Signal::derive(move || is_hidden.get().to_string());
    let hide_label = move || hide_label_of(is_hidden.get());
    let toggle =
        Callback::new(move |_: ev::MouseEvent| is_hidden.update(|hidden| *hidden = !*hidden));
    let send = Callback::new(move |_: ev::MouseEvent| {
        toast::message("The send screen would open here", ToastOptions::new());
    });
    let receive = Callback::new(move |_: ev::MouseEvent| on_receive.run(()));
    view! {
        <section aria-label="Balance" class=cn(&[SURFACE, "flex flex-col gap-4 p-5"])>
            <div class="flex items-start justify-between gap-3">
                <div class="flex min-w-0 flex-col gap-1">
                    <span class="text-muted-foreground text-[13px]">"Total balance"</span>
                    <Swap
                        swap_key=swap_key
                        class="text-3xl font-semibold tabular-nums sm:text-4xl"
                    >
                        {move || total_view(is_hidden.get())}
                    </Swap>
                    <Show when=move || !is_hidden.get()>
                        <span class="text-success-foreground text-xs tabular-nums">
                            {change_words()}
                        </span>
                    </Show>
                </div>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:aria-label=hide_label
                    attr:aria-pressed=move || is_hidden.get().to_string()
                    class="text-muted-foreground"
                    on_click=toggle
                >
                    {move || hide_glyph(is_hidden.get())}
                </Button>
            </div>
            <TrendChart values=history() label="Balance over two weeks, rising" class="h-28" />
            <div class="grid grid-cols-2 gap-2 sm:flex">
                <Button size=ButtonSize::Lg on_click=send>
                    <ArrowUpRightIcon />
                    "Send"
                </Button>
                <Button variant=ButtonVariant::Outline size=ButtonSize::Lg on_click=receive>
                    <QrCodeIcon />
                    "Receive"
                </Button>
            </div>
            <Illustrative />
        </section>
    }
}
