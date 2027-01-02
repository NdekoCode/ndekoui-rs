use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ArrowLeftIcon, FileTextIcon, LinkIcon, QuoteIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::parts::library::{card_look, enter_look};

fn link_look() -> Look {
    Look::new()
        .text_color(theme().primary_ink)
        .underline()
        .text_decoration_color(theme().primary.opacity(0.3))
        .cursor_pointer()
        .rounded(px(3.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.text_decoration_color(theme().primary))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.3)))
}

fn backlink_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .cursor_pointer()
        .flex_col()
        .gap_1()
        .rounded(theme().radius_md)
        .px_2p5()
        .py_2()
        .text_left()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.04)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn heading_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .items_center()
        .gap_1p5()
        .px_2p5()
        .text_xs()
        .line_height(rems(1.0))
        .tabular()
}

#[derive(Clone, Debug, PartialEq)]
struct Page {
    title: &'static str,
    body: String,
}

#[derive(Clone, Debug, PartialEq)]
struct Part {
    text: String,
    is_link: bool,
}

#[derive(Clone, Debug, PartialEq)]
struct Reference {
    title: &'static str,
    excerpt: String,
}

fn page_of(title: &'static str, body: &str) -> Page {
    Page {
        title,
        body: body.to_string(),
    }
}

fn first_pages() -> Vec<Page> {
    vec![
        page_of(
            "Seed library",
            "Members borrow a packet in spring and return twice as much in autumn. Every packet follows the [[Label format]].\n\nDrying happens in the [[Tool shed]], away from the window.",
        ),
        page_of(
            "Label format",
            "Name, year, plot, and the initials of whoever saved it. Pencil only: ink fades.",
        ),
        page_of(
            "Tool shed",
            "Shelves on the north wall. The key hangs in the greenhouse.\n\nThe top shelf is kept for the [[Seed library]].",
        ),
        page_of(
            "Autumn swap",
            "Tables outside if it is dry. We bring the leftovers of the [[Seed library]] and print one Label format card per table.",
        ),
    ]
}

fn parts_of(body: &str) -> Vec<Part> {
    let mut parts = Vec::new();
    for chunk in body.split("[[") {
        let Some((title, rest)) = chunk.split_once("]]") else {
            parts.push(Part {
                text: chunk.to_string(),
                is_link: false,
            });
            continue;
        };
        parts.push(Part {
            text: title.to_string(),
            is_link: true,
        });
        parts.push(Part {
            text: rest.to_string(),
            is_link: false,
        });
    }
    parts.retain(|part| !part.text.is_empty());
    parts
}

fn link_mark_of(title: &str) -> String {
    ["[[", title, "]]"].concat()
}

fn without_marks(text: &str) -> String {
    text.replace("[[", "").replace("]]", "")
}

fn sentence_with(body: &str, needle: &str) -> Option<String> {
    let mut sentences = body.split_inclusive(['.', '\n']);
    let found = sentences.find(|sentence| sentence.contains(needle))?;
    Some(without_marks(found.trim()))
}

fn backlinks_of(pages: &[Page], title: &str) -> Vec<Reference> {
    let mark = link_mark_of(title);
    let mut references = Vec::new();
    for page in pages {
        let Some(excerpt) = sentence_with(&page.body, &mark) else {
            continue;
        };
        references.push(Reference {
            title: page.title,
            excerpt,
        });
    }
    references
}

fn mentions_of(pages: &[Page], title: &str) -> Vec<Reference> {
    let mark = link_mark_of(title);
    let mut references = Vec::new();
    for page in pages {
        let is_itself = page.title == title;
        let unlinked = page.body.replace(&mark, "");
        let found = sentence_with(&unlinked, title);
        let Some(excerpt) = found.filter(|_| !is_itself) else {
            continue;
        };
        references.push(Reference {
            title: page.title,
            excerpt,
        });
    }
    references
}

fn link_mention(pages: &mut [Page], from: &str, title: &str) {
    let mark = link_mark_of(title);
    let found = pages.iter_mut().find(|page| page.title == from);
    if let Some(page) = found {
        page.body = page.body.replacen(title, &mark, 1);
    }
}

fn body_of(pages: &[Page], title: &str) -> String {
    let found = pages.iter().find(|page| page.title == title);
    found.map(|page| page.body.clone()).unwrap_or_default()
}

fn title_named(text: &str) -> Option<&'static str> {
    let titles = first_pages();
    let found = titles.iter().find(|page| page.title == text);
    found.map(|page| page.title)
}

struct PageBody {
    key: Key,
    body: String,
    on_open: EventHandler<&'static str>,
}

component!(PageBody);

impl PageBody {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            body: String::new(),
            on_open: Callback::new(|_| {}),
        }
    }

    pub fn body(mut self, body: impl Into<String>) -> Self {
        self.body = body.into();
        self
    }

    pub fn on_open(mut self, on_open: impl Fn(&'static str) + 'static) -> Self {
        self.on_open = Callback::new(on_open);
        self
    }
}

fn part_view(index: usize, part: Part, on_open: &EventHandler<&'static str>) -> AnyElement {
    let text = SharedString::from(part.text);
    if !part.is_link {
        return text.into_any_element();
    }
    let title = title_named(&text);
    let on_open = on_open.clone();
    html::button()
        .key(index)
        .look(link_look())
        .on_click(move |_| {
            if let Some(title) = title {
                on_open.call(title);
            }
        })
        .child(text)
        .into_any_element()
}

