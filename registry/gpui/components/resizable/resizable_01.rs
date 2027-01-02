use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ArchiveIcon, InboxIcon, MailOpenIcon, PanelLeftIcon, SendIcon};
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_is_narrow::use_is_narrow;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::resizable::{
    PanelRule, ResizableGroup, ResizableHandle, ResizablePanel, use_panels,
};

fn frame_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .h(rems(26.0))
        .w_full()
        .min_w_0()
        .max_w(rems(56.0))
        .flex_col()
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn entry_look() -> Look {
    Look::new()
        .flex()
        .h_8()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .rounded(theme().radius_md)
        .px_2()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .focus_visible(|look| look.bg(theme().foreground.opacity(0.06)))
}

fn letter_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .cursor_pointer()
        .flex_col()
        .gap_0p5()
        .rounded(theme().radius_lg)
        .px_2p5()
        .py_2()
        .text_left()
        .transition(Moves::COLORS, 150, Curve::Default)
        .focus_visible(|look| look.bg(theme().foreground.opacity(0.06)))
}

fn on_look() -> Look {
    Look::new().bg(theme().foreground.opacity(0.07))
}

fn off_look() -> Look {
    Look::new().hover(|look| look.bg(theme().foreground.opacity(0.03)))
}

const PANELS: [PanelRule; 3] = [
    PanelRule::new(20.0).min(14.0).max(30.0).collapses_to(0.0),
    PanelRule::new(34.0).min(24.0).max(50.0),
    PanelRule::new(46.0).min(30.0),
];

const FOLDER_PANEL: usize = 0;

const ROOM_FOR_FOLDERS_REM: f64 = 32.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Folder {
    Inbox,
    Sent,
    Archive,
}

const FOLDERS: [(Folder, &str); 3] = [
    (Folder::Inbox, "Inbox"),
    (Folder::Sent, "Sent"),
    (Folder::Archive, "Archive"),
];

#[derive(Clone, Copy, Debug, PartialEq)]
struct Letter {
    id: u32,
    folder: Folder,
    from: &'static str,
    subject: &'static str,
    body: &'static str,
    time: &'static str,
}

const LETTERS: [Letter; 5] = [
    Letter {
        id: 1,
        folder: Folder::Inbox,
        from: "Amara Lindqvist",
        subject: "Greenhouse glass, second delivery",
        body: "The second crate arrived with all forty panes intact. I stacked them behind the shed, away from the path. We can start on the north wall as soon as the frame is painted.",
        time: "09:42",
    },
    Letter {
        id: 2,
        folder: Folder::Inbox,
        from: "Teo Marchetti",
        subject: "Seeds for the spring beds",
        body: "I put aside chard, borage and two kinds of beans. Tell me if you still want the climbing roses, the nursery keeps them until Friday.",
        time: "08:15",
    },
    Letter {
        id: 3,
        folder: Folder::Inbox,
        from: "Noor Haddad",
        subject: "Water meter reading",
        body: "The meter shows 418. Please send it to the town before the end of the month so that the estimate is corrected.",
        time: "Tue",
    },
    Letter {
        id: 4,
        folder: Folder::Sent,
        from: "You",
        subject: "Paint for the frame",
        body: "Dark green, matt, two litres. The old tin number is on the back of the invoice.",
        time: "Mon",
    },
    Letter {
        id: 5,
        folder: Folder::Archive,
        from: "Amara Lindqvist",
        subject: "Greenhouse glass, first delivery",
        body: "Two panes were cracked. The supplier replaces them with the second crate, free of charge.",
        time: "2 May",
    },
];

fn letters_in(letters: &[Letter], folder: Folder) -> Vec<Letter> {
    let kept = letters.iter().filter(|letter| letter.folder == folder);
    kept.copied().collect()
}

fn tone_of(is_on: bool) -> Look {
    if is_on {
        return on_look();
    }
    off_look()
}

