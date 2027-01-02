//! How names change from one edition to the other.

/// A class is a look here: `row_class_of` is `row_look_of`.
pub fn look_name(name: &str) -> String {
    let steps = name.split('_').map(|step| match step {
        "class" => "look",
        "classes" => "looks",
        "Class" => "Look",
        "CLASS" => "LOOK",
        "CLASSES" => "LOOKS",
        other => other,
    });
    let steps: Vec<&str> = steps.collect();
    steps.join("_")
}

/// A constant class string is a function here: `ROW_CLASS` and `ROW` are both `row_look`.
pub fn look_function_name(constant: &str) -> String {
    let name = look_name(constant).to_lowercase();
    let says_look = name
        .split('_')
        .any(|step| step == "look" || step == "looks");
    if says_look {
        return name;
    }
    format!("{name}_look")
}

/// `onpointerdown` is `on_pointer_down`.
pub fn event_builder(name: &str) -> Option<&'static str> {
    let builder = match name {
        "onclick" => "on_click",
        "ondoubleclick" => "on_double_click",
        "onmousedown" => "on_mouse_down",
        "onmouseup" => "on_mouse_up",
        "onmousemove" => "on_mouse_move",
        "onmouseenter" => "on_mouse_enter",
        "onmouseleave" => "on_mouse_leave",
        "oncontextmenu" => "on_context_menu",
        "onpointerdown" => "on_pointer_down",
        "onpointermove" => "on_pointer_move",
        "onpointerup" => "on_pointer_up",
        "onpointerenter" => "on_pointer_enter",
        "onpointerleave" => "on_pointer_leave",
        "onpointercancel" => "on_pointer_cancel",
        "onlostpointercapture" => "on_pointer_cancel",
        "onkeydown" => "on_key_down",
        "onkeyup" => "on_key_up",
        "oninput" => "on_input",
        "onchange" => "on_change",
        "onsubmit" => "on_submit",
        "onfocus" => "on_focus",
        "onblur" => "on_blur",
        "onfocusin" => "on_focus_in",
        "onfocusout" => "on_focus_out",
        "onpaste" => "on_paste",
        "onscroll" => "on_scroll",
        "onwheel" => "on_wheel",
        "onresize" => "on_resize",
        "onselect" => "on_select",
        "onmounted" => "on_mounted",
        "ondrop" => "on_drop",
        "ondragover" => "on_drag_over",
        "ondragenter" => "on_drag_enter",
        "ondragleave" => "on_drag_leave",
        _ => return None,
    };
    Some(builder)
}

/// What Dioxus calls an event, and what is handed to a handler here.
pub fn event_type(name: &str) -> Option<&'static str> {
    let given = match name {
        "MouseEvent" => "ClickEvent",
        "KeyboardEvent" => "KeyDownEvent",
        "FormEvent" => "FormEvent",
        "FocusEvent" => "()",
        "PointerEvent" => "PointerEvent",
        "MountedEvent" | "MountedData" => "FocusHandle",
        "ClipboardEvent" => "ClipboardItem",
        "DragEvent" => "DropEvent",
        "WheelEvent" => "ScrollWheelEvent",
        "ScrollEvent" => "ScrollEvent",
        "ResizeEvent" => "ResizeEvent",
        _ => return None,
    };
    Some(given)
}

pub const EVENTS: &[&str] = &[
    "MouseEvent",
    "KeyboardEvent",
    "FormEvent",
    "FocusEvent",
    "PointerEvent",
    "MountedEvent",
    "ClipboardEvent",
    "DragEvent",
    "WheelEvent",
    "ScrollEvent",
    "ResizeEvent",
    "VisibleEvent",
    "TouchEvent",
    "Event",
];

