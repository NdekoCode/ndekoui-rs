//! Numbers as JavaScript rounds, prints and turns them (`Math.sin`,
//! `Math.cos`), so the styles and values built here read as the ones
//! ndekoui's React parts write.

/// `Math.round`: a half goes up, toward positive infinity.
pub(crate) fn js_round(value: f64) -> f64 {
    let floor = value.floor();
    let fraction = value - floor;
    let goes_up = fraction >= 0.5;
    if goes_up {
        return floor + 1.0;
    }
    floor
}

/// Below this magnitude, and from the next one on, JavaScript prints a
/// number with an exponent.
const SMALLEST_PLAIN_NUMBER: f64 = 1e-6;
const LARGEST_PLAIN_NUMBER: f64 = 1e21;

/// A number as JavaScript prints it: the shortest form that reads back the
/// same, 0 for -0, and an exponent below a millionth and from 1e21 on.
pub(crate) fn js_number(value: f64) -> String {
    let is_zero = value == 0.0;
    if is_zero {
        return "0".to_string();
    }
    let is_infinite = value.is_infinite();
    if is_infinite {
        return infinity_of(value);
    }
    let magnitude = value.abs();
    let is_tiny = magnitude < SMALLEST_PLAIN_NUMBER;
    if is_tiny {
        return format!("{value:e}");
    }
    let is_huge = magnitude >= LARGEST_PLAIN_NUMBER;
    if is_huge {
        let written = format!("{value:e}");
        return written.replace('e', "e+");
    }
    format!("{value}")
}

fn infinity_of(value: f64) -> String {
    let is_negative = value < 0.0;
    if is_negative {
        return "-Infinity".to_string();
    }
    "Infinity".to_string()
}

/// More fractional digits than the exact value of any `f64` has, so the
/// printed digits are exact.
const EXACT_DIGITS: usize = 1100;

/// `Number.prototype.toFixed`: `value` with `digits` decimals, rounded from
/// its exact binary value, a tie going up in magnitude. -0 prints as 0, a
/// magnitude from 1e21 on as JavaScript prints numbers.
#[allow(dead_code, reason = "the agent run item prints its durations with it")]
pub(crate) fn js_to_fixed(value: f64, digits: u8) -> String {
    let is_finite = value.is_finite();
    if !is_finite {
        return js_number(value);
    }
    let is_negative = value < 0.0;
    let sign = sign_of(is_negative);
    let magnitude = value.abs();
    let is_huge = magnitude >= LARGEST_PLAIN_NUMBER;
    if is_huge {
        let written = js_number(magnitude);
        return format!("{sign}{written}");
    }
    let fixed = fixed_magnitude(magnitude, usize::from(digits));
    format!("{sign}{fixed}")
}

fn sign_of(is_negative: bool) -> &'static str {
    if is_negative {
        return "-";
    }
    ""
}

/// The digits of a magnitude below 1e21 with `digits` decimals: its exact
/// digits cut after them, plus one when the next digit is 5 or more.
fn fixed_magnitude(magnitude: f64, digits: usize) -> String {
    let exact = format!("{magnitude:.EXACT_DIGITS$}");
    let (whole, fraction) = exact.split_once('.').unwrap_or((exact.as_str(), ""));
    let kept = &fraction[..digits];
    let next = fraction.as_bytes()[digits];
    let mut number: Vec<u8> = whole.bytes().chain(kept.bytes()).collect();
    let rounds_up = next >= b'5';
    if rounds_up {
        add_one(&mut number);
    }
    with_point(&number, digits)
}

/// Adds one to a number written in decimal digits.
fn add_one(number: &mut Vec<u8>) {
    for digit in number.iter_mut().rev() {
        let is_nine = *digit == b'9';
        if !is_nine {
            *digit += 1;
            return;
        }
        *digit = b'0';
    }
    number.insert(0, b'1');
}

