const HORIZONTAL: &str = "horizontal";
const VERTICAL: &str = "vertical";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Orientation {
    #[default]
    Horizontal,
    Vertical,
}

impl Orientation {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Horizontal => HORIZONTAL,
            Self::Vertical => VERTICAL,
        }
    }
}
