use gpui::Role;
use ndekoui_gpui::icons::{CalendarIcon, FileTextIcon, HeadphonesIcon, ImageIcon, InboxIcon};
use ndekoui_gpui::prelude::*;

use crate::components::core::magnified_doc::{
    MagnifiedDoc, MagnifiedDocDock, MagnifiedDocImage, MagnifiedDocItem, MagnifiedDocPanel,
    MagnifiedDocStage,
};
use crate::components::ui::avatar::Avatar;

#[derive(Clone)]
struct Message {
    from: &'static str,
    subject: &'static str,
    time: &'static str,
}

const MESSAGES: [Message; 3] = [
    Message {
        from: "Ines Laurent",
        subject: "Cabin list for the coast trip",
        time: "09:12",
    },
    Message {
        from: "Tomas Reyes",
        subject: "Ferry times changed on Friday",
        time: "08:40",
    },
    Message {
        from: "Amara Diallo",
        subject: "Photos from the north ridge",
        time: "Mon",
    },
];

const AGENDA: [(&str, &str); 3] = [
    ("08:30", "Leave the harbour"),
    ("12:00", "Lunch at the ridge hut"),
    ("18:45", "Sunset at the dunes"),
];

fn panel_look() -> Look {
    Look::new()
        .flex()
        .h_full()
        .flex_col()
        .gap_4()
        .p_6()
        .pb(rems(7.0))
}

fn panel_title_look() -> Look {
    Look::new()
        .text_color(theme().foreground)
        .text_sm()
        .line_height(rems(1.25))
        .font_weight(FontWeight::MEDIUM)
}

const PACKING_NOTES: &str = "Two warm layers for the ridge, the evenings drop to 9 degrees. The last ferry leaves at 20:10, so dinner stays near the harbour. Bring the long lens for the dunes.";

struct NowPlaying {
    key: Key,
}

component!(NowPlaying);

impl NowPlaying {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for NowPlaying {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(panel_look())
            .child(div().look(panel_title_look()).child("Now playing"))
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_3())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .keycap_3d()
                                    .size_12()
                                    .flex()
                                    .flex_col()
                                    .items_center()
                                    .justify_center()
                                    .rounded(theme().radius_lg),
                            )
                            .child(HeadphonesIcon::new().look(Look::new().size_5())),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().foreground)
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Coastline, side B"),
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
                                    .child("Track 4 of 9"),
                            ),
                    ),
            )
    }
}

struct AppDock {
    key: Key,
}

component!(AppDock);

impl AppDock {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AppDock {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        MagnifiedDocDock::new()
            .aria_label("Apps")
            .child(
                MagnifiedDocItem::new()
                    .value("inbox")
                    .label("Inbox")
                    .child(InboxIcon::new()),
            )
            .child(
                MagnifiedDocItem::new()
                    .value("calendar")
                    .label("Calendar")
                    .child(CalendarIcon::new()),
            )
            .child(
                MagnifiedDocItem::new()
                    .value("notes")
                    .label("Notes")
                    .child(FileTextIcon::new()),
            )
            .child(
                MagnifiedDocItem::new()
                    .value("photos")
                    .label("Photos")
                    .child(ImageIcon::new()),
            )
            .child(
                MagnifiedDocItem::new()
                    .value("music")
                    .label("Music")
                    .child(HeadphonesIcon::new()),
            )
    }
}

struct Inbox {
    key: Key,
}

component!(Inbox);

impl Inbox {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Inbox {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(panel_look())
            .child(div().look(panel_title_look()).child("Inbox"))
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_3())
                    .role(Role::List)
                    .children(MESSAGES.iter().map(|message| {
                        div()
                            .id(message.subject)
                            .look(Look::new().flex().items_center().gap_3())
                            .child(Avatar::new().seed(message.from))
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().flex_1().flex_col())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().foreground)
                                                    .truncate()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(message.subject),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(message.from),
                                    ),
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
                                    .child(message.time),
                            )
                    })),
            )
    }
}

pub struct MagnifiedDocWorkspace {
    key: Key,
}

component!(MagnifiedDocWorkspace);
ndekoui_gpui::default_new!(MagnifiedDocWorkspace);

#[allow(dead_code)]
impl MagnifiedDocWorkspace {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for MagnifiedDocWorkspace {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().w_full().max_w(rems(42.0)).px_4().py_8())
            .child(
                MagnifiedDoc::new()
                    .default_value("inbox")
                    .child(
                        MagnifiedDocStage::new()
                            .look(
                                Look::new()
                                    .bg(theme().card)
                                    .ring(theme().hairline, theme().border)
                                    .w_full()
                                    .h_96()
                                    .shadow_css(
                                        &[
                                            BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                                                .blur_radius(px(2.0)),
                                        ],
                                    ),
                            )
                            .child(
                                MagnifiedDocPanel::new().value("inbox").child(Inbox::new()),
                            )
                            .child(
                                MagnifiedDocPanel::new()
                                    .value("calendar")
                                    .child(
                                        div()
                                            .look(panel_look())
                                            .child(
                                                div().look(panel_title_look()).child("Saturday, 14 June"),
                                            )
                                            .child(
                                                div()
                                                    .look(Look::new().flex().flex_col().gap_2())
                                                    .role(Role::List)
                                                    .children(
                                                        AGENDA
                                                            .into_iter()
                                                            .map(|(time, title)| {
                                                                div()
                                                                    .id(title)
                                                                    .look(
                                                                        Look::new()
                                                                            .bg(theme().foreground.opacity(0.04))
                                                                            .flex()
                                                                            .items_center()
                                                                            .gap_3()
                                                                            .rounded(theme().radius_lg)
                                                                            .px_3()
                                                                            .py_2(),
                                                                    )
                                                                    .child(
                                                                        div()
                                                                            .look(
                                                                                Look::new()
                                                                                    .text_color(theme().muted_foreground)
                                                                                    .w_12()
                                                                                    .text_xs()
                                                                                    .line_height(rems(1.0))
                                                                                    .tabular(),
                                                                            )
                                                                            .child(time),
                                                                    )
                                                                    .child(
                                                                        div()
                                                                            .look(
                                                                                Look::new()
                                                                                    .text_color(theme().foreground)
                                                                                    .text_size(px(13.0)),
                                                                            )
                                                                            .child(title),
                                                                    )
                                                            }),
                                                    ),
                                            ),
                                    ),
                            )
                            .child(
                                MagnifiedDocPanel::new()
                                    .value("notes")
                                    .child(
                                        div()
                                            .look(panel_look())
                                            .child(
                                                div().look(panel_title_look()).child("Packing notes"),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .max_w(rems(35.0))
                                                            .text_size(px(13.0))
                                                            .line_height(relative(1.625)),
                                                    )
                                                    .child(PACKING_NOTES),
                                            ),
                                    ),
                            )
                            .child(
                                MagnifiedDocImage::new()
                                    .value("photos")
                                    .src("/images/scenes/scene-03.svg")
                                    .alt("The north ridge at midday"),
                            )
                            .child(
                                MagnifiedDocPanel::new()
                                    .value("music")
                                    .child(NowPlaying::new()),
                            ),
                    )
                    .child(AppDock::new()),
            )
    }
}
