use gpui::{Pixels, Role, Size};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{FileArchiveIcon, FileSpreadsheetIcon, FileTextIcon, ImageIcon};
use ndekoui_gpui::paint;
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::lib::demonstration::{PRESS_LEAD_MS, use_press};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::live_region::LiveRegion;

use super::parts::pressed_shape::pressed_shape_of;
use super::parts::use_card_demo::use_card_demo;
use super::parts::use_peek::{use_hover, use_peek};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FolderFileKind {
    Document,
    Image,
    Sheet,
    Archive,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FolderFile {
    pub id: &'static str,
    pub name: &'static str,
    pub kind: FolderFileKind,
    pub size: &'static str,
}

fn folder_look() -> Look {
    Look::new()
        .group("folder")
        .relative()
        .mt_10()
        .block()
        .h(rems(7.0))
        .w_40()
        .flex_shrink_0()
        .cursor_pointer()
        .rounded(theme().radius_lg)
        .transition(Moves::MOVE, 150, Curve::OutStrong)
        .focus_visible(|look| {
            look.ring(px(2.0), theme().ring)
                .ring_offset(px(4.0), theme().background)
        })
        .active(|look| look.scale(0.97))
}

fn back_fill_look() -> Look {
    Look::new().bg(mix(theme().primary, theme().card, 0.32))
}

fn tab_look() -> Look {
    Look::new()
        .absolute()
        .left_0()
        .top_0()
        .h_5()
        .w_16()
        .rounded_t(theme().radius_md)
}

fn back_look() -> Look {
    Look::new()
        .absolute()
        .left_0()
        .right_0()
        .top_3()
        .bottom_0()
        .rounded(theme().radius_lg)
        .rounded_tl_none()
}

fn sheet_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .absolute()
        .left_6()
        .right_6()
        .bottom_3()
        .flex()
        .h(rems(4.5))
        .origin(0.5, 1.0)
        .flex_col()
        .gap_1p5()
        .rounded(theme().radius_md)
        .p_2p5()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .transition(Moves::MOVE, 300, Curve::OutStrong)
}

const SHEETS: [(&str, fn() -> Look); 3] = [
    ("left", || {
        Look::new()
            .translate(rems(-0.375), rems(-0.5))
            .rotate(-3.0)
            .group_data("folder", "fanned=true", |look| {
                look.translate(rems(-2.5), rems(-2.25)).rotate(-12.0)
            })
    }),
    ("right", || {
        Look::new()
            .translate(rems(0.375), rems(-0.5))
            .rotate(3.0)
            .transition_delay(80)
            .group_data("folder", "fanned=true", |look| {
                look.translate(rems(2.5), rems(-2.25)).rotate(12.0)
            })
    }),
    ("middle", || {
        Look::new()
            .translate_y(rems(-0.75))
            .transition_delay(40)
            .group_data("folder", "fanned=true", |look| look.translate_y(rems(-3.0)))
    }),
];

fn flap_look() -> Look {
    Look::new()
        .absolute()
        .left_0()
        .right_0()
        .bottom_0()
        .flex()
        .h(rems(4.75))
        .origin(0.5, 1.0)
        .flex_col()
        .items_start()
        .justify_end()
        .p_3()
        .text_left()
}

/// The front of the folder. Fanned, it leans towards the eye: its top is wider than its foot.
fn flap_paper() -> impl IntoElement {
    let look = Look::new()
        .absolute()
        .inset(px(-FLAP_ROOM))
        .z(-1)
        .transition(Moves::SIZE, 300, Curve::OutStrong)
        .group_data("folder", "fanned=true", |look| {
            look.left(px(-FLAP_ROOM - FLAP_LEAN))
                .right(px(-FLAP_ROOM - FLAP_LEAN))
        });
    div()
        .look(look)
        .child(paint::picture(|size, _| flap_svg(size)))
}

