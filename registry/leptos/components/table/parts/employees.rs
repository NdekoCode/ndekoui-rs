use leptos::prelude::*;
use ndekoui_leptos::date::CalendarDate;
use ndekoui_leptos::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};

use crate::components::ui::badge::{Badge, BadgeVariant};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Active,
    Inactive,
    Pending,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Performance {
    Excellent,
    Good,
    Average,
    Poor,
}

pub struct Employee {
    pub name: &'static str,
    pub email: &'static str,
    pub location: &'static str,
    pub status: Status,
    pub balance: i32,
    pub department: &'static str,
    pub role: &'static str,
    pub join_date: &'static str,
    pub last_active: &'static str,
    pub performance: Performance,
}

pub const EMPLOYEES: &[Employee] = &[
    Employee {
        name: "Jordan Hayes",
        email: "jordan.hayes@example.com",
        location: "Toronto, Canada",
        status: Status::Active,
        balance: 1250,
        department: "Engineering",
        role: "Staff engineer",
        join_date: "2021-03-14",
        last_active: "2026-11-04",
        performance: Performance::Excellent,
    },
    Employee {
        name: "Anna Novak",
        email: "anna.novak@example.com",
        location: "Prague, Czechia",
        status: Status::Active,
        balance: 600,
        department: "Design",
        role: "Product designer",
        join_date: "2022-07-01",
        last_active: "2026-11-05",
        performance: Performance::Good,
    },
    Employee {
        name: "Kenji Watanabe",
        email: "kenji.watanabe@example.com",
        location: "Osaka, Japan",
        status: Status::Inactive,
        balance: 650,
        department: "Finance",
        role: "Analyst",
        join_date: "2019-10-21",
        last_active: "2026-08-30",
        performance: Performance::Average,
    },
    Employee {
        name: "Lina Haddad",
        email: "lina.haddad@example.com",
        location: "Lyon, France",
        status: Status::Active,
        balance: 0,
        department: "Marketing",
        role: "Content lead",
        join_date: "2023-01-09",
        last_active: "2026-11-03",
        performance: Performance::Good,
    },
    Employee {
        name: "Ama Mensah",
        email: "ama.mensah@example.com",
        location: "Accra, Ghana",
        status: Status::Pending,
        balance: -1000,
        department: "Sales",
        role: "Account executive",
        join_date: "2025-05-19",
        last_active: "2026-10-28",
        performance: Performance::Excellent,
    },
];

/// A column of the employee tables, in their order.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum EmployeeColumn {
    Name,
    Email,
    Location,
    Status,
    Balance,
    Department,
    Role,
    JoinDate,
    LastActive,
    Performance,
}

pub const EMPLOYEE_COLUMNS: [EmployeeColumn; 10] = [
    EmployeeColumn::Name,
    EmployeeColumn::Email,
    EmployeeColumn::Location,
    EmployeeColumn::Status,
    EmployeeColumn::Balance,
    EmployeeColumn::Department,
    EmployeeColumn::Role,
    EmployeeColumn::JoinDate,
    EmployeeColumn::LastActive,
    EmployeeColumn::Performance,
];

/// The width of a column before it is resized, as TanStack Table's default.
pub const DEFAULT_COLUMN_SIZE: f64 = 150.0;

const SHORT_MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

pub fn label_of(column: EmployeeColumn) -> &'static str {
    match column {
        EmployeeColumn::Name => "Name",
        EmployeeColumn::Email => "Email",
        EmployeeColumn::Location => "Location",
        EmployeeColumn::Status => "Status",
        EmployeeColumn::Balance => "Balance",
        EmployeeColumn::Department => "Department",
        EmployeeColumn::Role => "Role",
        EmployeeColumn::JoinDate => "Join date",
        EmployeeColumn::LastActive => "Last active",
        EmployeeColumn::Performance => "Performance",
    }
}

pub fn is_figure_column(column: EmployeeColumn) -> bool {
    column == EmployeeColumn::Balance
}

/// The alignment of a column's head and cells: figures sit right.
pub fn align_class_of(column: EmployeeColumn) -> &'static str {
    if is_figure_column(column) {
        return "text-right tabular-nums";
    }
    ""
}

pub fn status_text(status: Status) -> &'static str {
    match status {
        Status::Active => "Active",
        Status::Inactive => "Inactive",
        Status::Pending => "Pending",
    }
}

fn status_variants_of(status: Status) -> BadgeVariant {
    match status {
        Status::Active => BadgeVariant::Success,
        Status::Inactive => BadgeVariant::Secondary,
        Status::Pending => BadgeVariant::Warning,
    }
}

pub fn performance_text(performance: Performance) -> &'static str {
    match performance {
        Performance::Excellent => "Excellent",
        Performance::Good => "Good",
        Performance::Average => "Average",
        Performance::Poor => "Poor",
    }
}

/// The rank of a performance, lowest first.
pub fn performance_rank(performance: Performance) -> u8 {
    match performance {
        Performance::Poor => 0,
        Performance::Average => 1,
        Performance::Good => 2,
        Performance::Excellent => 3,
    }
}

fn currency(value: f64) -> String {
    let options = NumberFormatOptions {
        style: NumberStyle::Currency(Currency::Usd),
        ..NumberFormatOptions::new()
    };
    let format = NumberFormat::new(NumberLocale::EnUs, &options);
    let Ok(format) = format else {
        return value.to_string();
    };
    format.format(value)
}

/// An ISO date as a medium US date, such as `Mar 14, 2021`.
pub fn day_of(iso_date: &str) -> String {
    let Some(date) = CalendarDate::parse_iso(iso_date) else {
        return iso_date.to_string();
    };
    let month_index = date.month() as usize - 1;
    let month = SHORT_MONTHS[month_index];
    format!("{month} {}, {}", date.day(), date.year())
}

/// What a cell of `column` shows for `employee`.
pub fn employee_cell(employee: &'static Employee, column: EmployeeColumn) -> AnyView {
    match column {
        EmployeeColumn::Name => {
            view! { <span class="font-medium">{employee.name}</span> }.into_any()
        }
        EmployeeColumn::Email => {
            view! { <span class="text-muted-foreground">{employee.email}</span> }.into_any()
        }
        EmployeeColumn::Location => employee.location.into_any(),
        EmployeeColumn::Status => {
            let variant = status_variants_of(employee.status);
            let text = status_text(employee.status);
            view! { <Badge variant=variant>{text}</Badge> }.into_any()
        }
        EmployeeColumn::Balance => currency(f64::from(employee.balance)).into_any(),
        EmployeeColumn::Department => employee.department.into_any(),
        EmployeeColumn::Role => employee.role.into_any(),
        EmployeeColumn::JoinDate => day_of(employee.join_date).into_any(),
        EmployeeColumn::LastActive => day_of(employee.last_active).into_any(),
        EmployeeColumn::Performance => performance_text(employee.performance).into_any(),
    }
}
