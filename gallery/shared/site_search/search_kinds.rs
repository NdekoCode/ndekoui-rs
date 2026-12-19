//! The kinds of results and the tabs of the search, as
//! `app/_site/site-search/search-kinds.ts` words them.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchKind {
    Primitive,
    Component,
    Block,
    Template,
    Motion,
}

pub const SEARCH_KINDS: [SearchKind; 5] = [
    SearchKind::Primitive,
    SearchKind::Component,
    SearchKind::Block,
    SearchKind::Template,
    SearchKind::Motion,
];

impl SearchKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Primitive => "primitive",
            Self::Component => "component",
            Self::Block => "block",
            Self::Template => "template",
            Self::Motion => "motion",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Primitive => "Primitives",
            Self::Component => "Components",
            Self::Block => "Blocks",
            Self::Template => "Templates",
            Self::Motion => "Motion",
        }
    }

    pub fn singular(self) -> &'static str {
        match self {
            Self::Motion => "motion page",
            _ => self.as_str(),
        }
    }

    pub fn plural(self) -> &'static str {
        match self {
            Self::Primitive => "primitives",
            Self::Component => "components",
            Self::Block => "blocks",
            Self::Template => "templates",
            Self::Motion => "motion pages",
        }
    }
}

/// A tab of the search: every kind, or one of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchTab {
    All,
    Kind(SearchKind),
}

pub const SEARCH_TABS: [SearchTab; 6] = [
    SearchTab::All,
    SearchTab::Kind(SearchKind::Primitive),
    SearchTab::Kind(SearchKind::Component),
    SearchTab::Kind(SearchKind::Block),
    SearchTab::Kind(SearchKind::Template),
    SearchTab::Kind(SearchKind::Motion),
];

impl SearchTab {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Kind(kind) => kind.as_str(),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Kind(kind) => kind.label(),
        }
    }

    /// Whether the tab shows the results of `kind`.
    pub fn holds(self, kind: SearchKind) -> bool {
        match self {
            Self::All => true,
            Self::Kind(own_kind) => own_kind == kind,
        }
    }

    pub fn from_value(value: &str) -> Option<Self> {
        let mut tabs = SEARCH_TABS.into_iter();
        tabs.find(|tab| tab.as_str() == value)
    }
}
