//! numbers.rs: read and write whole numbers in text without going through `String`. Standard library only, no `unsafe`.
//! From ultra-optimization (MIT). It accepts and refuses exactly what `str::parse` does, and writes what `{}` writes.
//!
//! ```ignore
//! mod numbers;
//! let n: Option<i64> = numbers::i64(b"-42");    // None where "-42".parse::<i64>() would be an error
//! let n: Option<u64> = numbers::u64(b"42");
//! numbers::push(&mut out, 42u64);               // out: Vec<u8>. Write it to the file in one piece at the end
//! numbers::push_signed(&mut out, -42);
//! ```
//! It works on bytes. If the program refuses a file that is not UTF-8 (as `read_to_string` does), or cuts at white space
//! beyond ASCII (as `split_whitespace` and `trim` do), keep that behaviour.

/// The same as `str::parse::<u64>`
pub fn u64(text: &[u8]) -> Option<u64> {
    let digits = text.strip_prefix(b"+").unwrap_or(text);
    if digits.is_empty() {
        return None;
    }
    // 19 digits always fit into a u64
    let (first, rest) = digits.split_at(digits.len().min(19));
    let mut all = 0u64;
    let mut bad = false;
    for &b in first {
        let digit = b.wrapping_sub(b'0');
        bad |= digit > 9;
        all = all.wrapping_mul(10).wrapping_add(u64::from(digit));
    }
    if bad {
        return None;
    }
    rest.iter().try_fold(all, |all, &b| {
        let digit = b.wrapping_sub(b'0');
        if digit > 9 { None } else { all.checked_mul(10)?.checked_add(u64::from(digit)) }
    })
}

/// The same as `str::parse::<i64>`
pub fn i64(text: &[u8]) -> Option<i64> {
    match text.strip_prefix(b"-") {
        // "-+5" is not a number
        Some([b'+', ..]) => None,
        Some(digits) => 0i64.checked_sub_unsigned(self::u64(digits)?),
        None => i64::try_from(self::u64(text)?).ok(),
    }
}

/// The same as `write!(out, "{n}")`
pub fn push(out: &mut Vec<u8>, mut n: u64) {
    let mut digits = [0u8; 20];
    let mut at = digits.len();
    loop {
        at -= 1;
        digits[at] = b'0' + (n % 10) as u8;
        n /= 10;
        if n == 0 {
            break;
        }
    }
    out.extend_from_slice(&digits[at..]);
}

/// The same as `write!(out, "{n}")` for numbers that can be negative
pub fn push_signed(out: &mut Vec<u8>, n: i64) {
    if n < 0 {
        out.push(b'-');
    }
    push(out, n.unsigned_abs());
}
