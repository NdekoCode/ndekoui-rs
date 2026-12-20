use leptos::prelude::*;
use ndekoui_leptos::icons::{GithubIcon, LinkedinBrandIcon, MapPinIcon, TwitterXIcon};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::data::{Member, Social, SocialKind};
use super::member_bio::MemberBio;

fn social_icon_of(kind: SocialKind) -> AnyView {
    match kind {
        SocialKind::Linkedin => view! { <LinkedinBrandIcon /> }.into_any(),
        SocialKind::X => view! { <TwitterXIcon /> }.into_any(),
        SocialKind::Github => view! { <GithubIcon /> }.into_any(),
    }
}

fn social_name_of(kind: SocialKind) -> &'static str {
    match kind {
        SocialKind::Linkedin => "LinkedIn",
        SocialKind::X => "X",
        SocialKind::Github => "GitHub",
    }
}

fn social_item_of(name: &'static str, social: &'static Social) -> impl IntoView {
    let site = social_name_of(social.kind);
    let label = format!("{name} on {site}");
    view! {
        <li>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label=label
                href=social.href
                class="text-muted-foreground"
            >
                {social_icon_of(social.kind)}
            </Button>
        </li>
    }
}

/// One teammate: who they are, where they work from, a bio that opens in
/// place and where to find them.
#[component]
pub fn MemberCard(
    member: &'static Member,
    is_open: Signal<bool>,
    is_pressed: Signal<bool>,
    on_toggle: Callback<&'static str>,
) -> impl IntoView {
    let member_id = member.id;
    let toggle = Callback::new(move |()| on_toggle.run(member_id));
    let socials = move || {
        let socials = member
            .socials
            .iter()
            .map(|social| social_item_of(member.name, social));
        socials.collect_view()
    };
    view! {
        <article class="bg-card hairline-ring ring-border dark:bg-foreground/[0.04] flex h-full flex-col gap-4 rounded-xl p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
            <header class="flex items-start gap-3">
                <Avatar seed=member.name class="size-12" />
                <div class="flex min-w-0 flex-col gap-0.5">
                    <h3 class="truncate text-sm font-medium">{member.name}</h3>
                    <p class="text-muted-foreground truncate text-[13px]">{member.role}</p>
                    <p class="text-muted-foreground flex min-w-0 items-center gap-1 text-xs">
                        <MapPinIcon class="size-3.5 shrink-0" />
                        <span class="truncate">{member.location}</span>
                    </p>
                </div>
            </header>
            <MemberBio
                name=member.name
                bio=member.bio
                is_open=is_open
                is_pressed=is_pressed
                on_toggle=toggle
            />
            <ul class="-mx-1.5 mt-auto flex items-center gap-0.5">{socials}</ul>
        </article>
    }
}
