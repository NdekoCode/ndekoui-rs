use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
    ArchiveIcon, ArchiveRestoreIcon, BriefcaseIcon, HomeIcon, Icon, InboxIcon, MailOpenIcon,
    SendIcon, StarIcon, StoreIcon,
};
use ndekoui_dioxus::position::Side;

use crate::components::sidebar_05::parts::demo::{DemoFrame, PageBar, glyph};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::live_region::LiveRegion;
use crate::components::sidebar::{
    Sidebar, SidebarBreakpoint, SidebarContent, SidebarGroup, SidebarHeader, SidebarInset,
    SidebarMenu, SidebarMenuBadge, SidebarMenuButton, SidebarMenuItem, SidebarProvider,
};
use crate::components::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Folder {
    Inbox,
    Starred,
    Sent,
    Archive,
}

impl Folder {
    const ALL: [Self; 4] = [Self::Inbox, Self::Starred, Self::Sent, Self::Archive];

    fn label(self) -> &'static str {
        match self {
            Self::Inbox => "Inbox",
            Self::Starred => "Starred",
            Self::Sent => "Sent",
            Self::Archive => "Archive",
        }
    }

    fn icon(self) -> Icon {
        match self {
            Self::Inbox => InboxIcon,
            Self::Starred => StarIcon,
            Self::Sent => SendIcon,
            Self::Archive => ArchiveIcon,
        }
    }
}

struct Account {
    id: &'static str,
    label: &'static str,
    address: &'static str,
    icon: Icon,
}

static ACCOUNTS: [Account; 3] = [
    Account {
        id: "work",
        label: "Work",
        address: "naomi@halden.example",
        icon: BriefcaseIcon,
    },
    Account {
        id: "shop",
        label: "Shop",
        address: "orders@harbor.example",
        icon: StoreIcon,
    },
    Account {
        id: "home",
        label: "Personal",
        address: "naomi@post.example",
        icon: HomeIcon,
    },
];

#[derive(Clone, PartialEq)]
struct Mail {
    id: u32,
    account: &'static str,
    folder: Folder,
    is_unread: bool,
    is_starred: bool,
    sender: &'static str,
    subject: &'static str,
    time: &'static str,
}

fn mail(
    id: u32,
    account: &'static str,
    sender: &'static str,
    subject: &'static str,
    time: &'static str,
) -> Mail {
    Mail {
        id,
        account,
        folder: Folder::Inbox,
        is_unread: true,
        is_starred: false,
        sender,
        subject,
        time,
    }
}

fn first_mails() -> Vec<Mail> {
    let mut mails = vec![
        mail(1, "work", "Ilan Brook", "Stock count for the week", "9:41"),
        mail(2, "work", "Rosa Lind", "Photos from the studio", "8:15"),
        mail(
            3,
            "work",
            "Kestrel Studio",
            "Your proposal, second version",
            "Mon",
        ),
        mail(4, "shop", "Pine and Oak", "Where is order 2204", "9:02"),
        mail(5, "shop", "Harbor Freight Co", "Change of address", "Sun"),
        mail(6, "home", "Mika Sorel", "Dinner on Friday", "Sat"),
        mail(7, "work", "You", "Re: Supplier call", "Fri"),
    ];
    mails[2].is_unread = false;
    mails[2].is_starred = true;
    mails[6].is_unread = false;
    mails[6].folder = Folder::Sent;
    mails
}

fn is_in_folder(mail: &Mail, folder: Folder) -> bool {
    if folder == Folder::Starred {
        return mail.is_starred;
    }
    mail.folder == folder
}

fn shown_mails(mails: &[Mail], account: &str, folder: Folder) -> Vec<Mail> {
    let shown = mails.iter().filter(|mail| {
        let is_same_account = mail.account == account;
        is_same_account && is_in_folder(mail, folder)
    });
    shown.cloned().collect()
}

fn unread_in(mails: &[Mail], account: &str) -> usize {
    let unread = mails.iter().filter(|mail| {
        let is_same_account = mail.account == account;
        let waits = mail.folder == Folder::Inbox && mail.is_unread;
        is_same_account && waits
    });
    unread.count()
}

fn unread_text(count: usize) -> String {
    if count == 1 {
        return "1 unread message".to_string();
    }
    format!("{count} unread messages")
}

fn account_of(id: &str) -> &'static Account {
    let found = ACCOUNTS.iter().find(|account| account.id == id);
    found.unwrap_or(&ACCOUNTS[0])
}

fn change_mail(mails: &mut [Mail], id: u32, change: fn(&mut Mail)) {
    for mail in mails.iter_mut() {
        if mail.id == id {
            change(mail);
        }
    }
}

fn read(mail: &mut Mail) {
    mail.is_unread = false;
}

fn flip_star(mail: &mut Mail) {
    mail.is_starred = !mail.is_starred;
}

fn move_mail(mail: &mut Mail) {
    if mail.folder == Folder::Archive {
        mail.folder = Folder::Inbox;
        return;
    }
    mail.folder = Folder::Archive;
}

fn move_label_of(folder: Folder) -> &'static str {
    if folder == Folder::Archive {
        return "Move back to the inbox";
    }
    "Archive"
}

const RAIL: &str =
    "bg-foreground/[0.05] relative z-10 flex w-12 shrink-0 flex-col items-center gap-1.5 py-2.5";

const RAIL_BUTTON: &str = "text-muted-foreground hover:bg-foreground/[0.06] focus-visible:ring-ring/25 relative flex size-8 items-center justify-center rounded-md outline-none transition-colors duration-150 focus-visible:ring-[3px] aria-pressed:bg-card aria-pressed:text-foreground aria-pressed:shadow-[0_1px_2px_rgb(0_0_0/0.08)] [&_svg]:size-4";

