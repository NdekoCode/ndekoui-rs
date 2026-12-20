#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Side {
    Top,
    Right,
    #[default]
    Bottom,
    Left,
    InlineStart,
    InlineEnd,
}

impl Side {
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

fn line_start(rtl: bool) -> PhysicalSide {
    if rtl {
        return PhysicalSide::Right;
    }
    PhysicalSide::Left
}

fn inline_side_of(side: PhysicalSide, rtl: bool) -> Side {
    let start = line_start(rtl);
    let is_start = side == start;
    if is_start {
        return Side::InlineStart;
    }
    Side::InlineEnd
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PhysicalSide {
    Top,
    Right,
    #[default]
    Bottom,
    Left,
}

impl PhysicalSide {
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

    pub(super) fn axis(self) -> Axis {
        match self {
            Self::Top | Self::Bottom => Axis::Y,
            Self::Right | Self::Left => Axis::X,
        }
    }

    pub(super) fn is_origin(self) -> bool {
        matches!(self, Self::Top | Self::Left)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Align {
    Start,
    #[default]
    Center,
    End,
}

impl Align {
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

    pub(super) fn alignment_axis(self) -> Axis {
        self.side_axis().opposite()
    }

    pub(super) fn is_aligned(self) -> bool {
        self.align != Align::Center
    }

    pub(super) fn expanded(self) -> [Placement; 3] {
        let opposite = self.opposite();
        [
            self.opposite_alignment(),
            opposite,
            opposite.opposite_alignment(),
        ]
    }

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
