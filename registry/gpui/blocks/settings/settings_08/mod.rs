pub mod choice_menu;
pub mod model;
pub mod picture;

use gpui::Role;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::icons::ClockIcon;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::toast::ToastOptions;
use ndekoui_gpui::{control, toast};

use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::avatar_art::AvatarArt;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::textarea::Textarea;

use self::choice_menu::{Choice, ChoiceMenu};
use self::model::{BIO_LIMIT, Editor, ZONES};
use self::picture::Picture;

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn zone_choices() -> Vec<Choice> {
    let zones = ZONES.iter();
    zones.map(|(id, label)| Choice::new(id, label)).collect()
}

struct Details {
    key: Key,
    editor: Signal<Editor>,
}

component!(Details);

impl Details {
    #[track_caller]
    pub fn new(editor: Signal<Editor>) -> Self {
        Self {
            key: Key::here(),
            editor,
        }
    }
}

impl RenderOnce for Details {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { editor, .. } = self;

        let editor = editor;
        let draft = editor.read().draft.clone();
        let name_error = editor.read().name_error.clone();
        let bio_error = editor.read().bio_error.clone();
        let length = draft.bio_length();
        let has_bio_error = bio_error.is_some();
        let bio_id = use_id(window, cx);
        div()
            .look(Look::new().flex().flex_col().gap_4())
            .child(
                div()
                    .look(
                        Look::new()
                            .grid()
                            .gap_4()
                            .at_container(px(512.0), |look| look.grid_cols(2)),
                    )
                    .child(
                        Field::new()
                            .look(Look::new().gap_0())
                            .invalid(name_error.is_some())
                            .child(FieldLabel::new().look(Look::new().mb_1p5()).child("Name"))
                            .child(Input::new().value(draft.name.clone()).on_value_change({
                                let editor = editor.clone();
                                move |text: String| editor.write().change_name(text)
                            }))
                            .child(ErrorPresence::new().error(name_error)),
                    )
                    .child(
                        Field::new()
                            .look(Look::new().gap_0())
                            .child(FieldLabel::new().look(Look::new().mb_1p5()).child("Role"))
                            .child(
                                Input::new()
                                    .value(draft.role.clone())
                                    .placeholder("What you do here")
                                    .on_value_change({
                                        let editor = editor.clone();
                                        move |text: String| editor.write().draft.role = text
                                    }),
                            ),
                    ),
            )
            .child(
                Field::new()
                    .look(Look::new().gap_0())
                    .invalid(has_bio_error)
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .mb_1p5()
                                    .flex()
                                    .items_baseline()
                                    .justify_between()
                                    .gap_2(),
                            )
                            .child(Label::new().r#for(bio_id.clone()).child("About you"))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .child(format!("{length} of {BIO_LIMIT}")),
                            ),
                    )
                    .child(
                        Textarea::new()
                            .value(draft.bio.clone())
                            .id(bio_id)
                            .aria_invalid(has_bio_error)
                            .rows(3)
                            .on_value_change({
                                let editor = editor.clone();
                                move |text: String| editor.write().change_bio(text)
                            }),
                    )
                    .child(ErrorPresence::new().error(bio_error)),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1p5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Time zone"),
                    )
                    .child(
                        ChoiceMenu::new(zone_choices())
                            .look(
                                Look::new()
                                    .w_full()
                                    .at_container(px(512.0), |look| look.w_64()),
                            )
                            .label("Time zone")
                            .value(draft.zone.clone())
                            .on_change(move |id: String| editor.write().draft.zone = id),
                    ),
            )
    }
}

struct Preview {
    key: Key,
    editor: Signal<Editor>,
}

component!(Preview);

impl Preview {
    #[track_caller]
    pub fn new(editor: Signal<Editor>) -> Self {
        Self {
            key: Key::here(),
            editor,
        }
    }
}

impl RenderOnce for Preview {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { editor, .. } = self;

        let draft = editor.read().draft.clone();
        div()
            .look(
                Look::new()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .at_container(px(768.0), |look| look.sticky().top_8()),
            )
            .role(Role::Complementary)
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .px_1()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("What your team sees"),
            )
            .child(
                div()
                    .look(cn([
                        card_look(),
                        Look::new()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap_3()
                            .px_5()
                            .py_6()
                            .text_center(),
                    ]))
                    .child(
                        AvatarArt::new()
                            .look(Look::new().size_24())
                            .options(draft.art()),
                    )
                    .child(
                        div()
                            .look(Look::new().min_w_0().max_w_full())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_base()
                                            .line_height(rems(1.5))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .child(draft.name.clone()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .truncate()
                                            .text_size(px(13.0)),
                                    )
                                    .child(draft.role.clone()),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().text_size(px(13.0)).line_height(relative(1.625)))
                            .child(draft.bio.clone()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .items_center()
                                    .gap_1p5()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(ClockIcon::new().look(Look::new().size_3p5()))
                            .child(draft.zone_label()),
                    ),
            )
    }
}

pub struct Settings08 {
    key: Key,
}

component!(Settings08);
ndekoui_gpui::default_new!(Settings08);

#[allow(dead_code)]
impl Settings08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Settings08 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let editor = use_signal(window, cx, Editor::new);
        let is_changed = editor.read().is_changed();
        let message = editor.read().spoken.clone();
        let save = {
            let editor = editor.clone();
            move |_: FormEvent| {
                prevent_default();
                let is_saved = editor.write().save();
                if is_saved {
                    toast::success("Profile saved", ToastOptions::new());
                }
            }
        };
        div()
            .look(
                Look::new()
                    .bg(theme().background)
                    .text_color(theme().foreground)
                    .container()
                    .min_h(vh(100.0))
                    .w_full()
                    .px_4()
                    .py_8(),
            )
            .child(control::form(
                save,
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .max_w(rems(56.0))
                            .flex_col()
                            .gap_6(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .justify_between()
                                    .gap_3(),
                            )
                            .child(
                                div()
                                    .look(Look::new().min_w_0())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_xl()
                                                    .line_height(rems(1.75))
                                                    .font_weight(FontWeight::SEMIBOLD),
                                            )
                                            .child("Profile"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_size(px(13.0)),
                                            )
                                            .child("How the rest of Saltbox Maps sees you."),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().gap_2())
                                    .child(
                                        Button::new()
                                            .r#type("button")
                                            .variant(ButtonVariant::Ghost)
                                            .disabled(!is_changed)
                                            .on_click({
                                                let editor = editor.clone();
                                                move |_| editor.write().discard()
                                            })
                                            .child("Discard"),
                                    )
                                    .child(
                                        Button::new()
                                            .r#type("submit")
                                            .disabled(!is_changed)
                                            .child("Save profile"),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .grid()
                                    .grid_cols(1)
                                    .items_start()
                                    .gap_6()
                                    .at_container(px(768.0), |look| {
                                        look.grid_columns(&[Track::Fr(1.0), Track::Rem(17.0)])
                                    }),
                            )
                            .child(
                                div()
                                    .look(cn([
                                        card_look(),
                                        Look::new().flex().min_w_0().flex_col().gap_8().p_5(),
                                    ]))
                                    .child(Picture::new(editor))
                                    .child(Details::new(editor)),
                            )
                            .child(Preview::new(editor)),
                    ),
            ))
            .child(LiveRegion::new().message(message))
    }
}
