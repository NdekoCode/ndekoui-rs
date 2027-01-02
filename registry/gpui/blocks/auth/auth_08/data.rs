pub const PRODUCT_NAME: &str = "Lanternby";

pub const CREATE_MS: u64 = 1100;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct RoleName {
    pub id: &'static str,
    pub label: &'static str,
    pub line: &'static str,
    pub form_title: &'static str,
    pub detail_label: &'static str,
    pub detail_placeholder: &'static str,
    pub detail_problem: &'static str,
    pub choice_label: &'static str,
    pub choices: &'static [&'static str],
    pub submit_label: &'static str,
    pub done_line: &'static str,
}

pub static ROLES: [RoleName; 3] = [
    RoleName {
        id: "teach",
        label: "I teach",
        line: "Plan lessons, hand out work and read answers in one place.",
        form_title: "Set up your classroom",
        detail_label: "Class name",
        detail_placeholder: "Year 9 Biology",
        detail_problem: "Name your first class",
        choice_label: "Who do you teach?",
        choices: &["Ages 5 to 10", "Ages 11 to 15", "Ages 16 to 18", "Adults"],
        submit_label: "Open my classroom",
        done_line: "Your classroom is open. Share its code when you are ready for students.",
    },
    RoleName {
        id: "learn",
        label: "I am learning",
        line: "Join a class with a code, or study on your own.",
        form_title: "Join your class",
        detail_label: "Class code",
        detail_placeholder: "FERN-27",
        detail_problem: "Enter the code your teacher gave you",
        choice_label: "How much time do you have each day?",
        choices: &["10 minutes", "20 minutes", "40 minutes"],
        submit_label: "Join the class",
        done_line: "Your teacher can see that you joined. Your first lesson is ready.",
    },
    RoleName {
        id: "school",
        label: "I run a school",
        line: "Bring every teacher, class and timetable together.",
        form_title: "Register your school",
        detail_label: "School name",
        detail_placeholder: "Alder Vale School",
        detail_problem: "Enter the name of your school",
        choice_label: "How many students?",
        choices: &["Up to 200", "201 to 800", "More than 800"],
        submit_label: "Register the school",
        done_line: "The school is registered. Teachers can join with their school email.",
    },
];

pub fn role_of(id: &str) -> Option<&'static RoleName> {
    ROLES.iter().find(|role| role.id == id)
}
