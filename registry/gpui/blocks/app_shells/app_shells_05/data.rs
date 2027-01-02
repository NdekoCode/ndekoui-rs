#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Line {
    pub title: &'static str,
    pub hint: &'static str,
    pub meta: &'static str,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Page {
    pub id: &'static str,
    pub label: &'static str,
    pub parent: Option<&'static str>,
    pub summary: &'static str,
    pub lines: &'static [Line],
}

const fn line(title: &'static str, hint: &'static str, meta: &'static str) -> Line {
    Line { title, hint, meta }
}

const fn page(
    id: &'static str,
    label: &'static str,
    parent: Option<&'static str>,
    summary: &'static str,
    lines: &'static [Line],
) -> Page {
    Page {
        id,
        label,
        parent,
        summary,
        lines,
    }
}

pub const HOME: &str = "home";

pub const SHOP: &str = "Fennel Kitchen";

pub static PAGES: [Page; 14] = [
    page(
        HOME,
        "Home",
        None,
        "What the kitchen does today.",
        &[
            line("Taste the winter soup", "Rosa Lindgren", "10:00"),
            line("Count the flour", "Ade Bauer", "14:00"),
            line("Send the menu to print", "You", "16:30"),
        ],
    ),
    page(
        "recipes",
        "Recipes",
        None,
        "Every dish, with its card and its cost.",
        &[],
    ),
    page(
        "soups",
        "Soups",
        Some("recipes"),
        "Three on the menu, one being tested.",
        &[],
    ),
    page(
        "leek",
        "Leek and barley",
        Some("soups"),
        "Serves 40, keeps three days in the cold room.",
        &[
            line("Leeks", "Sliced thin, washed twice", "4 kg"),
            line("Pearl barley", "Soaked overnight", "1.5 kg"),
            line("Stock", "Vegetable, from Monday", "12 l"),
        ],
    ),
    page(
        "squash",
        "Roast squash",
        Some("soups"),
        "Being tested, not on the menu yet.",
        &[
            line("Squash", "Roasted with the skin", "6 kg"),
            line("Sage butter", "To finish each bowl", "300 g"),
        ],
    ),
    page(
        "breads",
        "Breads",
        Some("recipes"),
        "Baked before six, sold until noon.",
        &[
            line("Rye loaf", "Two day starter", "24 a day"),
            line("Seeded rolls", "Shaped the evening before", "90 a day"),
        ],
    ),
    page(
        "suppliers",
        "Suppliers",
        None,
        "Who brings what, and on which day.",
        &[],
    ),
    page(
        "mill",
        "Hollow Mill",
        Some("suppliers"),
        "Flour and grain, every Tuesday.",
        &[
            line("Rye flour", "Next delivery on Tuesday", "50 kg"),
            line("Pearl barley", "Next delivery on Tuesday", "10 kg"),
        ],
    ),
    page(
        "garden",
        "Low Garden",
        Some("suppliers"),
        "Vegetables, three mornings a week.",
        &[
            line("Leeks", "Picked the same morning", "12 kg"),
            line("Squash", "Stored since October", "20 kg"),
        ],
    ),
    page(
        "team",
        "Team",
        None,
        "Who is in the kitchen this week.",
        &[
            line("Rosa Lindgren", "Soups and stocks", "5 days"),
            line("Ade Bauer", "Breads", "4 days"),
            line("Milo Castell", "Service", "3 days"),
        ],
    ),
    page(
        "orders",
        "Orders",
        None,
        "Large orders to prepare ahead.",
        &[],
    ),
    page(
        "wedding",
        "Quarry wedding",
        Some("orders"),
        "Lunch for 80 on 9 January.",
        &[
            line("Leek and barley", "Two pots", "80 bowls"),
            line("Seeded rolls", "Two for each guest", "160"),
        ],
    ),
    page(
        "school",
        "Birch School",
        Some("orders"),
        "Soup every Thursday.",
        &[line("Soup of the week", "No nuts", "60 bowls")],
    ),
    page(
        "settings",
        "Settings",
        None,
        "How the kitchen is set up.",
        &[
            line("Units", "Kilos and litres", "Metric"),
            line("Prep day", "Shown first in the week", "Monday"),
        ],
    ),
];
