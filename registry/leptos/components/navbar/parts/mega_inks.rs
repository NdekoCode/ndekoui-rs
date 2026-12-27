#[allow(dead_code, reason = "an app uses only some of the inks")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Ink {
    Indigo,
    Amber,
    Rose,
    Night,
    #[default]
    Tint,
}

pub const NIGHT: &str = "[--night:color-mix(in_oklab,var(--primary)_14%,oklch(0.16_0_0))] dark:[--night:color-mix(in_oklab,var(--primary)_9%,oklch(0.13_0_0))] bg-(--night) text-white [--ink-muted:oklch(0.8_0.02_280)]";

pub const ON_PHOTO: &str = "[--night:color-mix(in_oklab,var(--primary)_14%,oklch(0.16_0_0))] dark:[--night:color-mix(in_oklab,var(--primary)_9%,oklch(0.13_0_0))] bg-(--night) text-white [--ink-muted:oklch(0.8_0.02_280)] min-h-72 [--ink-muted:rgb(255_255_255/0.86)]";

const INDIGO: &str = "bg-[color-mix(in_oklab,var(--primary)_80%,black)] text-white [--ink-muted:color-mix(in_oklab,white_86%,var(--primary))] dark:bg-[color-mix(in_oklab,var(--primary)_46%,black)]";

const AMBER: &str = "bg-[oklch(0.835_0.139_78)] text-[oklch(0.2_0.03_78)] [--ink-muted:oklch(0.32_0.05_78)] dark:bg-[oklch(0.35_0.07_74)] dark:text-white dark:[--ink-muted:oklch(0.86_0.05_78)]";

const ROSE: &str = "[--rose:oklch(0.656_0.241_354.308)] bg-[color-mix(in_oklab,var(--rose)_46%,white)] text-[oklch(0.2_0.05_354)] [--ink-muted:oklch(0.33_0.09_354)] dark:bg-[color-mix(in_oklab,var(--rose)_40%,black)] dark:text-white dark:[--ink-muted:oklch(0.86_0.05_354)]";

const TINT: &str = "bg-foreground/5 [--ink-muted:var(--muted-foreground)]";

impl Ink {
    pub fn class(self) -> &'static str {
        match self {
            Self::Indigo => INDIGO,
            Self::Amber => AMBER,
            Self::Rose => ROSE,
            Self::Night => NIGHT,
            Self::Tint => TINT,
        }
    }
}

pub const SHEET: &str = "bg-card text-card-foreground hairline-ring ring-black/[0.075] shadow-[0_1px_2px_rgb(0_0_0/0.04),0_12px_28px_-18px_rgb(0_0_0/0.14)] dark:ring-white/[0.07] dark:shadow-[0_12px_28px_-18px_rgb(0_0_0/0.5)]";