/// The digits of `number` with a point before the last `digits`, without
/// leading zeros but one before the point.
fn with_point(number: &[u8], digits: usize) -> String {
    let first_digit = number.iter().position(|digit| *digit != b'0');
    let start = first_digit.unwrap_or(number.len());
    let significant = &number[start..];
    let shortest = digits + 1;
    let padding = shortest.saturating_sub(significant.len());
    let mut written = "0".repeat(padding);
    let digits_text = String::from_utf8_lossy(significant);
    written.push_str(&digits_text);
    if digits == 0 {
        return written;
    }
    let point = written.len() - digits;
    written.insert(point, '.');
    written
}

/// `Math.sin` as Node returns it, bit for bit. V8 computes it with its own
/// port of fdlibm, and Node's arm64 build (measured on Node 24, Apple
/// silicon) fuses each product into the sum around it. `f64::sin` calls the
/// platform's math library instead, which gives another last bit for about
/// one value in 25 on macOS, and can differ between macOS and Linux.
/// `mul_add` rounds once, as IEEE 754 requires, so this result is the same
/// on every platform.
pub fn js_sin(value: f64) -> f64 {
    let word = magnitude_word(value);
    let needs_no_reduction = word <= QUARTER_PI_WORD;
    if needs_no_reduction {
        return kernel_sin(value, 0.0, false);
    }
    let is_finite = word < INFINITY_WORD;
    if !is_finite {
        return f64::NAN;
    }
    let (turns, head, tail) = rem_pio2(value);
    match turns & 3 {
        0 => kernel_sin(head, tail, true),
        1 => kernel_cos(head, tail),
        2 => -kernel_sin(head, tail, true),
        _ => -kernel_cos(head, tail),
    }
}

/// `Math.cos` as Node returns it, bit for bit, on every platform: see
/// `js_sin`.
pub fn js_cos(value: f64) -> f64 {
    let word = magnitude_word(value);
    let needs_no_reduction = word <= QUARTER_PI_WORD;
    if needs_no_reduction {
        return kernel_cos(value, 0.0);
    }
    let is_finite = word < INFINITY_WORD;
    if !is_finite {
        return f64::NAN;
    }
    let (turns, head, tail) = rem_pio2(value);
    match turns & 3 {
        0 => kernel_cos(head, tail),
        1 => -kernel_sin(head, tail, true),
        2 => -kernel_cos(head, tail),
        _ => kernel_sin(head, tail, true),
    }
}

// The sine and cosine below port V8's `src/base/ieee754.cc`, itself from
// fdlibm:
//
// Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved.
//
// Developed at SunSoft, a Sun Microsystems, Inc. business.
// Permission to use, copy, modify, and distribute this
// software is freely granted, provided that this notice
// is preserved.
//
// Every step keeps fdlibm's order of operations, since another order
// rounds differently. A product that fdlibm adds or subtracts within the
// same expression is fused with `mul_add`, as Node's build does; a product
// stays apart when it is used on its own, or when it is exact anyway (by
// 0.5, 8, 2^24 or a 33-bit piece of π/2). fdlibm reads a double's range
// from its high 32 bits, so the bounds below are high words.

/// The high word of π/4: up to it no reduction is needed.
const QUARTER_PI_WORD: u32 = 0x3FE9_21FB;
/// The high word of infinity: from it on, the value is not finite.
const INFINITY_WORD: u32 = 0x7FF0_0000;
/// The high word of 2^-27: below it the kernels return their first term.
const TINY_WORD: u32 = 0x3E40_0000;

const S1: f64 = f64::from_bits(0xBFC5_5555_5555_5549);
const S2: f64 = f64::from_bits(0x3F81_1111_1110_F8A6);
const S3: f64 = f64::from_bits(0xBF2A_01A0_19C1_61D5);
const S4: f64 = f64::from_bits(0x3EC7_1DE3_57B1_FE7D);
const S5: f64 = f64::from_bits(0xBE5A_E5E6_8A2B_9CEB);
const S6: f64 = f64::from_bits(0x3DE5_D93A_5ACF_D57C);

