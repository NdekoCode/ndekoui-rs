//! Values drawn from a text, the same on the server and in the browser, so
//! a picture generated from a name never changes between two renders: the
//! math of ndekoui's `lib/seeded.ts`, number for number.
//!
//! ```
//! use ndekoui_core::seeded::{hash_of, picked_from};
//!
//! let hash = hash_of("Lena Fischer");
//! let shape = picked_from(&["circle", "square", "star"], hash, 14);
//! assert_eq!(shape, Some(&"circle"));
//! ```

/// FNV-1a's offset basis.
const FNV_OFFSET: u32 = 2_166_136_261;
/// FNV-1a's prime.
const FNV_PRIME: u32 = 16_777_619;

/// A number drawn from a text, the same on the server and in the browser,
/// so a picture generated from a name never changes between two renders.
/// It is FNV-1a over the text's code points, as ndekoui's `hashOf` reads
/// them, so both give the same number for the same text.
pub fn hash_of(text: &str) -> u32 {
    let mut hash = FNV_OFFSET;
    for character in text.chars() {
        let code = u32::from(character);
        hash ^= code;
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    hash
}

/// One entry of a list, chosen by the bits of a hash from `shift` upwards.
/// The shift counts modulo 32, as JavaScript's `>>>` does. `None` only for
/// an empty list, where ndekoui's `pickedFrom` gives `undefined`.
pub fn picked_from<T>(items: &[T], hash: u32, shift: u32) -> Option<&T> {
    let bits = hash.wrapping_shr(shift);
    let bits = usize::try_from(bits).ok()?;
    let count = items.len();
    let index = bits.checked_rem(count)?;
    items.get(index)
}
