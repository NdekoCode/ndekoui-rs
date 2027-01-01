use gpui::Role;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::icons::{ImageUpIcon, RefreshCwIcon, Trash2Icon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::hooks::use_file_upload::{
    FileUploadOptions, FileWithPreview, use_file_upload,
};
use crate::components::ui::avatar_art::{ArtOptions, ArtStyle, AvatarArt};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::segments::{Segment, Segments};

use super::parts::art_option::{ArtOption, card_look, enter_look};

const FACES_SHOWN: usize = 8;

const SAVE_MS: u64 = 900;

const DONE_MS: u64 = 1400;

const MOST_BYTES: u64 = 2 * 1024 * 1024;

fn drop_zone_look() -> Look {
    Look::new()
        .flex()
        .min_h_40()
        .w_full()
        .cursor_pointer()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_1p5()
        .rounded(theme().radius_lg)
        .border_1()
        .border_dashed()
        .border_color(theme().foreground.opacity(0.2))
        .px_4()
        .text_center()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.3)))
        .when_data("dragging", |look| {
            look.border_color(theme().primary)
                .bg(theme().primary.opacity(0.05))
        })
}

fn art_at(page: usize, index: usize) -> ArtOptions {
    let number = page * FACES_SHOWN + index;
    let style = match index % 4 {
        3 => ArtStyle::Critter,
        _ => ArtStyle::Face,
    };
    ArtOptions::new(format!("profile {number}"), style)
}

fn upload_options() -> FileUploadOptions {
    FileUploadOptions {
        accept: "image/*".to_string(),
        max_size: Some(MOST_BYTES),
        ..FileUploadOptions::default()
    }
}

fn preview_of(files: &[FileWithPreview]) -> Option<String> {
    files.first()?.preview.clone()
}

fn source_segments() -> Vec<Segment> {
    vec![
        Segment::new("pick", "Pick one"),
        Segment::new("upload", "Upload a photo"),
    ]
}

fn labels() -> MorphLabels {
    MorphLabels::new("Save profile", "Saving", "Saved")
}

fn name_problem_of(name: &str) -> &'static str {
    if name.trim().is_empty() {
        return "Write the name your team will see";
    }
    ""
}

pub struct AvatarGenerator06 {
    key: Key,
}

component!(AvatarGenerator06);
ndekoui_gpui::default_new!(AvatarGenerator06);

