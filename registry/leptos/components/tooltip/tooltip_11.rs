use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::lib::recipes::FOCUS_RING;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::hover_card::{HoverCard, HoverCardContent, HoverCardTrigger};

struct MutualFriend {
    name: &'static str,
}

const MUTUAL_FRIENDS: [MutualFriend; 3] = [
    MutualFriend { name: "Ada Brooks" },
    MutualFriend { name: "Leo Martin" },
    MutualFriend { name: "Zoe Hart" },
];

fn mutual_friends_label_of(count: i32) -> String {
    if count == 1 {
        return "1 mutual friend".to_string();
    }
    format!("{count} mutual friends")
}

fn friend_of(friend: &MutualFriend) -> impl IntoView + use<> {
    let seed = friend.name;
    view! { <Avatar class="ring-popover size-5 ring-2" seed=seed /> }
}

/// A name that previews the bio and mutual friends.
#[component]
pub fn Tooltip11() -> impl IntoView {
    let mutual_friends = move || {
        let mutual_friends = MUTUAL_FRIENDS.iter().map(friend_of);
        mutual_friends.collect_view()
    };
    let class = cn(&[
        "rounded-sm text-sm font-medium underline-offset-4 hover:underline",
        FOCUS_RING,
    ]);
    let text = mutual_friends_label_of(MUTUAL_FRIENDS.len() as i32);
    view! {
        <div class="flex items-center gap-3">
            <Avatar class="size-10" attr:aria-hidden="true" seed="Keith Kennedy" />
            <div class="flex flex-col gap-0.5">
                <HoverCard>
                    <HoverCardTrigger attr:href="#" class=class>"Keith Kennedy"</HoverCardTrigger>
                    <HoverCardContent class="flex flex-col gap-3">
                        <div class="flex items-center gap-3">
                            <Avatar class="size-10" attr:aria-hidden="true" seed="Keith Kennedy" />
                            <div class="flex flex-col gap-0.5">
                                <p class="text-sm font-medium">"Keith Kennedy"</p>
                                <p class="text-muted-foreground text-xs">"@k.kennedy"</p>
                            </div>
                        </div>
                        <p class="text-muted-foreground">
                            "Designer at"
                            {" "}
                            <strong class="text-foreground font-medium">"Lumen Studio"</strong>
                            ". Draws interfaces for teams who ship every week."
                        </p>
                        <div class="flex items-center gap-2">
                            <div class="flex -space-x-1.5" aria-hidden="true">{mutual_friends}</div>
                            <span class="text-muted-foreground text-xs">{text.clone()}</span>
                        </div>
                    </HoverCardContent>
                </HoverCard>
                <span class="text-muted-foreground text-xs">"@k.kennedy"</span>
            </div>
        </div>
    }
}
