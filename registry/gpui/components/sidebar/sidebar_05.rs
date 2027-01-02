use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{
    ArchiveIcon, ArchiveRestoreIcon, BriefcaseIcon, HomeIcon, Icon, InboxIcon, MailOpenIcon,
    SendIcon, StarIcon, StoreIcon,
};
use ndekoui_gpui::position::Side;
use ndekoui_gpui::prelude::*;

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

fn rail_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.05))
        .relative()
        .z(10)
        .flex()
        .w_12()
        .flex_shrink_0()
        .flex_col()
        .items_center()
        .gap_1p5()
        .py_2p5()
}

fn rail_button_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .relative()
        .flex()
        .size_8()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.06)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .when_data("aria-pressed", |look| {
            look.bg(theme().card)
                .text_color(theme().foreground)
                .shadow_css(&[
                    BoxShadow::new(px(0.0), px(1.0), black().opacity(0.08)).blur_radius(px(2.0))
                ])
        })
        .svg_look(|look| look.size_4())
}

fn rail_dot_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .absolute()
        .top_1()
        .right_1()
        .size_1p5()
        .rounded_full()
}

fn mail_row_look() -> Look {
    Look::new()
        .group("mail")
        .flex()
        .items_center()
        .gap_1()
        .rounded(theme().radius_lg)
        .pr_1p5()
        .transition(Moves::COLORS | Moves::OPACITY, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
        .motion_reduce(|look| look.no_transition())
        .starting(|look| look.opacity(0.0))
}

fn mail_face_look() -> Look {
    Look::new()
        .flex()
        .min_w_0()
        .flex_1()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .px_2p5()
        .py_2()
        .text_left()
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn unread_dot_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .size_1p5()
        .flex_shrink_0()
        .rounded_full()
        .transition(Moves::OPACITY, 150, Curve::Default)
}

fn no_mail_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .flex_1()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_2()
        .pb_12()
        .text_size(px(13.0))
}

fn dot_look_of(is_unread: bool) -> Look {
    if is_unread {
        return Look::new().opacity(1.0);
    }
    Look::new().opacity(0.0)
}

fn subject_look_of(is_unread: bool) -> Look {
    if is_unread {
        return Look::new()
            .truncate()
            .text_size(px(13.0))
            .font_weight(FontWeight::MEDIUM);
    }
    Look::new()
        .text_color(theme().muted_foreground)
        .truncate()
        .text_size(px(13.0))
}

fn star_look_of(is_starred: bool) -> Look {
    if is_starred {
        return Look::new()
            .text_color(theme().warning_foreground)
            .using(|look, vars| look.fill(vars.current()));
    }
    Look::new().text_color(theme().muted_foreground)
}

struct AccountRail {
    key: Key,
    mails: Signal<Vec<Mail>>,
    account: Signal<&'static str>,
}

component!(AccountRail);

impl AccountRail {
    #[track_caller]
    pub fn new(mails: Signal<Vec<Mail>>, account: Signal<&'static str>) -> Self {
        Self {
            key: Key::here(),
            mails,
            account,
        }
    }
}

impl RenderOnce for AccountRail {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { mails, account, .. } = self;

        let account = account;
        div()
            .look(rail_look())
            .role(Role::Navigation)
            .aria_label("Mail accounts")
            .children(ACCOUNTS.iter().map(|option| {
                Tooltip::new()
                    .key(option.id)
                    .child(
                        TooltipTrigger::new()
                            .look(rail_button_look())
                            .plain(true)
                            .aria_label(option.label)
                            .aria_pressed(account() == option.id)
                            .on_click({
                                let account = account.clone();
                                let option = option;
                                move |_| account.set(option.id)
                            })
                            .child(glyph(option.icon))
                            .when(unread_in(&mails.read(), option.id) > 0, |parent| {
                                parent.child(div().look(rail_dot_look()))
                            }),
                    )
                    .child(TooltipContent::new().side(Side::Right).child(option.label))
            }))
    }
}

struct MailRow {
    key: Key,
    mail: Mail,
    mails: Signal<Vec<Mail>>,
}

component!(MailRow);

impl MailRow {
    #[track_caller]
    pub fn new(mail: Mail, mails: Signal<Vec<Mail>>) -> Self {
        Self {
            key: Key::here(),
            mail,
            mails,
        }
    }
}