fn flap_svg(size: Size<Pixels>) -> String {
    let whole_width = f32::from(size.width);
    let whole_height = f32::from(size.height);
    let width = whole_width - FLAP_ROOM * 2.0;
    let height = whole_height - FLAP_ROOM * 2.0;
    let lean = ((width - FLAP_WIDTH) / 2.0).max(0.0);
    let radius = f32::from(theme().radius_lg);
    let near_top = lean * radius / height;
    let near_foot = lean - near_top;
    let top_right = width - radius;
    let foot_left = lean + radius;
    let foot_right = width - lean - radius;
    let foot = height - radius;
    let right_near_top = width - near_top;
    let right_near_foot = width - near_foot;
    let right_corner = width - lean;
    let path = format!(
        "M{near_top} {radius}Q0 0 {radius} 0H{top_right}Q{width} 0 {right_near_top} {radius}L{right_near_foot} {foot}Q{right_corner} {height} {foot_right} {height}H{foot_left}Q{lean} {height} {near_foot} {foot}Z"
    );
    let fill = paint::hex(mix(theme().primary, theme().card, 0.14));
    let line = paint::hex(theme().primary);
    // Half of the line is under the paper.
    let line_width = f32::from(theme().hairline) * 2.0;
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{whole_width}" height="{whole_height}" viewBox="-{FLAP_ROOM} -{FLAP_ROOM} {whole_width} {whole_height}"><path d="{path}" fill="none" stroke="{line}" stroke-opacity="0.3" stroke-width="{line_width}"/><path d="{path}" fill="{fill}"/></svg>"#
    )
}

const FLAP_WIDTH: f32 = 160.0;

/// How far each end of the top goes out when the flap leans.
const FLAP_LEAN: f32 = 5.0;

/// Room around the flap for its outline.
const FLAP_ROOM: f32 = 1.0;

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

const FOLDER_NAME: &str = "Brand kit";

fn file_count_of(count: usize) -> String {
    if count == 0 {
        return "No files".to_string();
    }
    if count == 1 {
        return "1 file".to_string();
    }
    format!("{count} files")
}

fn kind_icon_of(kind: FolderFileKind) -> AnyElement {
    match kind {
        FolderFileKind::Document => FileTextIcon::new().into_any_element(),
        FolderFileKind::Image => ImageIcon::new().into_any_element(),
        FolderFileKind::Sheet => FileSpreadsheetIcon::new().into_any_element(),
        FolderFileKind::Archive => FileArchiveIcon::new().into_any_element(),
    }
}

struct Sheet {
    key: Key,
    pose: Look,
}

component!(Sheet);

impl Sheet {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            pose: Look::new(),
        }
    }

    pub fn pose(mut self, pose: Look) -> Self {
        self.pose = pose;
        self
    }
}

impl RenderOnce for Sheet {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { pose, .. } = self;

        let looks = cn([sheet_look(), pose]);
        div()
            .look(looks)
            .data("aria-hidden", true)
            .child(
                div().look(
                    Look::new()
                        .bg(theme().foreground.opacity(0.1))
                        .h_1()
                        .w_3_4()
                        .rounded_full(),
                ),
            )
            .child(
                div().look(
                    Look::new()
                        .bg(theme().foreground.opacity(0.1))
                        .h_1()
                        .rounded_full(),
                ),
            )
            .child(
                div().look(
                    Look::new()
                        .bg(theme().foreground.opacity(0.1))
                        .h_1()
                        .w_1_2()
                        .rounded_full(),
                ),
            )
    }
}

struct FileList {
    key: Key,
    files: Vec<FolderFile>,
}

component!(FileList);

impl FileList {
    #[track_caller]
    pub fn new(files: Vec<FolderFile>) -> Self {
        Self {
            key: Key::here(),
            files,
        }
    }
}

impl RenderOnce for FileList {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { files, .. } = self;

