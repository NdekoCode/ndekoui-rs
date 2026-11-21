//! The company mark demo, as `app/kit/_demos/data-display-demos.tsx` draws
//! it in ndekoui.

use dioxus::prelude::*;

use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};

/// Companies shown beside their names.
const NAMED_COMPANIES: [&str; 3] = ["Tidewell", "Brightmoor Supply", "Mossline"];

/// Companies shown on their own, named for screen readers.
const OTHER_COMPANIES: [&str; 5] = [
    "Harbor",
    "Calder Freight",
    "Pinecrest",
    "Solway Books",
    "Oatfield",
];

/// Three companies beside their names, then five on their own.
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

/// The demo, as the catalogue draws it.
pub fn render() -> Element {
    rsx! {
        CompanyMarkDemo {}
    }
}
