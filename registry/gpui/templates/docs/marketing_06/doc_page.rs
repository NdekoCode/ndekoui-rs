use gpui::{ClickEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::lib::recipes::focus_ring;
use crate::components::ui::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator,
};

use super::data::SAMPLE_NOTE;
use super::doc_blocks::DocBlocks;
use super::heading_id_of;
use super::install::InstallControls;
use super::on_this_page::OnThisPage;
use super::page_footer::PageFooter;
use super::pages::{DocPage as DocPageContent, PageId, Section};

fn heading_look() -> Look {
    Look::new()
        .rounded(theme().radius_sm)
        .text_xl()
        .line_height(rems(1.75))
        .font_weight(FontWeight::SEMIBOLD)
        .balance()
}

fn section_of(
    window: &mut Window,
    cx: &mut App,
    section: &'static Section,
    base_id: &str,
    install: InstallControls,
    on_open_page: EventHandler<PageId>,
) -> AnyElement {
    let id = heading_id_of(base_id, section.id);
    let look = cn([heading_look(), focus_ring()]);
    div()
        .id(section.id)
        .look(Look::new().flex().flex_col().gap_4())
        .child(
            html::tag()
                .look(look)
                .id(id)
                .data("heading", true)
                .data(format!("heading={}", section.id), true)
                .tabindex(-1)
                .child(section.title),
        )
        .children(
            DocBlocks::new(section.blocks, install)
                .on_open_page(move |event| on_open_page.call(event))
                .roots(window, cx),
        )
        .into_any_element()
}

pub struct DocPage {
    key: Key,
    page: &'static DocPageContent,
    active_id: &'static str,
    pressed: Option<&'static str>,
    install: InstallControls,
    base_id: String,
    on_jump: EventHandler<&'static str>,
    on_open_page: EventHandler<PageId>,
    on_open_home: EventHandler<()>,
}

component!(DocPage);

#[allow(dead_code)]
impl DocPage {
    #[track_caller]
    pub fn new(page: &'static DocPageContent, install: InstallControls) -> Self {
        Self {
            key: Key::here(),
            page,
            active_id: "",
            pressed: None,
            install,
            base_id: String::new(),
            on_jump: Callback::new(|_| {}),
            on_open_page: Callback::new(|_| {}),
            on_open_home: Callback::new(|_| {}),
        }
    }

    pub fn active_id(mut self, active_id: &'static str) -> Self {
        self.active_id = active_id;
        self
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn base_id(mut self, base_id: impl Into<String>) -> Self {
        self.base_id = base_id.into();
        self
    }

    pub fn on_jump(mut self, on_jump: impl Fn(&'static str) + 'static) -> Self {
        self.on_jump = Callback::new(on_jump);
        self
    }

    pub fn on_open_page(mut self, on_open_page: impl Fn(PageId) + 'static) -> Self {
        self.on_open_page = Callback::new(on_open_page);
        self
    }

    pub fn on_open_home(mut self, on_open_home: impl Fn(()) + 'static) -> Self {
        self.on_open_home = Callback::new(on_open_home);
        self
    }
}

impl RenderOnce for DocPage {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            page,
            active_id,
            pressed,
            install,
            base_id,
            on_jump,
            on_open_page,
            on_open_home,
            ..
        } = self;

        let open_home = move |_: ClickEvent| {
            prevent_default();
            on_open_home.call(());
        };
        div()
            .look(
                Look::new()
                    .mx_auto()
                    .grid()
                    .grid_cols(1)
                    .max_w(rems(64.0))
                    .gap_10()
                    .px_4()
                    .py_8()
                    .at_container(px(672.0), |look| look.px_8())
                    .at_container(px(1024.0), |look| {
                        look.grid_columns(&[Track::Fr(1.0), Track::Rem(11.0)])
                    }),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_col().gap_10())
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_4())
                            .child(
                                Breadcrumb::new().child(
                                    BreadcrumbList::new()
                                        .child(
                                            BreadcrumbItem::new().child(
                                                BreadcrumbLink::new()
                                                    .href("#home")
                                                    .on_click(open_home)
                                                    .child("Docs"),
                                            ),
                                        )
                                        .child(BreadcrumbSeparator::new())
                                        .child(BreadcrumbItem::new().child(page.category))
                                        .child(BreadcrumbSeparator::new())
                                        .child(
                                            BreadcrumbItem::new()
                                                .child(BreadcrumbPage::new().child(page.title)),
                                        ),
                                ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_2xl()
                                            .line_height(rems(2.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .balance()
                                            .at_container(px(384.0), |look| {
                                                look.text_3xl().line_height(rems(2.25))
                                            }),
                                    )
                                    .child(page.title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_base()
                                            .line_height(rems(1.75)),
                                    )
                                    .child(page.lead),
                            ),
                    )
                    .children(page.sections.iter().map(|section| {
                        section_of(
                            window,
                            cx,
                            section,
                            &base_id,
                            install.clone(),
                            on_open_page.clone(),
                        )
                    }))
                    .child(
                        PageFooter::new(page.id)
                            .when_some(pressed, |parent, pressed| parent.pressed(pressed))
                            .on_open(move |event| on_open_page.call(event)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(SAMPLE_NOTE),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .hidden()
                            .at_container(px(1024.0), |look| look.block()),
                    )
                    .role(Role::Complementary)
                    .child(
                        div().look(Look::new().sticky().top_6()).child(
                            OnThisPage::new(page.sections)
                                .active_id(active_id)
                                .base_id(base_id.clone())
                                .on_jump(move |event| on_jump.call(event)),
                        ),
                    ),
            )
    }
}
