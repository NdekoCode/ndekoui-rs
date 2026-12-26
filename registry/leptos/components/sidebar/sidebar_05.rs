use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
    ArchiveIcon, ArchiveRestoreIcon, BriefcaseIcon, HomeIcon, Icon, InboxIcon, MailOpenIcon,
    SendIcon, StarIcon, StoreIcon,
};
use ndekoui_leptos::position::Side;

use crate::components::sidebar::parts::demo::{DemoFrame, PageBar, glyph};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::sidebar::{
    Sidebar, SidebarBreakpoint, SidebarContent, SidebarGroup, SidebarHeader, SidebarInset,
    SidebarMenu, SidebarMenuBadge, SidebarMenuButton, SidebarMenuItem, SidebarProvider,
};
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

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
fn AccountRail(mails: RwSignal<Vec<Mail>>, account: RwSignal<&'static str>) -> impl IntoView {
    let buttons = ACCOUNTS.iter().map(move |option| {
        let is_pressed = move || (account.get() == option.id).to_string();
        let has_unread = move || mails.with(|mails| unread_in(mails, option.id)) > 0;
        let choose = move |_: ev::MouseEvent| account.set(option.id);
        view! {
            <Tooltip>
                <TooltipTrigger
                    plain=true
                    class=RAIL_BUTTON
                    attr:aria-label=option.label
                    attr:aria-pressed=is_pressed
                    on_click=choose
                >
                    {glyph(option.icon)}
                    <Show when=has_unread>
                        <span class=RAIL_DOT></span>
                    </Show>
                </TooltipTrigger>
                <TooltipContent side=Side::Right>{option.label}</TooltipContent>
            </Tooltip>
        }
    });
    view! {
        <nav aria-label="Mail accounts" class=RAIL>
            {buttons.collect_view()}
        </nav>
    }
}

fn move_icon(folder: Folder) -> AnyView {
    if folder == Folder::Archive {
        return view! { <ArchiveRestoreIcon /> }.into_any();
    }
    view! { <ArchiveIcon /> }.into_any()
}

#[component]
fn MailRow(mail: Mail, mails: RwSignal<Vec<Mail>>) -> impl IntoView {
    let id = mail.id;
    let dot_class = cn(&[UNREAD_DOT, dot_class_of(mail.is_unread)]);
    let star_label = format!("Star {}", mail.subject);
    let open = move |_: ev::MouseEvent| mails.update(|mails| change_mail(mails, id, read));
    let star = move |_: ev::MouseEvent| mails.update(|mails| change_mail(mails, id, flip_star));
    let archive = move |_: ev::MouseEvent| mails.update(|mails| change_mail(mails, id, move_mail));
    view! {
        <li class=MAIL_ROW>
            <button type="button" class=MAIL_FACE on:click=open>
                <span class=dot_class></span>
                <span class="flex min-w-0 flex-1 flex-col">
                    <span class="text-muted-foreground truncate text-xs">{mail.sender}</span>
                    <span class=subject_class_of(mail.is_unread)>{mail.subject}</span>
                </span>
                <span class="text-muted-foreground shrink-0 text-xs tabular-nums">{mail.time}</span>
            </button>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label=star_label
                attr:aria-pressed=mail.is_starred.to_string()
                on_click=star
            >
                <StarIcon class=star_class_of(mail.is_starred) />
            </Button>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                class="text-muted-foreground"
                attr:aria-label=move_label_of(mail.folder)
                on_click=archive
            >
                {move_icon(mail.folder)}
            </Button>
        </li>
    }
}

#[component]
pub fn Sidebar05() -> impl IntoView {
    let mails = RwSignal::new(first_mails());
    let account = RwSignal::new(ACCOUNTS[0].id);
    let folder = RwSignal::new(Folder::Inbox);
    let open_account = Signal::derive(move || account_of(account.get()));
    let shown = Memo::new(move |_| {
        let account = account.get();
        let folder = folder.get();
        mails.with(|mails| shown_mails(mails, account, folder))
    });
    let has_mail = move || shown.with(|shown| !shown.is_empty());
    let unread = Memo::new(move |_| {
        let account = account.get();
        mails.with(|mails| unread_in(mails, account))
    });
    let title = Signal::derive(move || folder.get().label().to_string());
    let folders = move || {
        let folders = Folder::ALL.into_iter().map(move |option| {
            let is_active = Signal::derive(move || folder.get() == option);
            let has_count = move || option == Folder::Inbox && unread.get() > 0;
            let choose = move |_: ev::MouseEvent| folder.set(option);
            view! {
                <SidebarMenuItem>
                    <SidebarMenuButton is_active=is_active on_click=choose>
                        {glyph(option.icon())}
                        <span class="min-w-0 flex-1 truncate">{option.label()}</span>
                    </SidebarMenuButton>
                    <Show when=has_count>
                        <SidebarMenuBadge>{move || unread.get()}</SidebarMenuBadge>
                    </Show>
                </SidebarMenuItem>
            }
        });
        folders.collect_view()
    };
    let empty = move || {
        view! {
            <div class=NO_MAIL>
                <MailOpenIcon class="size-5" />
                {move || format!("Nothing in {}", folder.get().label())}
            </div>
        }
    };
    view! {
        <DemoFrame>
            <SidebarProvider
                contained=true
                breakpoint=SidebarBreakpoint::Compact
                class="h-full"
            >
                <AccountRail mails=mails account=account />
                <Sidebar label="Mail folders" width="12.5rem">
                    <SidebarHeader>
                        <div class="flex flex-col px-2 pt-1">
                            <p class="truncate text-sm font-semibold">
                                {move || open_account.get().label}
                            </p>
                            <p class="text-muted-foreground truncate text-xs">
                                {move || open_account.get().address}
                            </p>
                        </div>
                    </SidebarHeader>
                    <SidebarContent>
                        <SidebarGroup>
                            <SidebarMenu>{folders}</SidebarMenu>
                        </SidebarGroup>
                    </SidebarContent>
                </Sidebar>
                <SidebarInset>
                    <PageBar title=title />
                    <Show when=has_mail fallback=empty>
                        <ul class="flex flex-1 flex-col gap-px overflow-y-auto px-2 pb-3">
                            <For
                                each=move || shown.get()
                                key=|mail| (mail.id, mail.is_unread, mail.is_starred, mail.folder.label())
                                let:mail
                            >
                                <MailRow mail=mail mails=mails />
                            </For>
                        </ul>
                    </Show>
                </SidebarInset>
            </SidebarProvider>
            <LiveRegion message=Signal::derive(move || unread_text(unread.get())) />
        </DemoFrame>
    }
}