#[allow(dead_code)]
impl AvatarGenerator06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AvatarGenerator06 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (upload, actions) = use_file_upload(window, cx, upload_options());
        let source = use_signal(window, cx, || "pick".to_string());
        let page = use_signal(window, cx, || 0_usize);
        let chosen = use_signal(window, cx, || art_at(0, 0));
        let name = use_signal(window, cx, || "Aurelio Conti".to_string());
        let problem = use_signal(window, cx, || "");
        let state = use_signal(window, cx, || MorphState::Idle);
        let is_uploading = source() == "upload";
        let photo = preview_of(&upload.files.read()).filter(|_| is_uploading);
        let has_photo = photo.is_some();
        let is_missing = is_uploading && !has_photo;
        let upload_problem = upload.errors.read().first().cloned().unwrap_or_default();

        use_cleanup_effect(window, cx, {
            let state = state.clone();
            move || match state() {
                MorphState::Idle => {}
                MorphState::Busy => {
                    let timer = start_timeout(
                        {
                            let state = state.clone();
                            move || state.set(MorphState::Done)
                        },
                        SAVE_MS,
                    );
                    on_cleanup(move || timer.clear());
                }
                MorphState::Done => {
                    let timer = start_timeout(
                        {
                            let state = state.clone();
                            move || state.set(MorphState::Idle)
                        },
                        DONE_MS,
                    );
                    on_cleanup(move || timer.clear());
                }
            }
        });

        let save = {
            let is_missing = is_missing.clone();
            let name = name.clone();
            let problem = problem.clone();
            let state = state.clone();
            move |_: FormEvent| {
                prevent_default();
                let found = name_problem_of(&name.peek());
                problem.set(found);
                let is_idle = *state.peek() == MorphState::Idle;
                let is_ready = found.is_empty() && !is_missing;
                if is_idle && is_ready {
                    state.set(MorphState::Busy);
                }
            }
        };
        control::form(
            save,
            div()
                .look(cn([
                    card_look(),
                    Look::new()
                        .flex()
                        .w_full()
                        .max_w(rems(28.0))
                        .flex_col()
                        .gap_5()
                        .p_5(),
                ]))
                .aria_label("Profile")
                .child(
                    div()
                        .look(Look::new().flex().items_center().gap_4())
                        .map(|parent| {
                            if let Some(photo) = photo {
                                return parent.child(
                                    img(photo)
                                        .look(cn([
                                            Look::new()
                                                .size_16()
                                                .flex_shrink_0()
                                                .rounded_full()
                                                .object_fit(ObjectFit::Cover),
                                            enter_look(),
                                        ]))
                                        .aria_label("Your photo"),
                                );
                            }
                            parent.child(
                                AvatarArt::new()
                                    .look(Look::new().size_16().flex_shrink_0())
                                    .options(chosen())
                                    .label("Your avatar"),
                            )
                        })
                        .child(
                            div()
                                .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_1p5())
                                .child(
                                    html::label()
                                        .look(
                                            Look::new()
                                                .text_size(px(13.0))
                                                .font_weight(FontWeight::MEDIUM),
                                        )
                                        .r#for("profile-name")
                                        .child("Display name"),
                                )
                                .child(
                                    Input::new()
                                        .id("profile-name")
                                        .aria_invalid(!problem().is_empty())
                                        .value(name())
                                        .on_value_change({
                                            let problem = problem.clone();
                                            move |next: String| {
                                                name.set(next);
                                                problem.set("");
                                            }
                                        }),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().destructive_ink)
                                                .text_xs()
                                                .line_height(rems(1.0))
                                                .empty(|look| look.hidden()),
                                        )
                                        .role(Role::Alert)
                                        .child(problem()),
                                ),
                        ),
                )
                .child(
                    Segments::new()
                        .label("Where the picture comes from")
                        .value(source())
                        .segments(source_segments())
                        .on_value_change(move |next| source.set(next)),
                )
                .map(|parent| {
                    if is_uploading {
                        return parent.child(
                            div()
                                .look(Look::new().flex().flex_col().gap_2())
                                .child(
                                    actions.drop_area(
                                        html::button()
                                            .look(drop_zone_look())
                                            .data("dragging", *upload.is_dragging.read())
                                            .on_click({
                                                let actions = actions.clone();
                                                move |_| actions.open_file_dialog()
                                            })
                                            .child(
                                                ImageUpIcon::new().look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .size_5(),
                                                ),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_size(px(13.0))
                                                            .font_weight(FontWeight::MEDIUM),
                                                    )
                                                    .map(|parent| {
                                                        if has_photo {
                                                            return parent
                                                                .child("Choose another photo");
                                                        }
                                                        parent
                                                            .child("Drop a photo or choose a file")
                                                    }),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .text_xs()
                                                            .line_height(rems(1.0)),
                                                    )
                                                    .child("Up to 2 MB, it stays on this page"),
                                            ),
                                    ),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().destructive_ink)
                                                .text_xs()
                                                .line_height(rems(1.0))
                                                .empty(|look| look.hidden()),
                                        )
                                        .role(Role::Alert)
                                        .child(upload_problem),
                                )
                                .when(has_photo, |parent| {
                                    parent.child(
                                        Button::new()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .self_start(),
                                            )
                                            .variant(ButtonVariant::Ghost)
                                            .size(ButtonSize::Sm)
                                            .on_click(move |_| actions.clear_files())
                                            .child(Trash2Icon::new())
                                            .child("Remove the photo"),
                                    )
                                }),
                        );
                    }
                    parent.child(
                        div()
                            .look(Look::new().flex().flex_col().gap_2())
                            .child(
                                div()
                                    .id(page())
                                    .look(cn([
                                        Look::new().grid().grid_cols(4).gap_1(),
                                        enter_look(),
                                    ]))
                                    .role(Role::Group)
                                    .aria_label("Avatars")
                                    .children((0..FACES_SHOWN).map(|index| {
                                        ArtOption::new(art_at(page(), index))
                                            .key(index)
                                            .look(Look::new().size(rems(3.5)))
                                            .label(format!("Avatar {}", index + 1))
                                            .shows_label(false)
                                            .is_selected(chosen() == art_at(page(), index))
                                            .on_pick({
                                                let chosen = chosen.clone();
                                                let page = page.clone();
                                                move |_| chosen.set(art_at(page(), index))
                                            })
                                    })),
                            )
                            .child(
                                Button::new()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .self_start(),
                                    )
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .on_click(move |_| *page.write() += 1)
                                    .child(RefreshCwIcon::new())
                                    .child("Show eight others"),
                            ),
                    )
                })
                .child(
                    MorphButton::new()
                        .look(Look::new().w_full())
                        .r#type("submit")
                        .state(state())
                        .labels(labels())
                        .disabled(is_missing),
                ),
        )
    }
}
