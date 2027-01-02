use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};

const NAMED_COMPANIES: [&str; 3] = ["Tidewell", "Brightmoor Supply", "Mossline"];

const OTHER_COMPANIES: [&str; 5] = [
    "Harbor",
    "Calder Freight",
    "Pinecrest",
    "Solway Books",
    "Oatfield",
];

pub struct CompanyMarkDemo {
    key: Key,
}

component!(CompanyMarkDemo);
ndekoui_gpui::default_new!(CompanyMarkDemo);

#[allow(dead_code)]
impl CompanyMarkDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CompanyMarkDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().flex_col().gap_3().text_size(px(13.0)))
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .role(Role::List)
                    .children(NAMED_COMPANIES.into_iter().map(|company| {
                        div()
                            .id(company)
                            .look(Look::new().flex().items_center().gap_2())
                            .child(CompanyMark::new().seed(company))
                            .child(company)
                    })),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_1p5())
                    .children(OTHER_COMPANIES.into_iter().map(|company| {
                        CompanyMark::new()
                            .key(company)
                            .seed(company)
                            .size(CompanyMarkSize::Lg)
                            .title(company)
                    })),
            )
    }
}