impl RenderOnce for MailRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { mail, mails, .. } = self;

        let mails = mails;
        let id = mail.id;
        let dot_look = cn([unread_dot_look(), dot_look_of(mail.is_unread)]);
        let star_label = format!("Star {}", mail.subject);
        div()
            .look(mail_row_look())
            .child(
                html::button()
                    .look(mail_face_look())
                    .on_click({
                        let id = id.clone();
                        let mails = mails.clone();
                        move |_| change_mail(&mut mails.write(), id, read)
                    })
                    .child(div().look(dot_look))
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_1().flex_col())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .truncate()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(mail.sender),
                            )
                            .child(
                                div()
                                    .look(subject_look_of(mail.is_unread))
                                    .child(mail.subject),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex_shrink_0()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(mail.time),
                    ),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label(star_label)
                    .aria_pressed(mail.is_starred)
                    .on_click({
                        let id = id.clone();
                        let mails = mails.clone();
                        move |_| change_mail(&mut mails.write(), id, flip_star)
                    })
                    .child(StarIcon::new().look(star_look_of(mail.is_starred))),
            )
            .child(
                Button::new()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label(move_label_of(mail.folder))
                    .on_click(move |_| change_mail(&mut mails.write(), id, move_mail))
                    .map(|parent| {
                        if mail.folder == Folder::Archive {
                            return parent.child(ArchiveRestoreIcon::new());
                        }
                        parent.child(ArchiveIcon::new())
                    }),
            )
    }
}

pub struct Sidebar05 {
    key: Key,
}

component!(Sidebar05);
ndekoui_gpui::default_new!(Sidebar05);

#[allow(dead_code)]
impl Sidebar05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Sidebar05 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mails = use_signal(window, cx, first_mails);
        let account = use_signal(window, cx, || ACCOUNTS[0].id);
        let folder = use_signal(window, cx, || Folder::Inbox);
        let open_account = account_of(account());
        let shown = shown_mails(&mails.read(), account(), folder());
        let is_empty = shown.is_empty();
        let unread = unread_in(&mails.read(), account());
        DemoFrame::new()
            .child(
                SidebarProvider::new()
                    .look(Look::new().h_full())
                    .contained(true)
                    .breakpoint(SidebarBreakpoint::Compact)
                    .child(AccountRail::new(mails, account))
                    .child(
                        Sidebar::new()
                            .label("Mail folders")
                            .width("12.5rem")
                            .child(
                                SidebarHeader::new().child(
                                    div()
                                        .look(Look::new().flex().flex_col().px_2().pt_1())
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .truncate()
                                                        .text_sm()
                                                        .line_height(rems(1.25))
                                                        .font_weight(FontWeight::SEMIBOLD),
                                                )
                                                .child(open_account.label),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .truncate()
                                                        .text_xs()
                                                        .line_height(rems(1.0)),
                                                )
                                                .child(open_account.address),
                                        ),
                                ),
                            )
                            .child(SidebarContent::new().child(SidebarGroup::new().child(
                                SidebarMenu::new().children(Folder::ALL.into_iter().map(
                                    |option| {
                                        SidebarMenuItem::new()
                                            .key(option.label())
                                            .child(
                                                SidebarMenuButton::new()
                                                    .is_active(folder() == option)
                                                    .on_click({
                                                        let folder = folder.clone();
                                                        let option = option.clone();
                                                        move |_| folder.set(option)
                                                    })
                                                    .child(glyph(option.icon()))
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .min_w_0()
                                                                    .flex_1()
                                                                    .truncate(),
                                                            )
                                                            .child(option.label()),
                                                    ),
                                            )
                                            .when(option == Folder::Inbox && unread > 0, |parent| {
                                                parent.child(
                                                    SidebarMenuBadge::new()
                                                        .child(unread.to_string()),
                                                )
                                            })
                                    },
                                )),
                            ))),
                    )
                    .child(
                        SidebarInset::new()
                            .child(PageBar::new().title(folder().label()))
                            .map(|parent| {
                                if is_empty {
                                    return parent.child(
                                        div()
                                            .look(no_mail_look())
                                            .child(MailOpenIcon::new().look(Look::new().size_5()))
                                            .child(format!("Nothing in {}", folder().label())),
                                    );
                                }
                                parent.child(
                                    div()
                                        .look(
                                            Look::new()
                                                .flex()
                                                .flex_1()
                                                .flex_col()
                                                .gap_px()
                                                .overflow_y_scroll()
                                                .px_2()
                                                .pb_3(),
                                        )
                                        .role(Role::List)
                                        .children(shown.into_iter().map(|mail| {
                                            MailRow::new(mail.clone(), mails)
                                                .key(mail.id.to_string())
                                        })),
                                )
                            }),
                    ),
            )
            .child(LiveRegion::new().message(unread_text(unread)))
    }
}
