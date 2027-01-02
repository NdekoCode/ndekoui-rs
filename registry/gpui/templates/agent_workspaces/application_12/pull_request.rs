use gpui::{Empty, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{ArrowRightIcon, CircleXIcon, GitBranchIcon};
use ndekoui_gpui::motion::{PresenceRow, use_row_presence, use_swap};
use ndekoui_gpui::prelude::*;

use crate::components::lib::brand_logos::BrandSlug;
use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::lib::motion_presets::fade_presence;
use crate::components::lib::words::count_of;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};
use crate::components::ui::kbd::Kbd;
use crate::components::ui::spinner::Spinner;

use super::data::{
    DECLINED_LINE, FILES, HUNKS, Hunk, OPENED_LINE, PULL_REQUEST_TITLE, REPOSITORY, RepoFile,
};
use super::diff_view::{ChangeCounts, ModifiedTile};
use super::session::{Decision, Stage};

fn section_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .transition(Moves::OPACITY, 300, Curve::Default)
        .dark(|look| look.bg(theme().foreground.opacity(0.04)))
        .starting(|look| look.opacity(0.0))
}

fn body_look() -> Look {
    Look::new()
        .flex()
        .flex_col()
        .gap_3()
        .rounded(theme().radius_xl)
        .p_3()
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)).ring_inset())
}

fn result_line_look() -> Look {
    Look::new()
        .min_w_0()
        .transition(Moves::OPACITY, 300, Curve::Default)
        .starting(|look| look.opacity(0.0))
}

const REQUEST_FACE: &str = "request";

const RESULT_FACE: &str = "result";

fn hunks_of_file(file: &RepoFile) -> Vec<Hunk> {
    let all = HUNKS.iter().copied();
    let own = all.filter(|hunk| hunk.file_id == file.id);
    own.collect()
}

fn is_changed(file: &RepoFile) -> bool {
    HUNKS.iter().any(|hunk| hunk.file_id == file.id)
}

fn changed_files() -> Vec<&'static RepoFile> {
    let changed = FILES.iter().filter(|file| is_changed(file));
    changed.collect()
}

fn view_key_of(is_asking: bool) -> &'static str {
    if is_asking {
        return REQUEST_FACE;
    }
    RESULT_FACE
}

fn stage_key_of(stage: Stage) -> &'static str {
    match stage {
        Stage::Idle => "idle",
        Stage::Working => "working",
        Stage::Answering => "answering",
        Stage::Asking => "asking",
        Stage::Opening => "opening",
        Stage::Opened => "opened",
        Stage::Declined => "declined",
    }
}

struct RequestBody {
    key: Key,
    pressed: Option<&'static str>,
    on_decide: EventHandler<Decision>,
}

component!(RequestBody);

impl RequestBody {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            pressed: None,
            on_decide: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_decide(mut self, on_decide: impl Fn(Decision) + 'static) -> Self {
        self.on_decide = Callback::new(on_decide);
        self
    }
}

impl RenderOnce for RequestBody {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            pressed, on_decide, ..
        } = self;

        let is_card_focused = use_signal(window, cx, || false);
        let is_allow_pressed = pressed == Some("allow");
        let allow_look = pressed_solid_of(is_allow_pressed);
        let decide_from_keys = {
            let is_card_focused = is_card_focused.clone();
            let on_decide = on_decide.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event);
                if key == WebKey::Escape {
                    prevent_default();
                    on_decide.call(Decision::Denied);
                    return;
                }
                let is_on_card = is_card_focused();
                let is_enter = key == WebKey::Enter;
                if is_enter && is_on_card {
                    prevent_default();
                    on_decide.call(Decision::Approved);
                }
            }
        };
        let changed = changed_files();
        let changed_count = count_of(changed.len(), "file", None);

        html::tag()
            .look(body_look())
            .role(Role::Group)
            .tabindex(0)
            .on_key_down(decide_from_keys)
            .on_focus({
                let is_card_focused = is_card_focused.clone();
                move |_| is_card_focused.set(true)
            })
            .on_blur(move |_| is_card_focused.set(false))
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2p5())
                    .child(
                        BrandTile::new()
                            .brand(BrandSlug::GitHub)
                            .size(BrandTileSize::Lg)
                            .title("GitHub"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .flex_1()
                                    .flex_col()
                                    .line_height(relative(1.25)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Open a pull request"),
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
                                    .child(PULL_REQUEST_TITLE),
                            ),
                    )
                    .child(
                        Badge::new()
                            .look(
                                Look::new()
                                    .hidden()
                                    .at_container(px(448.0), |look| look.flex()),
                            )
                            .variant(BadgeVariant::Warning)
                            .child("Waiting on you"),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_w_0()
                            .flex_wrap()
                            .items_center()
                            .gap_x_1p5()
                            .gap_y_1()
                            .font_family(MONO)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(
                        GitBranchIcon::new().look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .size_3p5()
                                .flex_shrink_0(),
                        ),
                    )
                    .child(
                        div()
                            .look(Look::new().min_w_0().truncate())
                            .child(REPOSITORY.branch),
                    )
                    .child(
                        ArrowRightIcon::new().look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .size_3()
                                .flex_shrink_0(),
                        ),
                    )
                    .child(div().look(Look::new().sr_only()).child("into"))
                    .child(div().child(REPOSITORY.base)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.04))
                            .flex()
                            .flex_col()
                            .gap_2()
                            .rounded(theme().radius_lg)
                            .p_2p5(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(format!("{changed_count} changed")),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1p5())
                            .role(Role::List)
                            .aria_label("Files changed")
                            .children(changed.into_iter().map(|file| {
                                div()
                                    .id(file.path)
                                    .look(Look::new().flex().items_center().gap_2())
                                    .child(ModifiedTile::new())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .min_w_0()
                                                    .flex_1()
                                                    .truncate()
                                                    .font_family(MONO)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(file.path),
                                    )
                                    .child(ChangeCounts::new(hunks_of_file(file)))
                            })),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().items_center().gap_2())
                    .child(
                        Button::new()
                            .look(allow_look)
                            .r#type("button")
                            .size(ButtonSize::Sm)
                            .on_click({
                                let on_decide = on_decide.clone();
                                move |_| on_decide.call(Decision::Approved)
                            })
                            .child("Allow")
                            .child(Kbd::new().look(Look::new().ml_0p5()).child("Enter")),
                    )
                    .child(
                        Button::new()
                            .r#type("button")
                            .size(ButtonSize::Sm)
                            .variant(ButtonVariant::Outline)
                            .on_click(move |_| on_decide.call(Decision::Denied))
                            .child("Deny")
                            .child(Kbd::new().look(Look::new().ml_0p5()).child("Esc")),
                    )
                    .child(
                        div()
                            .look(Look::new().sr_only())
                            .child("Enter allows, Escape denies"),
                    ),
            )
    }
}

