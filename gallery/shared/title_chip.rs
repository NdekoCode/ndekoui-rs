pub const TITLE_CHIP: &str = "bg-foreground/[0.06] inline-flex items-center gap-[0.16em] rounded-full py-[0.05em] ps-[0.08em] pe-[0.3em] align-bottom";

pub const TITLE_CHIP_ORB: &str = "size-[0.84em] p-[0.06em] [&_svg]:size-[0.42em]";

pub const HOLD_MS: u64 = 2200;

pub fn next_index_of(index: usize, total: usize) -> usize {
    let next = index + 1;
    next % total
}
