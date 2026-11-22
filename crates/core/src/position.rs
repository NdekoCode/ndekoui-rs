//! Anchored positioning without a DOM: where a popup goes next to its
//! anchor, as Base UI 1.9.0's positioner places it with floating-ui 1.8.0.
//!
//! A flavour reads the page into [`Measures`]: the anchor's box in the
//! positioner's offset parent, the positioner's size, the room it must
//! stay in. [`PositionRun`] then runs Base UI's chain: the side and align
//! offsets, shift and flip within the collision padding, the room left
//! (`--available-width`, `--available-height`) and the anchor's size
//! (`--anchor-width`, `--anchor-height`), the arrow, the transform origin
//! (`--transform-origin`), whether the anchor is hidden, and adaptive
//! origin. When the positioner's size can depend on those variables, the
//! run hands them over with [`RunStep::Apply`] and waits for the page to be
//! read again, as floating-ui's `size` does. [`place`] runs it in one go
//! for a positioner that does not.
//!
//! The flavour draws the result with [`Position::positioner_style`] and
//! [`ArrowPosition::style`], or [`UNPLACED_POSITIONER_STYLE`] before the
//! first placement, and runs a placement again whenever the page scrolls,
//! resizes, or the anchor or the popup changes size.
//!
//! The math is ported from floating-ui 1.8.0 (`@floating-ui/core`), MIT
//! License, Copyright (c) 2021-present Floating UI contributors, and the
//! chain from Base UI 1.9.0, MIT License, Copyright (c) 2019 Material-UI
//! SAS. THIRD_PARTY_NOTICES.md holds both notices.

mod geometry;
mod options;
mod output;
mod placement;
mod run;

pub use geometry::{Frame, Rect, Sides, Size};
pub use options::{
    AlignAvoidance, ArrowMeasures, CollisionAvoidance, DROPDOWN_COLLISION_AVOIDANCE,
    FallbackAxisSide, Measures, POPUP_COLLISION_AVOIDANCE, PositionerOptions, SideAvoidance,
};
pub use output::{
    AdaptiveSides, ArrowPosition, Position, PositionerVars, UNPLACED_POSITIONER_OPACITY,
    UNPLACED_POSITIONER_PLACE, UNPLACED_POSITIONER_STYLE,
};
pub use placement::{Align, PhysicalSide, Placement, Side};
pub use run::{PositionRun, RunStep, place};