const RAIL_DOT: &str = "bg-primary absolute top-1 right-1 size-1.5 rounded-full";

const MAIL_ROW: &str = "group/mail hover:bg-foreground/[0.03] flex items-center gap-1 rounded-lg pr-1.5 transition-[background-color,opacity] duration-150 starting:opacity-0 motion-reduce:transition-none";

const MAIL_FACE: &str = "focus-visible:ring-ring/25 flex min-w-0 flex-1 items-center gap-3 rounded-lg px-2.5 py-2 text-left outline-none focus-visible:ring-[3px]";

const UNREAD_DOT: &str =
    "bg-primary size-1.5 shrink-0 rounded-full transition-opacity duration-150";

const NO_MAIL: &str = "text-muted-foreground flex flex-1 flex-col items-center justify-center gap-2 pb-12 text-[13px]";

fn dot_class_of(is_unread: bool) -> &'static str {
    if is_unread {
        return "opacity-100";
    }
    "opacity-0"
}

fn subject_class_of(is_unread: bool) -> &'static str {
    if is_unread {
        return "truncate text-[13px] font-medium";
    }
    "text-muted-foreground truncate text-[13px]"
}

fn star_class_of(is_starred: bool) -> &'static str {
    if is_starred {
        return "text-warning-foreground fill-current";
    }
    "text-muted-foreground"
}

#[component]
fn AccountRail(mails: Signal<Vec<Mail>>, account: Signal<&'static str>) -> Element {
    let mut account = account;
    rsx! {
        nav { aria_label: "Mail accounts", class: RAIL,
            for option in ACCOUNTS.iter() {
                Tooltip { key: "{option.id}",
                    TooltipTrigger {
                        plain: true,
                        class: RAIL_BUTTON,
                        aria_label: option.label,
                        aria_pressed: (account() == option.id).to_string(),
                        onclick: move |_| account.set(option.id),
                        {glyph(option.icon)}
                        if unread_in(&mails.read(), option.id) > 0 {
                            span { class: RAIL_DOT }
                        }
                    }
                    TooltipContent { side: Side::Right, "{option.label}" }
                }
            }
        }
    }
}

#[component]
fn MailRow(mail: Mail, mails: Signal<Vec<Mail>>) -> Element {
    let mut mails = mails;
    let id = mail.id;
    let dot_class = cn(&[UNREAD_DOT, dot_class_of(mail.is_unread)]);
    let star_label = format!("Star {}", mail.subject);
    rsx! {
        li { class: MAIL_ROW,
            button {
                r#type: "button",
                class: MAIL_FACE,
                onclick: move |_| change_mail(&mut mails.write(), id, read),
                span { class: dot_class }
                span { class: "flex min-w-0 flex-1 flex-col",
                    span { class: "text-muted-foreground truncate text-xs", "{mail.sender}" }
                    span { class: subject_class_of(mail.is_unread), "{mail.subject}" }
                }
                span { class: "text-muted-foreground shrink-0 text-xs tabular-nums", "{mail.time}" }
            }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: star_label,
                aria_pressed: "{mail.is_starred}",
                onclick: move |_| change_mail(&mut mails.write(), id, flip_star),
                StarIcon { class: star_class_of(mail.is_starred) }
            }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                class: "text-muted-foreground",
                aria_label: move_label_of(mail.folder),
                onclick: move |_| change_mail(&mut mails.write(), id, move_mail),
                if mail.folder == Folder::Archive {
                    ArchiveRestoreIcon {}
                } else {
                    ArchiveIcon {}
                }
            }
        }
    }
}

#[component]
pub fn Sidebar05() -> Element {
    let mails = use_signal(first_mails);
    let account = use_signal(|| ACCOUNTS[0].id);
    let mut folder = use_signal(|| Folder::Inbox);
    let open_account = account_of(account());
    let shown = shown_mails(&mails.read(), account(), folder());
    let is_empty = shown.is_empty();
    let unread = unread_in(&mails.read(), account());
    rsx! {
        DemoFrame {
            SidebarProvider { contained: true, breakpoint: SidebarBreakpoint::Compact, class: "h-full",
                AccountRail { mails, account }
                Sidebar { label: "Mail folders", width: "12.5rem",
                    SidebarHeader {
                        div { class: "flex flex-col px-2 pt-1",
                            p { class: "truncate text-sm font-semibold", "{open_account.label}" }
                            p { class: "text-muted-foreground truncate text-xs", "{open_account.address}" }
                        }
                    }
                    SidebarContent {
                        SidebarGroup {
                            SidebarMenu {
                                for option in Folder::ALL {
                                    SidebarMenuItem { key: "{option.label()}",
                                        SidebarMenuButton {
                                            is_active: folder() == option,
                                            onclick: move |_| folder.set(option),
                                            {glyph(option.icon())}
                                            span { class: "min-w-0 flex-1 truncate", "{option.label()}" }
                                        }
                                        if option == Folder::Inbox && unread > 0 {
                                            SidebarMenuBadge { "{unread}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                SidebarInset {
                    PageBar { title: folder().label() }
                    if is_empty {
                        div { class: NO_MAIL,
                            MailOpenIcon { class: "size-5" }
                            "Nothing in {folder().label()}"
                        }
                    } else {
                        ul { class: "flex flex-1 flex-col gap-px overflow-y-auto px-2 pb-3",
                            for mail in shown {
                                MailRow { key: "{mail.id}", mail, mails }
                            }
                        }
                    }
                }
            }
            LiveRegion { message: unread_text(unread) }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