const C1: f64 = f64::from_bits(0x3FA5_5555_5555_554C);
const C2: f64 = f64::from_bits(0xBF56_C16C_16C1_5177);
const C3: f64 = f64::from_bits(0x3EFA_01A0_19CB_1590);
const C4: f64 = f64::from_bits(0xBE92_7E4F_809C_52AD);
const C5: f64 = f64::from_bits(0x3E21_EE9E_BDB4_B1C4);
const C6: f64 = f64::from_bits(0xBDA8_FAE9_BE88_38D4);

/// The high word of 0.3: below it the cosine kernel needs no split.
const COS_SPLIT_WORD: u32 = 0x3FD3_3333;
/// The high word of 0.78125: above it the cosine kernel splits off 0.28125.
const COS_FIXED_SPLIT_WORD: u32 = 0x3FE9_0000;
const COS_FIXED_SPLIT: f64 = 0.28125;

/// 53 bits of 2/π.
const INV_PIO2: f64 = f64::from_bits(0x3FE4_5F30_6DC9_C883);
/// The first 33 bits of π/2, and π/2 less them.
const PIO2_1: f64 = f64::from_bits(0x3FF9_21FB_5440_0000);
const PIO2_1T: f64 = f64::from_bits(0x3DD0_B461_1A62_6331);
/// The next 33 bits of π/2, and π/2 less the first 66.
const PIO2_2: f64 = f64::from_bits(0x3DD0_B461_1A60_0000);
const PIO2_2T: f64 = f64::from_bits(0x3BA3_198A_2E03_7073);
/// The next 33 bits of π/2, and π/2 less the first 99.
const PIO2_3: f64 = f64::from_bits(0x3BA3_198A_2E00_0000);
const PIO2_3T: f64 = f64::from_bits(0x397B_839A_2520_49C1);

/// The high word of π/2: there the first 33 bits of π/2 are not enough.
const HALF_PI_WORD: u32 = 0x3FF9_21FB;
/// The high word of 3π/4: below it the value is one quarter turn away.
const THREE_QUARTER_PI_WORD: u32 = 0x4002_D97C;
/// The high word of 2^19·π/2: up to it the reduction takes a few rounds.
const MEDIUM_WORD: u32 = 0x4139_21FB;

/// The high words of n·π/2 for n from 1 to 32.
const NPIO2_HW: [u32; 32] = [
    0x3FF921FB, 0x400921FB, 0x4012D97C, 0x401921FB, 0x401F6A7A, 0x4022D97C, 0x4025FDBB, 0x402921FB,
    0x402C463A, 0x402F6A7A, 0x4031475C, 0x4032D97C, 0x40346B9C, 0x4035FDBB, 0x40378FDB, 0x403921FB,
    0x403AB41B, 0x403C463A, 0x403DD85A, 0x403F6A7A, 0x40407E4C, 0x4041475C, 0x4042106C, 0x4042D97C,
    0x4043A28C, 0x40446B9C, 0x404534AC, 0x4045FDBB, 0x4046C6CB, 0x40478FDB, 0x404858EB, 0x404921FB,
];
/// fdlibm reads `NPIO2_HW` only below the 32nd multiple.
const CHECKED_MULTIPLES: i32 = 32;

