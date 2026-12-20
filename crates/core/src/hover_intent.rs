mod delay_group;
mod intent;
mod safe_polygon;

pub use delay_group::{DelayGroup, GroupAction, GroupDelay, MemberId};
pub use intent::{
    BlockScope, HoverAction, HoverIntent, HoverSettings, HoverTimer, OpenedWith, PopupState,
    TriggerId, TriggerLeave,
};
pub use safe_polygon::{POLYGON_CLOSE_MS, PolygonMove, PolygonVerdict, SafePolygon};

pub const INTERACTIVE_SELECTOR: &str = "button,a[href],[role=\"button\"],select,[tabindex]:not([tabindex=\"-1\"]),input:not([type='hidden']):not([disabled]),[contenteditable]:not([contenteditable='false']),textarea:not([disabled])";

pub const HAS_POPUP_SELECTOR: &str = "[aria-haspopup]";

pub const TRIGGER_DISABLED_ATTRIBUTE: &str = "data-trigger-disabled";

pub const ROOT_OWNER_SELECTOR: &str = "[data-rootownerid]";
