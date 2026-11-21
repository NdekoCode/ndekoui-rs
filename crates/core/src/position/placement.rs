//! Sides, alignments and placements, as Base UI names them on its props and
//! as floating-ui turns them into a placement such as `top-start`.

/// The side of the anchor a popup asks for: Base UI's `side` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Side {
    Top,
    Right,
    #[default]
    Bottom,
    Left,
    /// The side where lines start: left, or right in right-to-left text.
    InlineStart,
    /// The side where lines end: right, or left in right-to-left text.
    InlineEnd,
}

impl Side {
    /// The value Base UI writes in `data-side`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Top => "top",
            Self::Right => "right",
            Self::Bottom => "bottom",
            Self::Left => "left",
            Self::InlineStart => "inline-start",
            Self::InlineEnd => "inline-end",
        }
    }

    /// The side a `data-side` value names, as [`Side::as_str`] writes it.
    pub fn of_name(name: &str) -> Option<Self> {
        match name {
            "top" => Some(Self::Top),
            "right" => Some(Self::Right),
            "bottom" => Some(Self::Bottom),
            "left" => Some(Self::Left),
            "inline-start" => Some(Self::InlineStart),
            "inline-end" => Some(Self::InlineEnd),
            _ => None,
        }
    }

    /// The side on the screen, for text that runs right to left or not.
    pub fn physical(self, rtl: bool) -> PhysicalSide {
        match self {
            Self::Top => PhysicalSide::Top,
            Self::Right => PhysicalSide::Right,
            Self::Bottom => PhysicalSide::Bottom,
            Self::Left => PhysicalSide::Left,
            Self::InlineStart => line_start(rtl),
            Self::InlineEnd => line_start(rtl).opposite(),
        }
    }

    fn is_inline(self) -> bool {
        matches!(self, Self::InlineStart | Self::InlineEnd)
    }

    /// The side Base UI reports for a popup drawn on `drawn`: an inline
    /// side keeps its inline name when it is the one asked for.
    pub(super) fn of_drawn(asked: Side, drawn: PhysicalSide, rtl: bool) -> Side {
        let keeps_inline = asked.is_inline();
        match drawn {
            PhysicalSide::Top => Self::Top,
            PhysicalSide::Bottom => Self::Bottom,
            PhysicalSide::Right if keeps_inline => inline_side_of(PhysicalSide::Right, rtl),
            PhysicalSide::Left if keeps_inline => inline_side_of(PhysicalSide::Left, rtl),
            PhysicalSide::Right => Self::Right,
            PhysicalSide::Left => Self::Left,
        }
    }
}

/// Where lines start on the screen.
fn line_start(rtl: bool) -> PhysicalSide {
    if rtl {
        return PhysicalSide::Right;
    }
    PhysicalSide::Left
}

/// The inline name of a side on the screen.
fn inline_side_of(side: PhysicalSide, rtl: bool) -> Side {
    let start = line_start(rtl);
    let is_start = side == start;
    if is_start {
        return Side::InlineStart;
    }
    Side::InlineEnd
}

/// A side of the anchor on the screen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PhysicalSide {
    Top,
    Right,
    #[default]
    Bottom,
    Left,
}

impl PhysicalSide {
    /// The side's CSS name.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Top => "top",
            Self::Right => "right",
            Self::Bottom => "bottom",
            Self::Left => "left",
        }
    }

    pub(super) fn opposite(self) -> Self {
        match self {
            Self::Top => Self::Bottom,
            Self::Right => Self::Left,
            Self::Bottom => Self::Top,
            Self::Left => Self::Right,
        }
    }

    /// The axis a popup on this side moves away from its anchor along.
    pub(super) fn axis(self) -> Axis {
        match self {
            Self::Top | Self::Bottom => Axis::Y,
            Self::Right | Self::Left => Axis::X,
        }
    }

    /// Whether the side is where coordinates start: the top or the left.
    pub(super) fn is_origin(self) -> bool {
        matches!(self, Self::Top | Self::Left)
    }
}

/// How a popup lines up with its anchor along the side: Base UI's `align`
/// prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Align {
    Start,
    #[default]
    Center,
    End,
}

impl Align {
    /// The value Base UI writes in `data-align`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Center => "center",
            Self::End => "end",
        }
    }

    pub(super) fn opposite(self) -> Self {
        match self {
            Self::Start => Self::End,
            Self::Center => Self::Center,
            Self::End => Self::Start,
        }
    }
}

/// A side and an alignment, as floating-ui places a popup: `bottom`, or
/// `top-start`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Placement {
    pub side: PhysicalSide,
    pub align: Align,
}

impl Placement {
    pub(super) fn opposite(self) -> Self {
        Self {
            side: self.side.opposite(),
            align: self.align,
        }
    }

    pub(super) fn opposite_alignment(self) -> Self {
        Self {
            side: self.side,
            align: self.align.opposite(),
        }
    }

    pub(super) fn side_axis(self) -> Axis {
        self.side.axis()
    }

    /// The axis the alignment runs along.
    pub(super) fn alignment_axis(self) -> Axis {
        self.side_axis().opposite()
    }

    pub(super) fn is_aligned(self) -> bool {
        self.align != Align::Center
    }

    /// floating-ui's expanded placements: the other alignment, the other
    /// side, then both.
    pub(super) fn expanded(self) -> [Placement; 3] {
        let opposite = self.opposite();
        [
            self.opposite_alignment(),
            opposite,
            opposite.opposite_alignment(),
        ]
    }

    /// floating-ui's placements on the axis across: the sides across, in
    /// the order `from_start` asks for, with this alignment and then the
    /// other one.
    pub(super) fn across(self, from_start: bool, rtl: bool) -> Vec<Placement> {
        let sides = sides_across(self.side, from_start, rtl);
        let mut list: Vec<Placement> = sides
            .iter()
            .map(|side| Placement {
                side: *side,
                align: self.align,
            })
            .collect();
        if !self.is_aligned() {
            return list;
        }
        let flipped: Vec<Placement> = list.iter().map(|p| p.opposite_alignment()).collect();
        list.extend(flipped);
        list
    }
}

/// The sides across `side`, in floating-ui's order.
fn sides_across(side: PhysicalSide, from_start: bool, rtl: bool) -> [PhysicalSide; 2] {
    let left_first = [PhysicalSide::Left, PhysicalSide::Right];
    let right_first = [PhysicalSide::Right, PhysicalSide::Left];
    let top_first = [PhysicalSide::Top, PhysicalSide::Bottom];
    let bottom_first = [PhysicalSide::Bottom, PhysicalSide::Top];
    let is_vertical = side.axis() == Axis::Y;
    if !is_vertical {
        if from_start {
            return top_first;
        }
        return bottom_first;
    }
    let starts_left = from_start != rtl;
    if starts_left {
        return left_first;
    }
    right_first
}

/// An axis of the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Axis {
    X,
    Y,
}

impl Axis {
    pub(super) fn opposite(self) -> Self {
        match self {
            Self::X => Self::Y,
            Self::Y => Self::X,
        }
    }
}
