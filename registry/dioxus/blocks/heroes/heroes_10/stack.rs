use super::data::{BASE_COUNT, DEMO_NAMES, INITIAL_NAMES, KEPT_COUNT, Member};

#[derive(Clone, PartialEq)]
pub struct Stack {
    /// Newest first.
    pub members: Vec<Member>,
    pub count: u32,
    pub next_demo: usize,
}

fn member_of((id, name): (u32, &&str)) -> Member {
    Member {
        id,
        name: name.to_string(),
    }
}

pub fn initial_stack() -> Stack {
    let named = (0_u32..).zip(INITIAL_NAMES.iter());
    let members = named.map(member_of);
    Stack {
        members: members.collect(),
        count: BASE_COUNT,
        next_demo: 0,
    }
}

/// One more person on the list, at the front of the stack, which keeps
/// `KEPT_COUNT` avatars.
pub fn with_join(stack: &mut Stack, name: &str) {
    stack.count += 1;
    let member = Member {
        id: stack.count,
        name: name.to_string(),
    };
    stack.members.insert(0, member);
    stack.members.truncate(KEPT_COUNT);
}

/// The next demonstration name joins the list.
pub fn with_demo_join(stack: &mut Stack) {
    let position = stack.next_demo % DEMO_NAMES.len();
    let name = DEMO_NAMES[position];
    with_join(stack, name);
    stack.next_demo += 1;
}
