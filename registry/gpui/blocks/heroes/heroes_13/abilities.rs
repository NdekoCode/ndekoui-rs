use gpui::Role;
use ndekoui_gpui::frames::BoxProbe;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::ArrowRightIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};

use super::ability_draft::DraftDemo;
use super::ability_notes::NotesDemo;
use super::ability_plan::PlanDemo;
use super::data::{ABILITIES, ABILITIES_ANCHOR, ABILITIES_SECTION, Ability, AbilityId};
use super::hero::{section_look, section_name};

pub(super) fn demo_card_look() -> Look {
    let contact = BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04));
    let ground = BoxShadow::new(px(0.0), px(12.0), black().opacity(0.12));
    Look::new()
        .relative()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .max_w_96()
        .flex_col()
        .gap_3()
        .rounded(theme().radius_xl)
        .p_3()
        .shadow_css(&[
            contact.blur_radius(px(2.0)),
            ground.blur_radius(px(32.0)).spread_radius(px(-16.0)),
        ])
}

pub(super) fn small_label_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
}

pub(super) fn section_title_look() -> Look {
    Look::new()
        .text_2xl()
        .line_height(rems(2.0))
        .font_weight(FontWeight::SEMIBOLD)
        .balance()
        .sm(|look| look.text_3xl().line_height(rems(2.25)))
}

fn is_media_first(index: usize) -> bool {
    index % 2 == 1
}

fn demo_of(id: AbilityId) -> AnyElement {
    match id {
        AbilityId::Plan => PlanDemo::new().into_any_element(),
        AbilityId::Draft => DraftDemo::new().into_any_element(),
        AbilityId::Promises => NotesDemo::new().into_any_element(),
    }
}

fn ability_words(ability: &Ability) -> impl IntoElement + use<> {
    let title = Look::new()
        .text_xl()
        .line_height(rems(1.75))
        .font_weight(FontWeight::SEMIBOLD)
        .balance();
    let description = Look::new()
        .text_color(theme().muted_foreground)
        .max_w(rems(28.0))
        .text_sm()
        .line_height(relative(1.625));
    let icon = Look::new().size_3p5();
    div()
        .look(
            Look::new()
                .flex()
                .min_w_0()
                .flex_col()
                .items_start()
                .gap_4()
                .lg(|look| look.flex_1()),
        )
        .child(div().look(title).role(Role::Heading).child(ability.title))
        .child(div().look(description).child(ability.description))
        .child(
            Button::new()
                .variant(ButtonVariant::Link)
                .look(Look::new().h_auto().px_0())
                .href("#")
                .child(ability.link_label)
                .child(ArrowRightIcon::new().look(icon)),
        )
}

fn ability_row(index: usize, ability: &Ability) -> impl IntoElement + use<> {
    let is_media_first = is_media_first(index);
    let row = Look::new().flex().flex_col().gap_8().lg(move |look| {
        let look = look.items_center().gap_16();
        if is_media_first {
            return look.flex_row_reverse();
        }
        look.flex_row()
    });
    let stage = Look::new()
        .bg(theme().foreground.opacity(0.03))
        .flex()
        .min_h_72()
        .min_w_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_2xl)
        .p_4()
        .sm(|look| look.p_10())
        .lg(|look| look.flex_1());
    div()
        .id(ability.title)
        .look(row)
        .child(ability_words(ability))
        .child(div().look(stage).child(demo_of(ability.id)))
}

pub struct Abilities {
    key: Key,
    place: BoxProbe,
}

component!(Abilities);

impl Abilities {
    #[track_caller]
    pub fn new(place: BoxProbe) -> Self {
        Self {
            key: Key::here(),
            place,
        }
    }
}

impl RenderOnce for Abilities {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let description = Look::new()
            .text_color(theme().muted_foreground)
            .text_base()
            .line_height(rems(1.5));
        let column = Look::new()
            .mx_auto()
            .flex()
            .max_w(rems(72.0))
            .flex_col()
            .gap(rems(3.5))
            .sm(|look| look.gap_20());
        let list = Look::new()
            .flex()
            .flex_col()
            .gap_16()
            .sm(|look| look.gap(rems(6.0)));
        let rows = ABILITIES.iter().enumerate();
        html::tag()
            .look(section_look())
            .data(section_name(ABILITIES_ANCHOR), true)
            .child(self.place.probe())
            .child(
                div()
                    .look(column)
                    .child(
                        div()
                            .look(Look::new().flex().max_w(rems(42.0)).flex_col().gap_3())
                            .child(
                                div()
                                    .look(section_title_look())
                                    .role(Role::Heading)
                                    .child(ABILITIES_SECTION.title),
                            )
                            .child(div().look(description).child(ABILITIES_SECTION.description)),
                    )
                    .child(
                        div()
                            .look(list)
                            .role(Role::List)
                            .children(rows.map(|(index, ability)| ability_row(index, ability))),
                    ),
            )
    }
}
