use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{InboxIcon, UmbrellaIcon};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::chat_motion::Fold;

use super::data::{OLD_MAILS, OldMail, PRODUCT_NAME, Stage};

const WINDOW: &str = "bg-card hairline-ring ring-border flex w-full max-w-lg flex-col overflow-hidden rounded-xl shadow-md shadow-black/5";

const ROW: &str = "flex items-center gap-3 px-4 py-3";

fn link_label_of(stage: Stage) -> &'static str {
    if stage == Stage::Done {
        return "Link already used";
    }
    "Choose a new password"
}

fn unread_of(stage: Stage) -> &'static str {
    if stage == Stage::Sent {
        return "1 unread";
    }
    "All read"
}

fn mail_row(mail: OldMail) -> impl IntoView {
    view! {
        <li class=ROW>
            <Avatar seed=mail.sender />
            <div class="min-w-0 flex-1">
                <p class="truncate text-[13px]">{mail.sender}</p>
                <p class="text-muted-foreground truncate text-xs">{mail.subject}</p>
            </div>
            <span class="text-muted-foreground shrink-0 text-xs">{mail.time}</span>
        </li>
    }
}

#[component]
pub fn InboxWindow(
    stage: RwSignal<Stage>,
    email: RwSignal<String>,
    #[prop(into)] on_open_link: Callback<()>,
) -> impl IntoView {
    let has_arrived = Signal::derive(move || stage.get() > Stage::Forgot);
    let is_closed = Signal::derive(move || stage.get() != Stage::Sent);
    let address = move || {
        let email = email.with(|email| email.trim().to_string());
        format!("To {email}")
    };
    view! {
        <section class=WINDOW aria-label="Your inbox">
            <div class="flex items-center gap-2 px-4 pt-4 pb-2">
                <InboxIcon class="text-muted-foreground size-4" />
                <h2 class="text-[13px] font-semibold">"Inbox"</h2>
                <span aria-live="polite" class="text-muted-foreground ml-auto text-xs">
                    {move || unread_of(stage.get())}
                </span>
            </div>
            <Fold open=has_arrived>
                <article class="bg-primary/[0.05] flex flex-col gap-4 px-4 py-4">
                    <div class="flex items-center gap-3">
                        <span
                            aria-hidden="true"
                            class="keycap-3d text-primary-ink flex size-9 shrink-0 items-center justify-center rounded-lg"
                        >
                            <UmbrellaIcon class="size-4" />
                        </span>
                        <div class="min-w-0 flex-1">
                            <p class="text-[13px] font-semibold">{PRODUCT_NAME}</p>
                            <p class="text-muted-foreground truncate text-xs">{address}</p>
                        </div>
                        <span class="text-muted-foreground text-xs">"Just now"</span>
                    </div>
                    <div class="flex flex-col gap-1.5">
                        <p class="text-sm font-semibold">"Choose a new password"</p>
                        <p class="text-muted-foreground text-[13px] text-pretty">
                            {format!(
                                "You asked to reset the password of your {PRODUCT_NAME} account. If it was someone else, you can ignore this email and nothing changes.",
                            )}
                        </p>
                    </div>
                    <Button
                        size=ButtonSize::Lg
                        class="w-fit"
                        disabled=is_closed
                        on_click=move |_: ev::MouseEvent| on_open_link.run(())
                    >
                        {move || link_label_of(stage.get())}
                    </Button>
                </article>
            </Fold>
            <ul class="hairline-divide-y divide-border">
                {OLD_MAILS.map(mail_row).collect_view()}
            </ul>
        </section>
    }
}
