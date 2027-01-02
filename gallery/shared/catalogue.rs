use crate::bundle_pages::BUNDLE_PAGES;
use crate::component_pages::COMPONENT_PAGES;
use crate::docs::motion::MOTION_CATEGORIES;

pub const BLOCKS: &str = "blocks";

pub const TEMPLATES: &str = "templates";

pub struct CatalogueGroup {
    pub slug: &'static str,
    pub name: String,
    pub count: usize,
}

fn sentence_of(slug: &str) -> String {
    let words = slug.replace('-', " ");
    let mut letters = words.chars();
    let Some(first) = letters.next() else {
        return words;
    };
    let capital = first.to_ascii_uppercase();
    let rest = letters.as_str();
    format!("{capital}{rest}")
}

pub fn bundle_group_name_of(slug: &str) -> String {
    match slug {
        "agent-ops" => "Agent operations".to_string(),
        "ai-data" => "AI data".to_string(),
        "ai-product" => "AI product".to_string(),
        "ctas" => "Calls to action".to_string(),
        "faqs" => "FAQ".to_string(),
        _ => sentence_of(slug),
    }
}

fn count_item(groups: &mut Vec<CatalogueGroup>, slug: &'static str, name: impl Fn() -> String) {
    let known = groups.iter_mut().find(|group| group.slug == slug);
    if let Some(group) = known {
        group.count += 1;
        return;
    }
    groups.push(CatalogueGroup {
        slug,
        name: name(),
        count: 1,
    });
}

pub fn component_categories() -> Vec<CatalogueGroup> {
    let mut categories = Vec::new();
    for page in COMPONENT_PAGES {
        count_item(&mut categories, page.category, || {
            page.category_name.to_string()
        });
    }
    for motion in MOTION_CATEGORIES {
        for _ in motion.motions {
            count_item(&mut categories, motion.slug, || motion.name.to_string());
        }
    }
    categories
}

pub fn bundle_groups_of(kind: &str) -> Vec<CatalogueGroup> {
    let mut groups = Vec::new();
    let pages = BUNDLE_PAGES.iter().filter(|page| page.kind == kind);
    for page in pages {
        count_item(&mut groups, page.group, || bundle_group_name_of(page.group));
    }
    groups
}