/// 2/π in 24-bit chunks.
const TWO_OVER_PI: [i32; 66] = [
    0xA2_F983, 0x6E_4E44, 0x15_29FC, 0x27_57D1, 0xF5_34DD, 0xC0_DB62, 0x95_993C, 0x43_9041,
    0xFE_5163, 0xAB_DEBB, 0xC5_61B7, 0x24_6E3A, 0x42_4DD2, 0xE0_0649, 0x2E_EA09, 0xD1_921C,
    0xFE_1DEB, 0x1C_B129, 0xA7_3EE8, 0x82_35F5, 0x2E_BB44, 0x84_E99C, 0x70_26B4, 0x5F_7E41,
    0x39_91D6, 0x39_8353, 0x39_F49C, 0x84_5F8B, 0xBD_F928, 0x3B_1FF8, 0x97_FFDE, 0x05_980F,
    0xEF_2F11, 0x8B_5A0A, 0x6D_1F6D, 0x36_7ECF, 0x27_CB09, 0xB7_4F46, 0x3F_669E, 0x5F_EA2D,
    0x75_27BA, 0xC7_EBE5, 0xF1_7B3D, 0x07_39F7, 0x8A_5292, 0xEA_6BFB, 0x5F_B11F, 0x8D_5D08,
    0x56_0330, 0x46_FC7B, 0x6B_ABF0, 0xCF_BC20, 0x9A_F436, 0x1D_A9E3, 0x91_615E, 0xE6_1B08,
    0x65_9985, 0x5F_14A0, 0x68_408D, 0xFF_D880, 0x4D_7327, 0x31_0606, 0x15_56CA, 0x73_A8C9,
    0x60_E27B, 0xC0_8C6B,
];

/// π/2 in pieces of 24 bits.
const PI_OVER_TWO: [f64; 8] = [
    f64::from_bits(0x3FF9_21FB_4000_0000),
    f64::from_bits(0x3E74_442D_0000_0000),
    f64::from_bits(0x3CF8_4698_8000_0000),
    f64::from_bits(0x3B78_CC51_6000_0000),
    f64::from_bits(0x39F0_1B83_8000_0000),
    f64::from_bits(0x387A_2520_4000_0000),
    f64::from_bits(0x36E3_8222_8000_0000),
    f64::from_bits(0x3569_F31D_0000_0000),
];

const TWO24: f64 = 16_777_216.0;
const TWON24: f64 = 1.0 / TWO24;
/// The terms of 2/π the large reduction starts with, for double precision.
const START_TERMS: usize = 4;
/// Room for the chunks of the large reduction.
const CHUNKS: usize = 20;

/// The high 32 bits of a double with its sign cleared.
fn magnitude_word(value: f64) -> u32 {
    let bits = value.to_bits();
    let high = bits >> 32;
    let word = high as u32;
    word & 0x7FFF_FFFF
}

/// The biased exponent of a double.
fn exponent_of(value: f64) -> i32 {
    let bits = value.to_bits();
    let shifted = bits >> 52;
    let exponent = shifted & 0x7FF;
    exponent as i32
}

/// `value` times 2 to `exponent`, for an exponent from -1022 to 1023, where
/// the power is a normal double and the product exact.
fn scaled(value: f64, exponent: i32) -> f64 {
    let biased = exponent + 1023;
    let biased = biased as u64;
    let bits = biased << 52;
    let power = f64::from_bits(bits);
    value * power
}

fn negated_unless(value: f64, keeps_sign: bool) -> f64 {
    if keeps_sign {
        return value;
    }
    -value
}

/// The sine of `x + y` for |x| up to π/4, `y` the tail of a reduced value.
fn kernel_sin(x: f64, y: f64, has_tail: bool) -> f64 {
    let word = magnitude_word(x);
    let is_tiny = word < TINY_WORD;
    if is_tiny {
        return x;
    }
    let z = x * x;
    let v = z * x;
    let r = z.mul_add(S6, S5);
    let r = z.mul_add(r, S4);
    let r = z.mul_add(r, S3);
    let r = z.mul_add(r, S2);
    if !has_tail {
        let series = z.mul_add(r, S1);
        return v.mul_add(series, x);
    }
    let half_tail = 0.5 * y;
    let lead = v * r;
    let gap = half_tail - lead;
    let negated_tail = -y;
    let corrected = z.mul_add(gap, negated_tail);
    let negated_v = -v;
    let correction = negated_v.mul_add(S1, corrected);
    x - correction
}