struct ResultGlyph {
    key: Key,
    stage: Stage,
}

component!(ResultGlyph);

impl ResultGlyph {
    #[track_caller]
    pub fn new(stage: Stage) -> Self {
        Self {
            key: Key::here(),
            stage,
        }
    }
}

impl RenderOnce for ResultGlyph {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { stage, .. } = self;

        if stage == Stage::Opening {
            return Spinner::new().data("aria-hidden", true).into_any_element();
        }
        if stage == Stage::Declined {
            return CircleXIcon::new()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .size_4()
                        .flex_shrink_0(),
                )
                .into_any_element();
        }
        DrawnCheck::new()
            .tone(DrawnCheckTone::Success)
            .entrance(DrawnCheckEntrance::Draw)
            .into_any_element()
    }
}

fn result_line_of(stage: Stage) -> &'static str {
    if stage == Stage::Opening {
        return "Opening the pull request";
    }
    if stage == Stage::Declined {
        return DECLINED_LINE;
    }
    OPENED_LINE
}

struct ResultLine {
    key: Key,
    stage: Stage,
}

component!(ResultLine);

impl ResultLine {
    #[track_caller]
    pub fn new(stage: Stage) -> Self {
        Self {
            key: Key::here(),
            stage,
        }
    }
}

impl RenderOnce for ResultLine {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { stage, .. } = self;

        let key = stage_key_of(stage);
        let line = result_line_of(stage);

        div()
            .look(
                Look::new()
                    .flex()
                    .min_h_11()
                    .items_start()
                    .gap_2p5()
                    .p_3()
                    .text_size(px(13.0))
                    .line_height(rems(1.25)),
            )
            .child(
                Swap::new()
                    .look(Look::new().mt_px())
                    .swap_key(key)
                    .content(move || ResultGlyph::new(stage)),
            )
            .children(
                [key]
                    .into_iter()
                    .map(|shown_key| div().id(shown_key).look(result_line_look()).child(line)),
            )
    }
}

struct FaceRow {
    key: Key,
    content: AnyElement,
    presence: PresenceRow,
}

component!(FaceRow);

impl FaceRow {
    #[track_caller]
    pub fn new(presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            content: Empty.into_any_element(),
            presence,
        }
    }

    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = content.into_any_element();
        self
    }
}

impl RenderOnce for FaceRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            content, presence, ..
        } = self;

        let presence = use_row_presence(window, cx, presence, fade_presence());

        div().look(presence.look()).child(content).carried(presence)
    }
}

fn face_content_of(
    face: &'static str,
    stage: Stage,
    pressed: Option<&'static str>,
    on_decide: EventHandler<Decision>,
) -> AnyElement {
    if face == REQUEST_FACE {
        return RequestBody::new()
            .when_some(pressed, |parent, pressed| parent.pressed(pressed))
            .on_decide(move |event| on_decide.call(event))
            .into_any_element();
    }
    ResultLine::new(stage).into_any_element()
}

pub struct PullRequest {
    key: Key,
    stage: Stage,
    pressed: Option<&'static str>,
    on_decide: EventHandler<Decision>,
}

component!(PullRequest);

#[allow(dead_code)]
impl PullRequest {
    #[track_caller]
    pub fn new(stage: Stage) -> Self {
        Self {
            key: Key::here(),
            stage,
            pressed: None,
            on_decide: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_decide(mut self, on_decide: impl Fn(Decision) + 'static) -> Self {
        self.on_decide = Callback::new(on_decide);
        self
    }
}

impl RenderOnce for PullRequest {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            stage,
            pressed,
            on_decide,
            ..
        } = self;

        let is_asking = stage == Stage::Asking;
        let face = view_key_of(is_asking);
        let faces = use_swap(window, cx, &face, |face: &&'static str| *face);
        let rows = faces.rows();

        html::tag()
            .look(section_look())
            .role(Role::Region)
            .data("request", true)
            .tabindex(-1)
            .aria_label("Request to open a pull request")
            .child(AnimatedSize::new().children(rows.into_iter().map(|row| {
                FaceRow::new(row.presence)
                    .key(row.key)
                    .content(face_content_of(row.item, stage, pressed, on_decide.clone()))
            })))
    }
}
