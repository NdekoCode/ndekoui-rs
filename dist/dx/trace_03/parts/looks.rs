#![allow(dead_code, reason = "an item uses only some of the helpers")]

pub const CARD: &str = "bg-card hairline-ring ring-border flex w-full flex-col overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

pub const BAR: &str =
    "hairline-b border-border flex min-h-12 flex-wrap items-center gap-x-3 gap-y-2 px-4 py-2";

pub const FACT_NAME: &str = "text-muted-foreground text-xs";

pub const FACT_VALUE: &str = "text-[13px] tabular-nums";

pub fn ms_text_of(milliseconds: u32) -> String {
    if milliseconds < 1000 {
        return format!("{milliseconds} ms");
    }
    let seconds = f64::from(milliseconds) / 1000.0;
    format!("{seconds:.2} s")
}

pub fn present_if(is_present: bool) -> Option<&'static str> {
    is_present.then_some("")
}
