use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{
    Building2Icon, GlobeIcon, HistoryIcon, Icon, KeyIcon, LaptopIcon, LockIcon, LogInIcon,
    LogOutIcon, UserIcon, UserShieldIcon, UsersIcon,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::console::Console;
use super::data::{NAV_GROUPS, ORGANISATION_NAME, Section};
use super::parts::{BrandLine, glyph};

fn link_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_2p5()
        .rounded(theme().radius_lg)
        .px_2p5()
        .py_2()
        .text_left()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.04))
                .text_color(theme().foreground)
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn link_current_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.07))
        .text_color(theme().foreground)
        .flex()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_2p5()
        .rounded(theme().radius_lg)
        .px_2p5()
        .py_2()
        .text_left()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::COLORS, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn icon_of(section: Section) -> Icon {
    match section {
        Section::Profile => UserIcon,
        Section::Security => LockIcon,
        Section::Sessions => LaptopIcon,
        Section::Members => UsersIcon,
        Section::Roles => UserShieldIcon,
        Section::Domains => GlobeIcon,
        Section::SingleSignOn => LogInIcon,
        Section::Keys => KeyIcon,
        Section::Audit => HistoryIcon,
    }
}

fn link_look_of(is_current: bool) -> Look {
    if is_current {
        return link_current_look();
    }
    link_look()
}

fn current_mark_of(is_current: bool) -> Option<&'static str> {
    is_current.then_some("page")
}

pub struct Navigation {
    key: Key,
    console: Console,
}

component!(Navigation);

#[allow(dead_code)]
impl Navigation {
    #[track_caller]
    pub fn new(console: Console) -> Self {
        Self {
            key: Key::here(),
            console,
        }
    }
}

impl RenderOnce for Navigation {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { console, .. } = self;

        let current = console.section.cloned();
        let profile = console.profile.cloned();
        div()
            .look(Look::new().flex().h_full().flex_col().gap_6())
            .child(
                div().look(Look::new().px_2p5().pt_1()).child(
                    BrandLine::new()
                        .name(ORGANISATION_NAME)
                        .child(Building2Icon::new().look(Look::new().size_4())),
                ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_1().flex_col().gap_5())
                    .role(Role::Navigation)
                    .aria_label("Settings")
                    .children(NAV_GROUPS.iter().map(|group| {
                        div()
                            .id(group.label)
                            .look(Look::new().flex().flex_col().gap_1())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .px_2p5()
                                            .pb_1()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(group.label),
                            )
                            .children(group.sections.iter().copied().map(|section| {
                                html::button()
                                    .key(section.key())
                                    .look(link_look_of(section == current))
                                    .when_some(
                                        current_mark_of(section == current),
                                        |parent, text| parent.aria_current(text),
                                    )
                                    .on_click({
                                        let console = console.clone();
                                        let section = section.clone();
                                        move |_| console.go_to(section)
                                    })
                                    .child(glyph(
                                        icon_of(section),
                                        Look::new().size_4().flex_shrink_0(),
                                    ))
                                    .child(section.label())
                            }))
                    })),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2p5().px_2p5().pb_1())
                    .child(Avatar::new().seed(profile.name.clone()))
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(profile.name.clone()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .truncate()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(profile.email.clone()),
                            ),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Icon)
                            .aria_label("Sign out")
                            .on_click(move |_| console.sign_out())
                            .child(LogOutIcon::new()),
                    ),
            )
    }
}
