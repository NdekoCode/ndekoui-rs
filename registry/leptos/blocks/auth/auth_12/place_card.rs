use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{MailPlusIcon, XIcon};

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::copy_button::CopyButton;

use super::data::{
    INVITE_LIMIT, PLACES_PER_INVITE, invite_link_of, invites_line_of, place_of, progress_of,
};
use super::parts::{TextField, focus_problem, focus_title};
use super::rules::email_problem_of;

const INVITED: &str = "flex items-center gap-2.5 py-2 transition-[opacity,translate] duration-200 ease-(--ease-out-strong) starting:-translate-y-1 starting:opacity-0 motion-reduce:starting:translate-y-0";

fn invite_problem_of(address: &str, own: &str, invited: &[String]) -> Option<String> {
    let problem = email_problem_of(address);
    if problem.is_some() {
        return problem;
    }
    let is_own = address == own;
    if is_own {
        return Some("That is your own address".to_string());
    }
    let is_known = invited.iter().any(|known| known == address);
    if is_known {
        return Some("You already invited this person".to_string());
    }
    None
}

fn invited_row(address: String, invited: RwSignal<Vec<String>>) -> impl IntoView {
    let seed = address.clone();
    let shown = address.clone();
    let label = format!("Take back the invitation for {address}");
    let take_back = move |_: ev::MouseEvent| {
        invited.update(|list| list.retain(|known| *known != address));
        focus_title();
    };
    view! {
        <li class=INVITED>
            <Avatar seed=seed class="size-7" />
            <span class="min-w-0 flex-1 truncate text-[13px]">{shown}</span>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label=label
                on_click=take_back
            >
                <XIcon />
            </Button>
        </li>
    }
}

#[component]
pub fn PlaceCard(#[prop(into)] email: String) -> impl IntoView {
    let invited = RwSignal::new(Vec::<String>::new());
    let friend = RwSignal::new(String::new());
    let friend_error = RwSignal::new(None::<String>);

    let invite_count = Signal::derive(move || invited.with(Vec::len));
    let is_full = Signal::derive(move || invite_count.get() == INVITE_LIMIT);
    let place = Signal::derive(move || place_of(invite_count.get()));
    let place_value = Signal::derive(move || f64::from(place.get()));
    let bar_style = move || {
        let progress = progress_of(place.get());
        format!("scale:{progress}% 1")
    };
    let link = invite_link_of(&email);
    let copied_link = link.clone();

    let invite = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let address = friend.with_untracked(|friend| friend.trim().to_lowercase());
        let problem = invited.with_untracked(|list| invite_problem_of(&address, &email, list));
        let has_problem = problem.is_some();
        friend_error.set(problem);
        if has_problem {
            focus_problem();
            return;
        }
        invited.update(|list| list.insert(0, address));
        friend.set(String::new());
    };

    let has_invited = Memo::new(move |_| invite_count.get() > 0);
    let invited_list = move || {
        has_invited.get().then(|| {
            view! {
                <ul aria-label="Friends you invited" class="hairline-divide-y divide-border">
                    <For
                        each=move || invited.get()
                        key=|address| address.clone()
                        children=move |address| invited_row(address, invited)
                    />
                </ul>
            }
        })
    };

    view! {
        <div class="bg-card hairline-ring ring-border flex w-full flex-col gap-6 rounded-xl p-5 sm:p-6">
            <div class="flex flex-col gap-3">
                <div class="flex items-end justify-between gap-4">
                    <div>
                        <p class="text-muted-foreground text-xs">"Your place in line"</p>
                        <p class="text-4xl font-semibold tabular-nums">
                            <MotionNumber value=place_value />
                        </p>
                    </div>
                    <p class="text-muted-foreground text-xs">"Illustrative"</p>
                </div>
                <div
                    aria-hidden="true"
                    class="bg-foreground/[0.07] h-1.5 overflow-hidden rounded-full"
                >
                    <span
                        class="bg-primary block h-full w-full origin-left rounded-full transition-[scale] duration-500 ease-(--ease-out-strong) motion-reduce:transition-none"
                        style=bar_style
                    ></span>
                </div>
                <p aria-live="polite" class="sr-only">
                    {move || format!("Your place in line is {}", place.get())}
                </p>
                <p class="text-muted-foreground text-[13px] text-pretty">
                    {format!("Each friend you invite moves you up {PLACES_PER_INVITE} places.")}
                </p>
            </div>
            <div class="bg-foreground/[0.04] flex items-center gap-2 rounded-lg py-1.5 pr-2 pl-3">
                <span class="min-w-0 flex-1 truncate text-[13px]">{link}</span>
                <CopyButton text=copied_link label="Copy your invitation link" />
            </div>
            <form novalidate=true on:submit=invite class="flex flex-col gap-3">
                <TextField
                    label="Invite a friend"
                    kind="email"
                    placeholder="friend@company.com"
                    value=friend
                    error=friend_error
                    read_only=is_full
                />
                <div class="flex items-center justify-between gap-3">
                    <p class="text-muted-foreground text-xs tabular-nums">
                        {move || invites_line_of(invite_count.get())}
                    </p>
                    <Button r#type="submit" variant=ButtonVariant::Outline disabled=is_full>
                        <MailPlusIcon />
                        "Send invitation"
                    </Button>
                </div>
            </form>
            {invited_list}
        </div>
    }
}
