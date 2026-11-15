//! The two ways a part can lie, as Base UI's `orientation` prop names them.

const HORIZONTAL: &str = "horizontal";
const VERTICAL: &str = "vertical";

/// Which way a part lies, such as a separator or a list of tabs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Orientation {
    /// Across the page, the default.
    #[default]
    Horizontal,
    /// Down the page.
    Vertical,
}

impl Orientation {
    /// The value Base UI writes in `aria-orientation` and
    /// `data-orientation`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Horizontal => HORIZONTAL,
            Self::Vertical => VERTICAL,
        }
    }
}
