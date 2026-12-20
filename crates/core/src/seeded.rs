const FNV_OFFSET: u32 = 2_166_136_261;
const FNV_PRIME: u32 = 16_777_619;

pub fn hash_of(text: &str) -> u32 {
    let mut hash = FNV_OFFSET;
    for character in text.chars() {
        let code = u32::from(character);
        hash ^= code;
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    hash
}

pub fn picked_from<T>(items: &[T], hash: u32, shift: u32) -> Option<&T> {
    let bits = hash.wrapping_shr(shift);
    let bits = usize::try_from(bits).ok()?;
    let count = items.len();
    let index = bits.checked_rem(count)?;
    items.get(index)
}