impl RenderOnce for PageBody {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { body, on_open, .. } = self;

        div()
            .look(Look::new().text_sm().line_height(rems(1.75)))
            .children(body.lines().enumerate().map(|(row, line)| {
                let parts = parts_of(line).into_iter().enumerate();
                html::sentence()
                    .id(row)
                    .look(Look::new().min_h_7())
                    .children(parts.map(|(index, part)| part_view(index, part, &on_open)))
            }))
    }
}

pub struct Notes09 {
    key: Key,
}

component!(Notes09);
ndekoui_gpui::default_new!(Notes09);

#[allow(dead_code)]
impl Notes09 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Notes09 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let pages = use_signal(window, cx, first_pages);
        let trail = use_signal(window, cx, || vec!["Seed library"]);
        let current = trail.read().last().copied().unwrap_or("Seed library");
        let previous = trail.read().iter().rev().nth(1).copied();
        let backlinks = backlinks_of(&pages.read(), current);
        let mentions = mentions_of(&pages.read(), current);
        let open = {
            let trail = trail.clone();
            move |title: &'static str| trail.write().push(title)
        };
        div()
            .look(cn([
                card_look(),
                Look::new().w_full().max_w(rems(32.0)).p_1p5(),
            ]))
            .role(Role::Region)
            .aria_label("Linked notes")
            .child(
                div()
                    .look(Look::new().flex().min_h_72().flex_col().gap_3().p_4())
                    .child(
                        div()
                            .look(Look::new().ml_neg_2().flex().h_8().items_center())
                            .when_some(previous, |parent, previous| {
                                parent.child(
                                    Button::new()
                                        .look(Look::new().text_color(theme().muted_foreground))
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::Sm)
                                        .on_click(move |_| {
                                            trail.write().pop();
                                        })
                                        .child(ArrowLeftIcon::new())
                                        .child(previous),
                                )
                            }),
                    )
                    .child(
                        div()
                            .id(current)
                            .look(cn([enter_look(), Look::new().flex().flex_col().gap_3()]))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_xl()
                                            .line_height(rems(1.75))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .child(current),
                            )
                            .child(
                                PageBody::new()
                                    .body(body_of(&pages.read(), current))
                                    .on_open(open),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.03))
                            .flex()
                            .flex_col()
                            .gap_4()
                            .rounded(theme().radius_lg)
                            .py_3()
                            .px_1p5(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1())
                            .child(
                                div()
                                    .look(heading_look())
                                    .child(LinkIcon::new().look(Look::new().size_3p5()))
                                    .child(count_of(backlinks.len(), "backlink", None)),
                            )
                            .when(backlinks.is_empty(), |parent| {
                                parent.child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .px_2p5()
                                                .py_1()
                                                .text_size(px(13.0)),
                                        )
                                        .child("No note links here yet."),
                                )
                            })
                            .children(backlinks.into_iter().map(|reference| {
                                html::button()
                                    .key(reference.title)
                                    .look(backlink_look())
                                    .on_click({
                                        let open = open.clone();
                                        let reference = reference.clone();
                                        move |_| open(reference.title)
                                    })
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .items_center()
                                                    .gap_1p5()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(
                                                FileTextIcon::new().look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .size_3p5(),
                                                ),
                                            )
                                            .child(reference.title),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .line_clamp(2)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(reference.excerpt.clone()),
                                    )
                            })),
                    )
                    .when(!mentions.is_empty(), |parent| {
                        parent.child(
                            div()
                                .look(Look::new().flex().flex_col().gap_1())
                                .child(
                                    div()
                                        .look(heading_look())
                                        .child(QuoteIcon::new().look(Look::new().size_3p5()))
                                        .child("Mentioned without a link"),
                                )
                                .children(mentions.into_iter().map(|reference| {
                                    div()
                                        .id(reference.title)
                                        .look(
                                            Look::new()
                                                .flex()
                                                .items_center()
                                                .gap_3()
                                                .px_2p5()
                                                .py_1p5(),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .flex()
                                                        .min_w_0()
                                                        .flex_1()
                                                        .flex_col()
                                                        .gap_0p5(),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .truncate()
                                                                .text_size(px(13.0))
                                                                .font_weight(FontWeight::MEDIUM),
                                                        )
                                                        .child(reference.title),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_color(
                                                                    theme().muted_foreground,
                                                                )
                                                                .line_clamp(2)
                                                                .text_xs()
                                                                .line_height(rems(1.0)),
                                                        )
                                                        .child(reference.excerpt.clone()),
                                                ),
                                        )
                                        .child(
                                            Button::new()
                                                .variant(ButtonVariant::Outline)
                                                .size(ButtonSize::Sm)
                                                .on_click({
                                                    let current = current;
                                                    let pages = pages.clone();
                                                    move |_| {
                                                        link_mention(
                                                            &mut pages.write(),
                                                            reference.title,
                                                            current,
                                                        )
                                                    }
                                                })
                                                .child("Link it"),
                                        )
                                })),
                        )
                    }),
            )
    }
}