        if files.is_empty() {
            return div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .py_3()
                        .text_center()
                        .text_size(px(13.0)),
                )
                .child("This folder is empty")
                .into_any_element();
        }
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.03))
                    .flex()
                    .flex_col()
                    .rounded(theme().radius_lg)
                    .p_1(),
            )
            .role(Role::List)
            .children(files.into_iter().map(|file| {
                div()
                    .id(file.id)
                    .look(
                        Look::new()
                            .flex()
                            .h_9()
                            .items_center()
                            .gap_2p5()
                            .px_2()
                            .text_size(px(13.0)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .keycap_3d()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .size_6()
                                    .flex_shrink_0()
                                    .items_center()
                                    .justify_center()
                                    .rounded(theme().radius_md)
                                    .svg_look(|look| look.size_3p5()),
                            )
                            .child(kind_icon_of(file.kind)),
                    )
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1().truncate())
                            .child(file.name),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(file.size),
                    )
            }))
            .into_any_element()
    }
}

struct FolderCard {
    key: Key,
    name: String,
    files: Vec<FolderFile>,
    is_open: bool,
    on_open_change: EventHandler<bool>,
    is_fanned: bool,
    is_pressed: bool,
    look: Option<Look>,
}

component!(FolderCard);

impl FolderCard {
    #[track_caller]
    pub fn new(files: Vec<FolderFile>) -> Self {
        Self {
            key: Key::here(),
            name: String::new(),
            files,
            is_open: false,
            on_open_change: Callback::new(|_| {}),
            is_fanned: false,
            is_pressed: false,
            look: None,
        }
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    pub fn is_open(mut self, is_open: bool) -> Self {
        self.is_open = is_open;
        self
    }

    pub fn on_open_change(mut self, on_open_change: impl Fn(bool) + 'static) -> Self {
        self.on_open_change = Callback::new(on_open_change);
        self
    }

    pub fn is_fanned(mut self, is_fanned: bool) -> Self {
        self.is_fanned = is_fanned;
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for FolderCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            name,
            files,
            is_open,
            on_open_change,
            is_fanned,
            is_pressed,
            look,
            ..
        } = self;

        let list_id = use_id(window, cx);
        let peek = use_peek(window, cx);
        let is_held_open = is_fanned || is_open;
        let shows_fan = peek.is_peeking() || is_held_open;
        let file_count = file_count_of(files.len());
        let caller_looks = look.unwrap_or_default();
        let looks = cn([
            Look::new()
                .flex()
                .w_full()
                .flex_col()
                .items_center()
                .gap_4(),
            caller_looks,
        ]);
        let pressed_shape = pressed_shape_of(is_pressed);
        let own_folder_look = cn([folder_look(), pressed_shape]);
        let own_tab_look = cn([tab_look(), back_fill_look()]);
        let own_back_look = cn([back_look(), back_fill_look()]);
        div()
            .look(looks)
            .child(
                html::button()
                    .look(own_folder_look)
                    .aria_expanded(is_open)
                    .data("fanned=true", shows_fan)
                    .on_click({
                        let is_open = is_open.clone();
                        move |_| on_open_change.call(!is_open)
                    })
                    .on_pointer_enter({
                        let peek = peek.clone();
                        move |event| peek.hover.starts(&event)
                    })
                    .on_pointer_leave({
                        let peek = peek.clone();
                        move |_| peek.hover.ends()
                    })
                    .on_focus({
                        let peek = peek.clone();
                        move |_| peek.focus_enters()
                    })
                    .on_blur(move |_| peek.focus_leaves())
                    .child(div().look(own_tab_look).data("aria-hidden", true))
                    .child(div().look(own_back_look).data("aria-hidden", true))
                    .children(
                        SHEETS
                            .into_iter()
                            .map(|(id, pose)| Sheet::new().key(id).pose(pose())),
                    )
                    .child(
                        div()
                            .look(flap_look())
                            .child(flap_paper())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .max_w_full()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(name),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().foreground.opacity(0.7))
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .child(file_count),
                            ),
                    ),
            )
            .child(
                Fold::new()
                    .look(Look::new().self_stretch())
                    .open(is_open)
                    .id(list_id)
                    .child(FileList::new(files)),
            )
    }
}

