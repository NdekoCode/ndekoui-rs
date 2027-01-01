//! The rules of a day picker, and the parts of its look that a caller can draw.

pub use ndekoui_core::day_picker::*;

use crate::date::CalendarDate;
use crate::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChevronOrientation {
    Left,
    Right,
}

pub struct ChevronProps {
    pub orientation: ChevronOrientation,
    pub look: Look,
    pub disabled: bool,
}

pub struct MonthFrameProps {
    pub month: CalendarDate,
    pub display_index: usize,
    pub look: Look,
    pub children: AnyElement,
}

pub struct CaptionLabelProps {
    pub look: Look,
    pub text: String,
}

pub struct MonthGridProps {
    pub children: AnyElement,
}

pub struct DropdownProps {
    pub value: i32,
    pub options: Vec<DropdownOption>,
    pub aria_label: &'static str,
    pub on_change: EventHandler<i32>,
}

/// The month, the year and the spoken caption, in the order they are laid out.
pub struct DropdownNavProps {
    pub children: Vec<AnyElement>,
}

#[derive(Clone, Copy)]
pub struct Chevron(pub fn(ChevronProps) -> AnyElement);

#[derive(Clone, Copy)]
pub struct MonthFrame(pub fn(MonthFrameProps) -> AnyElement);

#[derive(Clone, Copy)]
pub struct DayStyle(pub fn(CalendarDate, Option<&DaySelection>) -> Option<Look>);

#[derive(Clone, Copy)]
pub struct CaptionLabel(pub fn(CaptionLabelProps) -> AnyElement);

#[derive(Clone, Copy)]
pub struct MonthGrid(pub fn(MonthGridProps) -> AnyElement);

#[derive(Clone, Copy)]
pub struct DayButtonContent(pub fn(CalendarDate) -> AnyElement);

#[derive(Clone, Copy)]
pub struct WeekNumberContent(pub fn(u32) -> AnyElement);

#[derive(Clone, Copy)]
pub struct Dropdown(pub fn(DropdownProps) -> AnyElement);

#[derive(Clone, Copy)]
pub struct DropdownNav(pub fn(DropdownNavProps) -> AnyElement);

#[derive(Clone, Copy)]
pub struct CaptionDropdowns {
    pub nav: DropdownNav,
    pub months: Option<Dropdown>,
    pub years: Option<Dropdown>,
}