/// Where the names the translator writes come from.
pub const SHOWN_AS: &[(&str, &str)] = &[
    ("BoxShadow", "gpui"),
    ("ClickEvent", "gpui"),
    ("ClipboardItem", "gpui"),
    ("CursorStyle", "gpui"),
    ("Empty", "gpui"),
    ("FocusHandle", "gpui"),
    ("FontWeight", "gpui"),
    ("KeyDownEvent", "gpui"),
    ("ObjectFit", "gpui"),
    ("Role", "gpui"),
    ("ScrollWheelEvent", "gpui"),
    ("Shapes", "ndekoui_gpui::paint"),
    ("auto", "gpui"),
    ("black", "gpui"),
    ("rgb", "gpui"),
    ("rgba", "gpui"),
    ("transparent_black", "gpui"),
    ("white", "gpui"),
    ("Carry", "ndekoui_gpui::motion"),
    ("Drawing", "ndekoui_gpui::drawing"),
    ("DropEvent", "ndekoui_gpui::html"),
    ("FormEvent", "ndekoui_gpui::text_field"),
    ("Icon", "ndekoui_gpui::icons"),
    ("PointerEvent", "ndekoui_gpui::html"),
    ("RenderRoots", "ndekoui_gpui::drawing"),
    ("ResizeEvent", "ndekoui_gpui::html"),
    ("Roots", "ndekoui_gpui::drawing"),
    ("SelectOption", "crate::components::ui::select_native"),
    ("SelectOptionGroup", "crate::components::ui::select_native"),
    ("ScrollEvent", "ndekoui_gpui::html"),
    ("WebKey", "ndekoui_gpui::html"),
    ("control", "ndekoui_gpui"),
    ("use_reactive_cleanup_effect", "ndekoui_gpui::effect"),
    ("PixelsVector2D", "ndekoui_gpui::page"),
    ("ScrollBehavior", "ndekoui_gpui::page"),
    ("ScrollLogicalPosition", "ndekoui_gpui::page"),
    ("ScrollToOptions", "ndekoui_gpui::page"),
    ("EvalError", "ndekoui_gpui::script"),
    ("Script", "ndekoui_gpui::script"),
    ("css", "ndekoui_gpui::css"),
    ("css_color", "ndekoui_gpui::css"),
    ("css_length", "ndekoui_gpui::css"),
    ("html", "ndekoui_gpui"),
    ("page", "ndekoui_gpui"),
    ("roots", "ndekoui_gpui::drawing"),
    ("paint", "ndekoui_gpui"),
    ("prevent_default", "ndekoui_gpui::control"),
    ("stop_propagation", "ndekoui_gpui::control"),
];

/// The roles of ARIA GPUI has.
pub fn role(name: &str) -> Option<&'static str> {
    let role = match name {
        "alert" => "Alert",
        "alertdialog" => "AlertDialog",
        "article" => "Article",
        "button" => "Button",
        "cell" => "Cell",
        "checkbox" => "CheckBox",
        "columnheader" => "ColumnHeader",
        "combobox" => "ComboBox",
        "complementary" => "Complementary",
        "dialog" => "Dialog",
        "feed" => "Feed",
        "figure" => "Figure",
        "form" => "Form",
        "grid" => "Grid",
        "gridcell" => "GridCell",
        "group" => "Group",
        "heading" => "Heading",
        "img" | "image" => "Image",
        "link" => "Link",
        "list" => "List",
        "listbox" => "ListBox",
        "listitem" => "ListItem",
        "log" => "Log",
        "main" => "Main",
        "menu" => "Menu",
        "menuitem" => "MenuItem",
        "menuitemcheckbox" => "MenuItemCheckBox",
        "menuitemradio" => "MenuItemRadio",
        "meter" => "Meter",
        "navigation" => "Navigation",
        "note" => "Note",
        "option" => "ListBoxOption",
        "progressbar" => "ProgressIndicator",
        "radio" => "RadioButton",
        "radiogroup" => "RadioGroup",
        "region" => "Region",
        "row" => "Row",
        "rowgroup" => "RowGroup",
        "rowheader" => "RowHeader",
        "search" => "Search",
        "separator" => "Splitter",
        "slider" => "Slider",
        "spinbutton" => "SpinButton",
        "status" => "Status",
        "switch" => "Switch",
        "tab" => "Tab",
        "table" => "Table",
        "tablist" => "TabList",
        "tabpanel" => "TabPanel",
        "textbox" => "TextInput",
        "timer" => "Timer",
        "toolbar" => "Toolbar",
        "tooltip" => "Tooltip",
        "tree" => "Tree",
        "treeitem" => "TreeItem",
        _ => return None,
    };
    Some(role)
}