fn folder_files() -> Vec<FolderFile> {
    vec![
        FolderFile {
            id: "logo",
            name: "Logo, primary.svg",
            kind: FolderFileKind::Image,
            size: "48 KB",
        },
        FolderFile {
            id: "type",
            name: "Type scale.pdf",
            kind: FolderFileKind::Document,
            size: "1.2 MB",
        },
        FolderFile {
            id: "press",
            name: "Press sheet.xlsx",
            kind: FolderFileKind::Sheet,
            size: "310 KB",
        },
        FolderFile {
            id: "photos",
            name: "Launch photos.zip",
            kind: FolderFileKind::Archive,
            size: "86 MB",
        },
        FolderFile {
            id: "voice",
            name: "Voice and tone.pdf",
            kind: FolderFileKind::Document,
            size: "640 KB",
        },
    ]
}

fn announcement_of(is_open: bool) -> String {
    if is_open {
        let count = folder_files().len();
        let file_count = file_count_of(count);
        return format!("{FOLDER_NAME} open, {file_count}");
    }
    format!("{FOLDER_NAME} closed")
}

pub struct Card08 {
    key: Key,
}

component!(Card08);
ndekoui_gpui::default_new!(Card08);

#[allow(dead_code)]
impl Card08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Card08 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_open = use_signal(window, cx, || true);
        let is_fanned = use_signal(window, cx, || false);
        let announcement = use_signal(window, cx, String::new);
        let (pressed, press) = use_press::<()>(window, cx);
        let hover = use_hover(window, cx);
        let is_hovered = hover.is_hovered();
        let demo = use_card_demo(
            window,
            cx,
            vec![
                AutoplayStep::new(2400.0, {
                    let press = press.clone();
                    move || press.call(())
                }),
                AutoplayStep::new(PRESS_LEAD, {
                    let is_open = is_open.clone();
                    move || is_open.set(false)
                }),
                AutoplayStep::new(1500.0, {
                    let is_fanned = is_fanned.clone();
                    move || is_fanned.set(true)
                }),
                AutoplayStep::new(1400.0, move || press.call(())),
                AutoplayStep::new(PRESS_LEAD, {
                    let is_open = is_open.clone();
                    move || is_open.set(true)
                }),
                AutoplayStep::new(400.0, {
                    let is_fanned = is_fanned.clone();
                    move || is_fanned.set(false)
                }),
            ],
            AutoplayOptions::new()
                .loop_after(2000.0)
                .on_reset({
                    let is_fanned = is_fanned.clone();
                    let is_open = is_open.clone();
                    move || {
                        is_open.set(true);
                        is_fanned.set(false);
                    }
                })
                .enabled(!is_hovered),
        );
        let open_from_folder = {
            let announcement = announcement.clone();
            let is_open = is_open.clone();
            move |next_is_open: bool| {
                is_open.set(next_is_open);
                let message = announcement_of(next_is_open);
                announcement.set(message);
            }
        };
        let holds_demo_pose = demo.is_autoplaying() || is_hovered;
        let is_demo_fanned = is_fanned() && holds_demo_pose;
        let is_pressed = pressed().is_some();
        html::tag()
            .look(cn([
                Look::new().min_h(rems(22.25)).w_full().max_w_80(),
                Look::new().min_h(demo.kept.min_height()),
            ]))
            .on_pointer_enter({
                let hover = hover.clone();
                move |event| hover.starts(&event)
            })
            .on_pointer_leave(move |_| hover.ends())
            .child(
                FolderCard::new(folder_files())
                    .name(FOLDER_NAME)
                    .is_open(is_open())
                    .on_open_change(open_from_folder)
                    .is_fanned(is_demo_fanned)
                    .is_pressed(is_pressed),
            )
            .child(LiveRegion::new().message(announcement()))
            .child(demo.autoplay.probe())
            .child(demo.kept.probe())
    }
}
