use dioxus::prelude::*;

use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};

const NAMED_COMPANIES: [&str; 3] = ["Tidewell", "Brightmoor Supply", "Mossline"];

const OTHER_COMPANIES: [&str; 5] = [
    "Harbor",
    "Calder Freight",
    "Pinecrest",
    "Solway Books",
    "Oatfield",
];

#[component]
pub fn CompanyMarkDemo() -> Element {
    rsx! {
        div { class: "flex flex-col gap-3 text-[13px]",
            ul { class: "flex flex-col gap-2",
                for company in NAMED_COMPANIES {
                    li { key: "{company}", class: "flex items-center gap-2",
                        CompanyMark { seed: company }
                        {company}
                    }
                }
            }
            div { class: "flex items-center gap-1.5",
                for company in OTHER_COMPANIES {
                    CompanyMark {
                        key: "{company}",
                        seed: company,
                        size: CompanyMarkSize::Lg,
                        title: company,
                    }
                }
            }
        }
    }
}

pub fn render() -> Element {
    rsx! {
        CompanyMarkDemo {}
    }
}
