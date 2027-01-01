use gpui::{AnyElement, IntoElement, ParentElement, SharedString, Styled, div, px};
use ndekoui_gpui::icons::{PlusIcon, SearchIcon, SettingsIcon};

use crate::components::core::text_shimmer::TextShimmer;
use crate::components::ui::accordion::{
    Accordion, AccordionContent, AccordionItem, AccordionTrigger,
};
use crate::components::ui::avatar::{Avatar, AvatarFallback};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::card::{
    Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle,
};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::chip::Chip;
use crate::components::ui::input::Input;
use crate::components::ui::progress::Progress;
use crate::components::ui::spinner::Spinner;
use crate::components::ui::switch::Switch;
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsPanel, TabsTab};
use crate::components::ui::textarea::Textarea;
use crate::components::ui::wash::Wash;
use crate::stage::{Frame, Page};

const fn scene(name: &'static str, draw: fn() -> AnyElement) -> Page {
    let frame = Frame::Full;
    Page { name, frame, draw }
}

/// The primitives, which no item shows alone.
pub const PAGES: &[Page] = &[
    scene("buttons", buttons),
    scene("fields", fields),
    scene("tabs", tabs),
    scene("cards", cards),
];

fn column() -> gpui::Div {
    div().flex().flex_col().items_start().gap_6()
}

fn row() -> gpui::Div {
    div().flex().items_center().gap_3()
}

fn buttons() -> AnyElement {
    let variants = [
        ("Default", ButtonVariant::Default),
        ("Destructive", ButtonVariant::Destructive),
        ("Outline", ButtonVariant::Outline),
        ("Secondary", ButtonVariant::Secondary),
        ("Ghost", ButtonVariant::Ghost),
        ("Link", ButtonVariant::Link),
    ];
    let shown =
        variants.map(|(name, variant)| Button::new().key(name).variant(variant).child(name));
    let sizes = row()
        .child(Button::new().size(ButtonSize::Sm).child("Small"))
        .child(Button::new().size(ButtonSize::Lg).child("Large"))
        .child(Button::new().size(ButtonSize::Icon).child(PlusIcon::new()))
        .child(
            Button::new()
                .child(SettingsIcon::new())
                .child("With an icon"),
        )
        .child(Button::new().disabled(true).child("Disabled"));
    let badges = [
        ("Default", BadgeVariant::Default),
        ("Secondary", BadgeVariant::Secondary),
        ("Outline", BadgeVariant::Outline),
        ("Destructive", BadgeVariant::Destructive),
    ];
    let badges = badges.map(|(name, variant)| Badge::new().key(name).variant(variant).child(name));
    column()
        .child(row().flex_wrap().children(shown))
        .child(sizes)
        .child(row().children(badges).child(Chip::new().child("For teams")))
        .child(row().child(Spinner::new()).child(SearchIcon::new()))
        .child(TextShimmer::new().text("Generating the summary"))
        .into_any_element()
}

fn fields() -> AnyElement {
    column()
        .w(px(320.0))
        .child(Input::new().placeholder("name@company.com"))
        .child(Input::new().value("Fernhill Studio"))
        .child(Input::new().disabled(true).placeholder("Disabled"))
        .child(Textarea::new().placeholder("Write a note"))
        .child(
            row()
                .child(Checkbox::new())
                .child(Checkbox::new().default_checked(true))
                .child(Switch::new())
                .child(Switch::new().default_checked(true)),
        )
        .child(div().w_full().child(Progress::new().value(62.0)))
        .into_any_element()
}

fn tabs_of(variant: TabsListVariant) -> AnyElement {
    let list = TabsList::new()
        .variant(variant)
        .child(TabsTab::new().value("overview").child("Overview"))
        .child(TabsTab::new().value("activity").child("Activity"))
        .child(TabsTab::new().value("settings").child("Settings"));
    Tabs::new()
        .default_value("overview")
        .child(list)
        .child(TabsPanel::new().value("overview").child("Twelve letters sent this month"))
        .into_any_element()
}

fn tabs() -> AnyElement {
    let item = |value: &'static str, title: &'static str, text: &'static str| {
        AccordionItem::new().value(value)
            .child(AccordionTrigger::new().child(title))
            .child(AccordionContent::new().child(text))
    };
    let accordion = Accordion::new()
        .default_value(vec![String::from("a")])
        .child(item(
            "a",
            "Can I change my plan later?",
            "Yes, at any time from the billing page.",
        ))
        .child(item(
            "b",
            "Do you keep my archive?",
            "It stays with your account.",
        ));
    column()
        .w(px(420.0))
        .child(tabs_of(TabsListVariant::Segmented))
        .child(tabs_of(TabsListVariant::Underline))
        .child(div().w_full().child(accordion))
        .into_any_element()
}

fn cards() -> AnyElement {
    let person = |initials: &'static str| {
        let letters = AvatarFallback::new().child(SharedString::new_static(initials));
        Avatar::new().key(initials).child(letters)
    };
    let header = CardHeader::new()
        .child(CardTitle::new().child("Studio"))
        .child(CardDescription::new().child("For a small team with several publications"));
    let card = Card::new()
        .child(header)
        .child(CardContent::new().child("Up to 20,000 subscribers"))
        .child(CardFooter::new().child(Button::new().child("Start with Studio")));
    column()
        .w(px(400.0))
        .child(div().w_full().child(card))
        .child(div().relative().w_full().h(px(180.0)).child(Wash::new()))
        .child(row().children(["AK", "MB", "LO"].map(person)))
        .into_any_element()
}
