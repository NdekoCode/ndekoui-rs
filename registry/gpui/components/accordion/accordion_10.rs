use ndekoui_gpui::accordion::{
    AccordionHeader as AccordionHeaderPrimitive, AccordionTrigger as AccordionTriggerPrimitive,
};
use ndekoui_gpui::icons::{BellIcon, Icon, LifeBuoyIcon, Link2Icon, ShieldCheckIcon};
use ndekoui_gpui::paint;
use ndekoui_gpui::prelude::*;

use crate::components::ui::accordion::{Accordion, AccordionContent, AccordionItem};

struct Section {
    value: &'static str,
    icon: Icon,
    title: &'static str,
    description: &'static str,
    content: &'static str,
}

const SECTIONS: [Section; 4] = [
    Section {
        value: "accounts",
        icon: Link2Icon,
        title: "Connected accounts",
        description: "Manage your linked social and work accounts",
        content: "Connect a Google, GitHub or Microsoft account to sign in with one click and bring your preferences along. You can revoke access to any connected account at any time.",
    },
    Section {
        value: "notifications",
        icon: BellIcon,
        title: "Notifications",
        description: "Choose which updates reach you",
        content: "Pick the updates you want: security alerts, billing updates, product announcements, usage reports and scheduled maintenance. Each one can arrive by email, SMS or push notification.",
    },
    Section {
        value: "two-step",
        icon: ShieldCheckIcon,
        title: "2-step verification",
        description: "Add an extra layer of security to your account",
        content: "Ask for a second step at sign-in: an authenticator app, a code sent by SMS or a security key. An authenticator app is the most secure choice.",
    },
    Section {
        value: "support",
        icon: LifeBuoyIcon,
        title: "Contact support",
        description: "Reach the team by chat or email",
        content: "For billing questions, technical issues or anything else, start a live chat, write to support@example.com or book a call with the technical team.",
    },
];

fn trigger_look() -> Look {
    Look::new()
        .group("accordion-trigger")
        .flex()
        .flex_1()
        .cursor_pointer()
        .items_center()
        .justify_between()
        .gap_4()
        .rounded(theme().radius_md)
        .py_3()
        .text_left()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .text_color(theme().foreground)
        .transition(Moves::COLORS, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .when_data("disabled", |look| look.pointer_events_none().opacity(0.5))
}

fn plus_minus_look() -> Look {
    Look::new()
        .size_4()
        .flex_shrink_0()
        .using(|look, vars| look.stroke(vars.current()))
        .text_color(theme().muted_foreground)
        .stroke_width(px(1.75))
        .transition(Moves::MOVE, 200, Curve::OutStrong)
        .group_data("accordion-trigger", "panel-open", |look| look.rotate(180.0))
}

/// A plus whose upright bar turns into the other one when the row opens.
fn plus_minus() -> impl IntoElement {
    let upright = Look::new()
        .origin(0.5, 0.5)
        .transition(Moves::MOVE | Moves::OPACITY, 200, Curve::OutStrong)
        .group_data("accordion-trigger", "panel-open", |look| {
            look.rotate(90.0).opacity(0.0)
        });
    paint::vector(24.0, 24.0)
        .look(plus_minus_look())
        .shape(
            paint::path("M12 4V20")
                .look(upright)
                .attribute("stroke-linecap", "round"),
        )
        .shape(paint::path("M20 12L4 12").attribute("stroke-linecap", "round"))
}

struct PlusMinusTrigger {
    key: Key,
    look: Option<Look>,
    children: Vec<AnyElement>,
}

component!(PlusMinusTrigger);

impl PlusMinusTrigger {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: None,
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl ParentElement for PlusMinusTrigger {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for PlusMinusTrigger {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { look, children, .. } = self;

        let caller_looks = look.unwrap_or_default();
        let look = cn([trigger_look(), caller_looks]);
        AccordionHeaderPrimitive::new()
            .look(Look::new().flex())
            .child(
                AccordionTriggerPrimitive::new()
                    .look(look)
                    .children(children)
                    .child(plus_minus()),
            )
    }
}

pub struct Accordion10 {
    key: Key,
}

component!(Accordion10);
ndekoui_gpui::default_new!(Accordion10);

#[allow(dead_code)]
impl Accordion10 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Accordion10 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let default_value = vec!["two-step".to_string()];
        Accordion::new()
            .default_value(default_value)
            .children(SECTIONS.iter().map(|section| {
                AccordionItem::new()
                    .key(section.value)
                    .value(section.value)
                    .child(
                        PlusMinusTrigger::new().child(
                            div()
                                .look(Look::new().flex().items_center().gap_3())
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .keycap_3d()
                                                .flex()
                                                .size_9()
                                                .flex_shrink_0()
                                                .items_center()
                                                .justify_center()
                                                .rounded(theme().radius_lg),
                                        )
                                        .child(
                                            (section.icon)
                                                .draw()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .size_4(),
                                                )
                                                .into_any_element(),
                                        ),
                                )
                                .child(
                                    div()
                                        .look(Look::new().flex().flex_col().gap_0p5())
                                        .child(div().child(section.title))
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .text_xs()
                                                        .line_height(rems(1.0))
                                                        .font_weight(FontWeight::NORMAL),
                                                )
                                                .child(section.description),
                                        ),
                                ),
                        ),
                    )
                    .child(
                        AccordionContent::new()
                            .look(Look::new().pl_12())
                            .child(section.content),
                    )
            }))
    }
}
