#![allow(dead_code, reason = "each item uses only some of the helpers")]

fn first_index_for(step: isize, count: usize) -> usize {
    if step > 0 {
        return 0;
    }
    count - 1
}

pub fn wrapped_index_of(current: Option<usize>, step: isize, count: usize) -> Option<usize> {
    if count == 0 {
        return None;
    }
    let Some(current) = current else {
        let first = first_index_for(step, count);
        return Some(first);
    };
    let length = count as isize;
    let moved = current as isize + step;
    let wrapped = moved.rem_euclid(length);
    Some(wrapped as usize)
}

pub fn active_id_of(ids: &[String], highlighted: Option<&str>) -> Option<String> {
    let still_listed = ids.iter().any(|id| Some(id.as_str()) == highlighted);
    if still_listed {
        return highlighted.map(str::to_string);
    }
    ids.first().cloned()
}
