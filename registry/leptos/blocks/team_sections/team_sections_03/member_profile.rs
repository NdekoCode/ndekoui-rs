use leptos::prelude::*;
use ndekoui_leptos::icons::{GithubIcon, LinkedinBrandIcon, MailIcon, MapPinIcon, TwitterXIcon};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::copy_button::CopyButton;

use super::data::{Member, Social, SocialKind};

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

fn topic_of(topic: &'static str) -> impl IntoView {
    view! {
        <li>
            <Badge variant=BadgeVariant::Secondary>{topic}</Badge>
        </li>
    }
}

/// One person in full: who they are, what to ask them about and how to
/// reach them.
#[component]
pub fn MemberProfile(member: &'static Member) -> impl IntoView {
    let name = member.name;
    let copy_label = format!("Copy the email address of {name}");
    let topics = move || {
        let topics = member.topics.iter().copied().map(topic_of);
        topics.collect_view()
    };
    let socials = move || {
        let socials = member
            .socials
            .iter()
            .map(|social| social_item_of(name, social));
        socials.collect_view()
    };
    view! {
        <article class="grid gap-6 @2xl:grid-cols-[auto_minmax(0,1fr)] @2xl:gap-8">
            <Avatar seed=member.name class="size-20 rounded-2xl @2xl:size-32" />
            <div class="flex min-w-0 flex-col gap-5">
                <header class="flex flex-col gap-1">
                    <h3 class="text-xl font-semibold text-balance">{member.name}</h3>
                    <p class="text-muted-foreground flex flex-wrap items-center gap-x-2 gap-y-1 text-sm">
                        {member.role}
                        <span aria-hidden="true">"·"</span>
                        <span class="inline-flex items-center gap-1">
                            <MapPinIcon class="size-3.5" />
                            {member.location}
                        </span>
                    </p>
                </header>
                <p class="text-sm leading-6 text-pretty">{member.bio}</p>
                <div class="flex flex-col gap-2">
                    <p class="text-muted-foreground text-xs">"Ask me about"</p>
                    <ul class="flex flex-wrap gap-1.5">{topics}</ul>
                </div>
                <div class="flex flex-wrap items-center gap-x-4 gap-y-2">
                    <span class="bg-foreground/[0.04] flex min-w-0 items-center gap-2 rounded-lg py-1 ps-2.5 pe-1">
                        <MailIcon class="text-muted-foreground size-4 shrink-0" />
                        <span class="truncate text-[13px]">{member.email}</span>
                        <CopyButton text=member.email label=copy_label />
                    </span>
                    <ul class="-mx-1.5 flex items-center gap-0.5">{socials}</ul>
                </div>
            </div>
        </article>
    }
}