/// The cosine of `x + y` for |x| up to π/4, `y` the tail of a reduced value.
fn kernel_cos(x: f64, y: f64) -> f64 {
    let word = magnitude_word(x);
    let is_tiny = word < TINY_WORD;
    if is_tiny {
        return 1.0;
    }
    let z = x * x;
    let r = z.mul_add(C6, C5);
    let r = z.mul_add(r, C4);
    let r = z.mul_add(r, C3);
    let r = z.mul_add(r, C2);
    let r = z.mul_add(r, C1);
    let r = z * r;
    let tail_product = x * y;
    let negated_product = -tail_product;
    let rest = z.mul_add(r, negated_product);
    let half_z = 0.5 * z;
    let needs_no_split = word < COS_SPLIT_WORD;
    if needs_no_split {
        let step = half_z - rest;
        return 1.0 - step;
    }
    let split = cos_split_of(word);
    let lead = 1.0 - split;
    let shifted = half_z - split;
    let step = shifted - rest;
    lead - step
}

/// A quarter of x cut to its high word, or 0.28125 above 0.78125: the part
/// the cosine kernel takes off exactly.
fn cos_split_of(word: u32) -> f64 {
    let is_large = word > COS_FIXED_SPLIT_WORD;
    if is_large {
        return COS_FIXED_SPLIT;
    }
    let quarter_word = word - 0x0020_0000;
    let high = u64::from(quarter_word);
    let bits = high << 32;
    f64::from_bits(bits)
}

/// `x` less its nearest multiple `n` of π/2, as a head and a tail, with
/// `n`. Only for a finite x above π/4 in magnitude.
fn rem_pio2(x: f64) -> (i32, f64, f64) {
    let magnitude = x.abs();
    let (turns, head, tail) = reduced_magnitude(magnitude);
    let is_negative = x < 0.0;
    if is_negative {
        return (-turns, -head, -tail);
    }
    (turns, head, tail)
}

fn reduced_magnitude(t: f64) -> (i32, f64, f64) {
    let word = magnitude_word(t);
    let is_one_turn = word < THREE_QUARTER_PI_WORD;
    if is_one_turn {
        return reduced_by_one_turn(t, word);
    }
    let is_medium = word <= MEDIUM_WORD;
    if is_medium {
        return reduced_medium(t, word);
    }
    reduced_large(t, word)
}

/// Below 3π/4: one quarter turn off.
fn reduced_by_one_turn(t: f64, word: u32) -> (i32, f64, f64) {
    let z = t - PIO2_1;
    let is_near_half_pi = word == HALF_PI_WORD;
    if is_near_half_pi {
        let z = z - PIO2_2;
        let head = z - PIO2_2T;
        let kept = z - head;
        let tail = kept - PIO2_2T;
        return (1, head, tail);
    }
    let head = z - PIO2_1T;
    let kept = z - head;
    let tail = kept - PIO2_1T;
    (1, head, tail)
}

/// Up to 2^19·π/2: the nearest multiple off, with 33 more bits of π/2 for
/// each round that the cancellation calls for.
fn reduced_medium(t: f64, word: u32) -> (i32, f64, f64) {
    let rounded = t.mul_add(INV_PIO2, 0.5);
    let turns = rounded as i32;
    let n = f64::from(turns);
    let taken = n * PIO2_1;
    let r = t - taken;
    let w = n * PIO2_1T;
    let head = r - w;
    let is_clear = is_clear_of_multiple(turns, word);
    if is_clear {
        return with_tail(turns, r, w, head);
    }
    let exponent = exponent_of(t);
    let lost = exponent - exponent_of(head);
    let needs_second_round = lost > 16;
    if !needs_second_round {
        return with_tail(turns, r, w, head);
    }
    let (r, w) = refined(r, n, PIO2_2, PIO2_2T);
    let head = r - w;
    let lost = exponent - exponent_of(head);
    let needs_third_round = lost > 49;
    if !needs_third_round {
        return with_tail(turns, r, w, head);
    }
    let (r, w) = refined(r, n, PIO2_3, PIO2_3T);
    let head = r - w;
    with_tail(turns, r, w, head)
}

