#![allow(dead_code, reason = "an item uses only some of the helpers")]

pub const CARD: &str = "bg-card hairline-ring ring-border flex w-full flex-col overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

pub const CHOICE: &str = "bg-card hairline-ring ring-border hover:bg-foreground/[0.03] focus-visible:ring-ring/50 aria-checked:bg-primary/8 aria-checked:ring-primary/60 flex min-h-11 w-full cursor-pointer items-center gap-3 rounded-lg px-3 py-2 text-left text-[13px] outline-none transition-[background-color,box-shadow] duration-150 focus-visible:ring-[3px]";

pub const STEP: &str = "flex flex-col gap-4 transition-[opacity,translate] duration-200 ease-(--ease-out-strong) starting:translate-x-4 starting:opacity-0 motion-reduce:transition-opacity";

pub const BAR: &str = "bg-foreground/[0.07] block h-1 w-full overflow-hidden rounded-full";

pub const BAR_FILL: &str = "bg-primary block h-full origin-left rounded-full transition-transform duration-300 ease-(--ease-out-strong) motion-reduce:transition-none";

pub fn bar_style_of(done: usize, total: usize) -> String {
    let share = done as f64 / total.max(1) as f64;
    format!("transform:scaleX({share:.3})")
}
