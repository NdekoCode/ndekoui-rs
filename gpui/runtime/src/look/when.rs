use gpui::SharedString;

/// What must be true for a part of a look to apply.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum When {
    Always,
    State(State),
    NotState(State),
    /// `data-open:` and `aria-expanded:`, by name.
    Data(SharedString),
    NotData(SharedString),
    /// Something below the element says it.
    HasData(SharedString),
    HasFocusVisible,
    /// Something above the element says it.
    InData(SharedString),
    NotInData(SharedString),
    Group(SharedString, State),
    GroupData(SharedString, SharedString),
    Peer(SharedString, State),
    PeerData(SharedString, SharedString),
    /// The child of that number, from one, and the next ones.
    FromChild(usize),
    Dark,
    Light,
    MotionReduce,
    MotionSafe,
    FromWidth(f32),
    BelowWidth(f32),
    AtContainer(Option<SharedString>, f32),
    BelowContainer(Option<SharedString>, f32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum State {
    Hover,
    Active,
    Focus,
    FocusVisible,
    FocusWithin,
    First,
    Last,
    Odd,
    Even,
    Empty,
}

const WIDE: i32 = 1_000_000;

impl When {
    /// The order Tailwind writes its variants in: a later one wins over an earlier one.
    pub(crate) fn rank(&self) -> (u8, i32) {
        match self {
            Self::Always => (0, 0),
            Self::Group(..) | Self::GroupData(..) => (10, 0),
            Self::Peer(..) | Self::PeerData(..) => (11, 0),
            Self::State(state) | Self::NotState(state) => (state.rank(), 0),
            Self::FromChild(_) => (25, 0),
            Self::InData(_) | Self::NotInData(_) => (40, 0),
            Self::HasFocusVisible => (41, 0),
            Self::HasData(_) => (41, 1),
            Self::Data(name) | Self::NotData(name) => data_rank(name),
            Self::MotionReduce | Self::MotionSafe => (50, 0),
            Self::BelowWidth(width) => (60, WIDE - *width as i32),
            Self::FromWidth(width) => (61, *width as i32),
            Self::BelowContainer(_, width) => (62, WIDE - *width as i32),
            Self::AtContainer(_, width) => (63, *width as i32),
            Self::Dark | Self::Light => (70, 0),
        }
    }
}

fn data_rank(name: &str) -> (u8, i32) {
    let is_disabled = name == super::DISABLED;
    if is_disabled {
        return (38, 0);
    }
    let is_aria = name.starts_with("aria-");
    if is_aria {
        return (42, 0);
    }
    (43, 0)
}

impl State {
    fn rank(self) -> u8 {
        match self {
            Self::First => 20,
            Self::Last => 21,
            Self::Odd => 22,
            Self::Even => 23,
            Self::Empty => 24,
            Self::FocusWithin => 30,
            Self::Hover => 31,
            Self::Focus => 32,
            Self::FocusVisible => 33,
            Self::Active => 34,
        }
    }

    /// The names the states of a group or a peer go by.
    pub(crate) fn named(name: &str) -> Option<Self> {
        let state = match name {
            "hover" => Self::Hover,
            "active" => Self::Active,
            "focus" => Self::Focus,
            "focus-visible" => Self::FocusVisible,
            "focus-within" => Self::FocusWithin,
            "first" => Self::First,
            "last" => Self::Last,
            "odd" => Self::Odd,
            "even" => Self::Even,
            "empty" => Self::Empty,
            _ => return None,
        };
        Some(state)
    }
}