/// fdlibm's quick check: away from the high word of the multiples of π/2
/// below the 32nd, the first round loses too few bits to need another.
fn is_clear_of_multiple(turns: i32, word: u32) -> bool {
    let is_checked = turns < CHECKED_MULTIPLES;
    if !is_checked {
        return false;
    }
    let index = turns - 1;
    let index = index as usize;
    NPIO2_HW[index] != word
}

/// The remainder `r` with 33 more bits of π/2 taken off, and the part of
/// π/2 still to take.
fn refined(r: f64, n: f64, part: f64, part_tail: f64) -> (f64, f64) {
    let taken = n * part;
    let next = r - taken;
    let kept = r - next;
    let rounding = kept - taken;
    let negated_rounding = -rounding;
    let w = n.mul_add(part_tail, negated_rounding);
    (next, w)
}

fn with_tail(turns: i32, r: f64, w: f64, head: f64) -> (i32, f64, f64) {
    let kept = r - head;
    let tail = kept - w;
    (turns, head, tail)
}

/// From 2^19·π/2 on: the remainder from as many bits of 2/π as it takes.
fn reduced_large(t: f64, word: u32) -> (i32, f64, f64) {
    let exponent_bits = word >> 20;
    let e0 = exponent_bits as i32 - 1046;
    let bits = t.to_bits();
    let low = bits & 0xFFFF_FFFF;
    let shift = e0 << 20;
    let signed_word = word as i32;
    let high_word = signed_word - shift;
    let high_word = u64::from(high_word as u32);
    let high = high_word << 32;
    let mut z = f64::from_bits(high | low);
    let mut chunks = [0.0; 3];
    for chunk in chunks.iter_mut().take(2) {
        *chunk = z.trunc();
        let rest = z - *chunk;
        z = rest * TWO24;
    }
    chunks[2] = z;
    let mut count = 3;
    while chunks[count - 1] == 0.0 {
        count -= 1;
    }
    rem_pio2_large(&chunks[..count], e0)
}

/// The sum of `x[j]·f[top - j]`, in fdlibm's order.
fn product_at(x: &[f64], f: &[f64; CHUNKS], top: usize) -> f64 {
    let mut sum = 0.0;
    for (j, chunk) in x.iter().enumerate() {
        sum = chunk.mul_add(f[top - j], sum);
    }
    sum
}

