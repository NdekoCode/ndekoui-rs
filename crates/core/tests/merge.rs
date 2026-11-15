//! Class merging as ndekoui's `cn` does it: tailwind-merge 3.7.0 with the
//! theme's hairline utilities. The expected lists are the ones ndekoui's
//! `cn` gives.

use ndekoui_core::cn;

#[test]
fn a_later_class_replaces_an_earlier_one_of_its_group() {
    assert_eq!(
        cn(&["px-2 py-1 hover:bg-muted", "p-3"]),
        "hover:bg-muted p-3"
    );
    assert_eq!(cn(&["rounded-md", "rounded-full"]), "rounded-full");
    assert_eq!(cn(&["size-8", "size-6"]), "size-6");
    assert_eq!(cn(&["flex items-center", "hidden"]), "items-center hidden");
}

#[test]
fn a_text_size_and_a_text_colour_live_side_by_side() {
    let colour = cn(&["text-sm text-muted-foreground", "text-foreground"]);
    let size = cn(&["text-sm", "text-[13px]"]);

    assert_eq!(colour, "text-sm text-foreground");
    assert_eq!(size, "text-[13px]");
}

#[test]
fn a_class_replaces_only_classes_with_the_same_variants() {
    let hover = cn(&["bg-primary hover:bg-primary/90", "hover:bg-muted"]);
    let dark = cn(&["dark:bg-input/30 bg-transparent", "bg-card"]);
    let breakpoint = cn(&["p-4 sm:p-10", "sm:p-6"]);

    assert_eq!(hover, "bg-primary hover:bg-muted");
    assert_eq!(dark, "dark:bg-input/30 bg-card");
    assert_eq!(breakpoint, "p-4 sm:p-6");
}

#[test]
fn an_arbitrary_value_replaces_a_named_one() {
    let shadow = cn(&["shadow-sm", "shadow-[0_1px_2px_rgb(0_0_0/0.04)]"]);

    assert_eq!(shadow, "shadow-[0_1px_2px_rgb(0_0_0/0.04)]");
}

#[test]
fn the_hairline_utilities_merge_with_the_widths_they_replace() {
    assert_eq!(cn(&["ring-1", "hairline-ring"]), "hairline-ring");
    assert_eq!(
        cn(&["hairline-ring ring-border", "ring-2"]),
        "ring-border ring-2"
    );
    assert_eq!(cn(&["border", "hairline-border"]), "hairline-border");
}

#[test]
fn an_important_class_keeps_its_own_group() {
    let merged = cn(&["!font-medium", "font-semibold"]);

    assert_eq!(merged, "!font-medium font-semibold");
}

#[test]
fn empty_parts_and_unknown_classes_stay_out_of_the_way() {
    assert_eq!(cn(&["px-2", "", "px-4"]), "px-4");
    assert_eq!(
        cn(&["custom-class", "another-class"]),
        "custom-class another-class"
    );
}
