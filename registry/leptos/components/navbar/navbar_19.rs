use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
    ChevronLeftIcon, HistoryIcon, MessageSquareTextIcon, UserRoundPlusIcon,
};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

struct Collaborator {
    name: &'static str,
    is_online: bool,
}

const COLLABORATORS: [Collaborator; 3] = [
    Collaborator {
        name: "Kelly King",
        is_online: true,
    },
    Collaborator {
        name: "Martha Johnson",
        is_online: false,
    },
    Collaborator {
        name: "Linda Green",
        is_online: false,
    },
];

const HIDDEN_COLLABORATORS: i32 = 3;

fn presence_label_of(is_online: bool) -> &'static str {
    if is_online {
        return "Online";
    }
    "Offline"
}

fn presence_color_of(is_online: bool) -> &'static str {
    if is_online {
        return "bg-success";
    }
    "bg-muted-foreground"
}

fn collaborator_of(collaborator: &Collaborator) -> impl IntoView + use<> {
    let seed = collaborator.name;
    let aria_label = collaborator.name;
    let class = cn(&[
        "ring-background absolute -end-0.5 -bottom-0.5 size-2.5 rounded-full ring-2",
        presence_color_of(collaborator.is_online),
    ]);
    let text = presence_label_of(collaborator.is_online);
    view! {
        <li class="relative flex">
            <Avatar seed=seed attr:role="img" attr:aria-label=aria_label />
            <span class=class>
                <span class="sr-only">{text}</span>
            </span>
        </li>
    }
}

/// A back link and title, document tools and the collaborators with their
/// presence.
#[component]
pub fn Navbar19() -> impl IntoView {
    let collaborators = COLLABORATORS.iter().map(collaborator_of);
    let collaborators = collaborators.collect_view();
    let aria_label = format!("Show {} more collaborators", HIDDEN_COLLABORATORS);
    view! {
        <header class="hairline-b border-border px-4 md:px-6">
            <div class="flex h-16 items-center justify-between gap-4">
                <div class="flex items-center gap-2">
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Icon
                        attr:aria-label="Go back"
                        href="#"
                    >
                        <ChevronLeftIcon />
                    </Button>
                    <h1 class="text-sm font-medium">"Basic UI"</h1>
                </div>
                <div class="flex items-center gap-1">
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Icon
                        attr:aria-label="Show history"
                        class="text-muted-foreground"
                    >
                        <HistoryIcon />
                    </Button>
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Icon
                        attr:aria-label="Open comments"
                        class="text-muted-foreground"
                    >
                        <MessageSquareTextIcon />
                    </Button>
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Icon
                        attr:aria-label="Invite people"
                        class="text-muted-foreground"
                    >
                        <UserRoundPlusIcon />
                    </Button>
                    <ul class="ml-2 flex items-center gap-2 max-sm:hidden">
                        {collaborators}
                        <li class="flex">
                            <Button
                                variant=ButtonVariant::Secondary
                                size=ButtonSize::Icon
                                attr:aria-label=aria_label
                                class="text-muted-foreground hover:text-foreground text-xs tabular-nums"
                            >
                                "+"
                                {HIDDEN_COLLABORATORS}
                            </Button>
                        </li>
                    </ul>
                </div>
            </div>
        </header>
    }
}