/// fdlibm's `__kernel_rem_pio2` for double precision: `x` holds |x| in
/// 24-bit chunks, scaled by 2^-e0.
fn rem_pio2_large(x: &[f64], e0: i32) -> (i32, f64, f64) {
    let jx = x.len() - 1;
    let jv = (e0 - 3) / 24;
    let jv = jv.max(0);
    let mut q0 = e0 - 24 * (jv + 1);
    let jv = jv as usize;

    let mut f = [0.0; CHUNKS];
    let last = jx + START_TERMS;
    for (i, slot) in f.iter_mut().enumerate().take(last + 1) {
        let at = jv + i;
        let is_before = at < jx;
        if !is_before {
            *slot = f64::from(TWO_OVER_PI[at - jx]);
        }
    }
    let mut q = [0.0; CHUNKS];
    for (i, slot) in q.iter_mut().enumerate().take(START_TERMS + 1) {
        *slot = product_at(x, &f, jx + i);
    }

    let mut iq = [0i32; CHUNKS];
    let mut jz = START_TERMS;
    let mut z;
    let mut n;
    let mut ih;
    loop {
        z = q[jz];
        for i in 0..jz {
            let scaled_down = TWON24 * z;
            let fw = scaled_down.trunc();
            let whole = TWO24 * fw;
            let rest = z - whole;
            iq[i] = rest as i32;
            z = q[jz - i - 1] + fw;
        }
        z = scaled(z, q0);
        let eighths = z * 0.125;
        let wraps = eighths.floor();
        z -= 8.0 * wraps;
        n = z as i32;
        z -= f64::from(n);
        ih = 0;
        let top = jz - 1;
        if q0 > 0 {
            let carried = iq[top] >> (24 - q0);
            n += carried;
            iq[top] -= carried << (24 - q0);
            ih = iq[top] >> (23 - q0);
        } else if q0 == 0 {
            ih = iq[top] >> 23;
        } else if z >= 0.5 {
            ih = 2;
        }
        if ih > 0 {
            n += 1;
            let mut carry = false;
            for chunk in iq.iter_mut().take(jz) {
                let j = *chunk;
                if carry {
                    *chunk = 0xFF_FFFF - j;
                    continue;
                }
                let is_set = j != 0;
                if is_set {
                    carry = true;
                    *chunk = 0x100_0000 - j;
                }
            }
            if q0 == 1 {
                iq[top] &= 0x7F_FFFF;
            }
            if q0 == 2 {
                iq[top] &= 0x3F_FFFF;
            }
            if ih == 2 {
                z = 1.0 - z;
                if carry {
                    z -= scaled(1.0, q0);
                }
            }
        }
        let is_exact = z == 0.0;
        if !is_exact {
            break;
        }
        let mut bits = 0;
        for chunk in &iq[START_TERMS..jz] {
            bits |= *chunk;
        }
        let needs_more = bits == 0;
        if !needs_more {
            break;
        }
        let mut k = 1;
        while k <= START_TERMS && iq[START_TERMS - k] == 0 {
            k += 1;
        }
        for i in jz + 1..=jz + k {
            f[jx + i] = f64::from(TWO_OVER_PI[jv + i]);
            q[i] = product_at(x, &f, jx + i);
        }
        jz += k;
    }

    if z == 0.0 {
        jz -= 1;
        q0 -= 24;
        while iq[jz] == 0 {
            jz -= 1;
            q0 -= 24;
        }
    } else {
        z = scaled(z, -q0);
        let is_wide = z >= TWO24;
        if is_wide {
            let scaled_down = TWON24 * z;
            let fw = scaled_down.trunc();
            let whole = TWO24 * fw;
            let rest = z - whole;
            iq[jz] = rest as i32;
            jz += 1;
            q0 += 24;
            iq[jz] = fw as i32;
        } else {
            iq[jz] = z as i32;
        }
    }

    let mut fw = scaled(1.0, q0);
    for i in (0..=jz).rev() {
        q[i] = fw * f64::from(iq[i]);
        fw *= TWON24;
    }
    let mut fq = [0.0; CHUNKS];
    for i in (0..=jz).rev() {
        let mut sum = 0.0;
        let reach = START_TERMS.min(jz - i);
        for k in 0..=reach {
            sum = PI_OVER_TWO[k].mul_add(q[i + k], sum);
        }
        fq[jz - i] = sum;
    }

    let mut sum = 0.0;
    for term in fq[..=jz].iter().rev() {
        sum += term;
    }
    let is_positive = ih == 0;
    let head = negated_unless(sum, is_positive);
    let mut rest = fq[0] - sum;
    for term in &fq[1..=jz] {
        rest += term;
    }
    let tail = negated_unless(rest, is_positive);
    (n & 7, head, tail)
}

#[cfg(test)]
mod tests {
    use super::{js_cos, js_sin, js_to_fixed};