fn toggle_label_of(is_collapsed: bool) -> &'static str {
    if is_collapsed {
        return "Show the folders";
    }
    "Hide the folders"
}

fn move_label_of(folder: Folder) -> &'static str {
    match folder {
        Folder::Archive => "Move to the inbox",
        _ => "Archive",
    }
}

fn next_folder_of(folder: Folder) -> Folder {
    match folder {
        Folder::Archive => Folder::Inbox,
        _ => Folder::Archive,
    }
}

fn moved(letters: &mut [Letter], id: u32) {
    let found = letters.iter_mut().find(|letter| letter.id == id);
    if let Some(letter) = found {
        letter.folder = next_folder_of(letter.folder);
    }
}

fn folder_icon_of(folder: Folder) -> AnyElement {
    let look = Look::new()
        .text_color(theme().muted_foreground)
        .size_4()
        .flex_shrink_0();
    match folder {
        Folder::Inbox => InboxIcon::new().look(look).into_any_element(),
        Folder::Sent => SendIcon::new().look(look).into_any_element(),
        Folder::Archive => ArchiveIcon::new().look(look).into_any_element(),
    }
}

pub struct Resizable01 {
    key: Key,
}

component!(Resizable01);
ndekoui_gpui::default_new!(Resizable01);

#[allow(dead_code)]
impl Resizable01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Resizable01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let layout = use_panels(window, cx, &PANELS);
        let frame = use_is_narrow(window, cx, ROOM_FOR_FOLDERS_REM);
        use_effect(window, cx, {
            let frame = frame.clone();
            let layout = layout.clone();
            move || {
                if frame.is_narrow() {
                    layout.fold(FOLDER_PANEL);
                }
            }
        });
        let letters = use_signal(window, cx, || LETTERS.to_vec());
        let folder = use_signal(window, cx, || Folder::Inbox);
        let open_id = use_signal(window, cx, || 1_u32);
        let listed = letters_in(&letters.read(), folder());
        let opened = listed.iter().find(|letter| letter.id == open_id()).copied();
        let is_empty = listed.is_empty();
        let count_in = {
            let letters = letters.clone();
            move |folder: Folder| letters_in(&letters.read(), folder).len()
        };
        let toggle_label = toggle_label_of(layout.is_collapsed(FOLDER_PANEL));
        div()
            .look(frame_look())
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.02))
                            .flex()
                            .h_11()
                            .flex_shrink_0()
                            .items_center()
                            .gap_2()
                            .px_2(),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label(toggle_label)
                            .on_click({
                                let layout = layout.clone();
                                move |_| layout.toggle(FOLDER_PANEL)
                            })
                            .child(PanelLeftIcon::new()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .truncate()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Garden association mail"),
                    ),
            )
            .child(
                ResizableGroup::new()
                    .look(Look::new().flex_1())
                    .layout(layout)
                    .child(
                        ResizablePanel::new()
                            .index(0)
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .min_w(rems(7.0))
                                            .flex_col()
                                            .gap_0p5()
                                            .p_2(),
                                    )
                                    .role(Role::Navigation)
                                    .aria_label("Folders")
                                    .children(
                                        FOLDERS
                                            .into_iter()
                                            .map(|(value, name)| {
                                                html::button()
                                                    .key(name)
                                                    .look(cn([entry_look(), tone_of(folder() == value)]))
                                                    .when(
                                                        folder() == value,
                                                        |parent| parent.aria_current("true"),
                                                    )
                                                    .on_click({
                                                        let folder = folder.clone();
                                                        let value = value.clone();
                                                        move |_| folder.set(value)
                                                    })
                                                    .child(folder_icon_of(value))
                                                    .child(
                                                        div()
                                                            .look(Look::new().min_w_0().flex_1().truncate().text_left())
                                                            .child(name),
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
                                                            .child(count_in(value).to_string()),
                                                    )
                                            }),
                                    ),
                            ),
                    )
                    .child(ResizableHandle::new().index(0).label("Width of the folders"))
                    .child(
                        ResizablePanel::new()
                            .look(Look::new().overflow_y_scroll())
                            .index(1)
                            .when(
                                is_empty,
                                |parent| {
                                    parent
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .p_4()
                                                        .text_center()
                                                        .text_xs()
                                                        .line_height(rems(1.0)),
                                                )
                                                .child("No letter in this folder."),
                                        )
                                },
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_0p5().p_2())
                                    .role(Role::List)
                                    .children(
                                        listed
                                            .into_iter()
                                            .map(|letter| {
                                                div()
                                                    .id(letter.id.to_string())
                                                    .child(
                                                        html::button()
                                                            .look(cn([letter_look(), tone_of(open_id() == letter.id)]))
                                                            .aria_pressed(open_id() == letter.id)
                                                            .on_click({
                                                                let letter = letter.clone();
                                                                let open_id = open_id.clone();
                                                                move |_| open_id.set(letter.id)
                                                            })
                                                            .child(
                                                                div()
                                                                    .look(Look::new().flex().items_baseline().gap_2())
                                                                    .child(
                                                                        div()
                                                                            .look(
                                                                                Look::new()
                                                                                    .min_w_0()
                                                                                    .flex_1()
                                                                                    .truncate()
                                                                                    .text_size(px(13.0))
                                                                                    .font_weight(FontWeight::MEDIUM),
                                                                            )
                                                                            .child(letter.from),
                                                                    )
                                                                    .child(
                                                                        div()
                                                                            .look(
                                                                                Look::new()
                                                                                    .text_color(theme().muted_foreground)
                                                                                    .flex_shrink_0()
                                                                                    .text_xs()
                                                                                    .line_height(rems(1.0))
                                                                                    .tabular(),
                                                                            )
                                                                            .child(letter.time),
                                                                    ),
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
                                                                    .child(letter.subject),
                                                            ),
                                                    )
                                            }),
                                    ),
                            ),
                    )
                    .child(
                        ResizableHandle::new()
                            .index(1)
                            .label("Width of the list")
                            .with_grip(true),
                    )
                    .child(
                        ResizablePanel::new()
                            .look(Look::new().overflow_y_scroll())
                            .index(2)
                            .map(|parent| {
                                if let Some(letter) = opened {
                                    return parent
                                        .child(
                                            div()
                                                .look(Look::new().flex().flex_col().gap_4().p_4())
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .flex()
                                                                .flex_col()
                                                                .items_start()
                                                                .gap_2p5()
                                                                .sm(|look| look.flex_row().items_center()),
                                                        )
                                                        .child(
                                                            Avatar::new()
                                                                .look(Look::new().size_8().flex_shrink_0())
                                                                .seed(letter.from),
                                                        )
                                                        .child(
                                                            div()
                                                                .look(Look::new().w_full().min_w_0().flex_1())
                                                                .child(
                                                                    div()
                                                                        .look(
                                                                            Look::new()
                                                                                .text_sm()
                                                                                .line_height(rems(1.25))
                                                                                .font_weight(FontWeight::MEDIUM)
                                                                                .balance(),
                                                                        )
                                                                        .child(letter.subject),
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
                                                                        .child(letter.from),
                                                                ),
                                                        ),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new().text_size(px(13.0)).line_height(relative(1.625)),
                                                        )
                                                        .child(letter.body),
                                                )
                                                .child(
                                                    Button::new()
                                                        .look(Look::new().w_fit())
                                                        .variant(ButtonVariant::Outline)
                                                        .on_click({
                                                            let letter = letter.clone();
                                                            move |_| moved(&mut letters.write(), letter.id)
                                                        })
                                                        .child(move_label_of(letter.folder)),
                                                ),
                                        );
                                }
                                parent
                                    .child(
                                        EmptyState::new()
                                            .title("No letter open")
                                            .description("Pick one in the list to read it here.")
                                            .icon(MailOpenIcon::new().into_any_element()),
                                    )
                            }),
                    ),
            )
            .child(frame.probe())
    }
}
