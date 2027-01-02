#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchKind {
    Primitive,
    Component,
    Block,
    Template,
    Guide,
}

pub const SEARCH_KINDS: [SearchKind; 5] = [
    SearchKind::Primitive,
    SearchKind::Component,
    SearchKind::Block,
    SearchKind::Template,
    SearchKind::Guide,
];

impl SearchKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Primitive => "primitive",
            Self::Component => "component",
            Self::Block => "block",
            Self::Template => "template",
            Self::Guide => "guide",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Primitive => "Primitives",
            Self::Component => "Components",
            Self::Block => "Blocks",
            Self::Template => "Templates",
            Self::Guide => "Docs",
        }
    }

    pub fn singular(self) -> &'static str {
        self.as_str()
    }

    pub fn plural(self) -> &'static str {
        match self {
            Self::Primitive => "primitives",
            Self::Component => "components",
            Self::Block => "blocks",
            Self::Template => "templates",
            Self::Guide => "guides",
        }
    }
}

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
    SearchTab::Kind(SearchKind::Guide),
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
