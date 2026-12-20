//! The controls a text may sit in, for a text that moves with the hover and
//! the keyboard focus of its control.

/// What `closest` takes to find the link or the button around an element.
pub const INTERACTIVE_ANCESTOR: &str = r#"a[href], button, summary, label, [role="button"], [role="link"], [role="tab"], [role="menuitem"], [role="option"]"#;