    /// What `value.toFixed(digits)` gives in Node 24.
    const FIXED: [(f64, u8, &str); 31] = [
        (9.25, 1, "9.3"),
        (1.005, 2, "1.00"),
        (-0.0, 1, "0.0"),
        (2.5, 0, "3"),
        (0.5, 0, "1"),
        (1.5, 0, "2"),
        (-1.5, 0, "-2"),
        (1.45, 1, "1.4"),
        (99.99, 1, "100.0"),
        (123.456, 0, "123"),
        (0.000001, 7, "0.0000010"),
        (-0.0001, 2, "-0.00"),
        (f64::NAN, 2, "NaN"),
        (f64::INFINITY, 1, "Infinity"),
        (f64::NEG_INFINITY, 0, "-Infinity"),
        (1e21, 2, "1e+21"),
        (-1e21, 1, "-1e+21"),
        (1.23e-10, 2, "0.00"),
        (0.0, 3, "0.000"),
        (12.345, 2, "12.35"),
        (0.125, 2, "0.13"),
        (1234.5678, 1, "1234.6"),
        (999.95, 1, "1000.0"),
        (0.05, 1, "0.1"),
        (4.35, 1, "4.3"),
        (1e20, 2, "100000000000000000000.00"),
        (5e-324, 3, "0.000"),
        (0.1, 20, "0.10000000000000000555"),
        (3.0, 0, "3"),
        (65.4, 1, "65.4"),
        (1.0000000000000002, 15, "1.000000000000000"),
    ];

    #[test]
    fn prints_as_to_fixed_does() {
        for (value, digits, expected) in FIXED {
            let written = js_to_fixed(value, digits);
            assert_eq!(written, expected, "{value}.toFixed({digits})");
        }
    }

    /// `(x, Math.sin(x), Math.cos(x))` from Node 24 on Apple silicon, as bit
    /// patterns. Each row also differs from the platform's `f64::sin` or
    /// `f64::cos` on macOS, or from fdlibm without fused products.
    const TURNS: [(u64, u64, u64); 8] = [
        // (2 / 6) * (Math.PI * 2), chart-12's third label
        (
            0x4000_C152_382D_7365,
            0x3FEB_B67A_E858_4CAB,
            0xBFDF_FFFF_FFFF_FFFC,
        ),
        // (4 / 6) * (Math.PI * 2), chart-12's fifth label
        (
            0x4010_C152_382D_7365,
            0xBFEB_B67A_E858_4CA9,
            0xBFE0_0000_0000_0004,
        ),
        // -0.47123889803846897, below π/4
        (
            0xBFDE_28C7_31EB_6950,
            0xBFDD_0E2E_2B44_DE01,
            0x3FEC_8320_1D3D_2C6D,
        ),
        // -1.0927707957778208, one quarter turn away
        (
            0xBFF1_7BFD_3ADE_3BF2,
            0xBFEC_69B7_AAA4_8A83,
            0x3FDD_7114_CDAF_70F9,
        ),
        // 3.5342917352885173, a medium value
        (
            0x400C_463A_BECC_B2BB,
            0xBFD8_7DE2_A6AE_A960,
            0xBFED_906B_CF32_8D47,
        ),
        // -4.013985091785864, a medium value
        (
            0xC010_0E52_1B9F_684A,
            0x3FE8_8200_A935_1B21,
            0xBFE4_936C_8B4D_FA93,
        ),
        // -7.24321063549841e128, a large value
        (
            0xDAB0_B817_1572_2116,
            0x3FE1_C987_36ED_3638,
            0xBFEA_99DD_2295_FC9C,
        ),
        // 1.6917927310195678e55, a large value
        (
            0x4B66_1434_735D_5827,
            0xBFED_0773_67AA_16B8,
            0x3FDA_EE2C_1D40_71C7,
        ),
    ];

    #[test]
    fn turns_as_node_does() {
        for (input, sine, cosine) in TURNS {
            let value = f64::from_bits(input);
            let sin_bits = js_sin(value).to_bits();
            let cos_bits = js_cos(value).to_bits();
            assert_eq!(sin_bits, sine, "Math.sin({value})");
            assert_eq!(cos_bits, cosine, "Math.cos({value})");
        }
    }

    #[test]
    fn turns_infinity_into_nan() {
        let sine = js_sin(f64::INFINITY);
        let cosine = js_cos(f64::NEG_INFINITY);
        assert!(sine.is_nan());
        assert!(cosine.is_nan());
    }
}
