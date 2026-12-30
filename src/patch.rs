//! What makes one save out of another, so that only the bytes that change travel.
//!
//! `conchiglia_core::cloud::patch` is the same, and has the same tests.

use crate::protocol::MAX_SAVE;

/// Fewer equal bytes than these are sent again: saying where they are takes as much.
const WORTH_SKIPPING: usize = 4;
/// Where a save has ended, it is erased memory.
const ERASED: u8 = 0xFF;

/// What makes `new` out of `old`.
pub fn diff(old: &[u8], new: &[u8]) -> Vec<u8> {
    let mut patch = Vec::new();
    push(&mut patch, new.len());
    let mut done = 0;
    let mut at = 0;
    loop {
        at += same(old, new, at);
        if at == new.len() {
            return patch;
        }
        let start = at;
        // Until the next bytes worth skipping.
        let end = loop {
            at += 1;
            while at < new.len() && new[at] != byte(old, at) {
                at += 1;
            }
            let equal = same(old, new, at);
            if equal >= WORTH_SKIPPING || at + equal == new.len() {
                break at;
            }
            at += equal;
        };
        push(&mut patch, start - done);
        push(&mut patch, end - start);
        patch.extend_from_slice(&new[start..end]);
        done = end;
    }
}

/// `None` if the patch makes no sense.
pub fn apply(old: &[u8], mut patch: &[u8]) -> Option<Vec<u8>> {
    let len = pull(&mut patch).filter(|l| *l <= MAX_SAVE)?;
    let mut new = old[..old.len().min(len)].to_vec();
    new.resize(len, ERASED);
    let mut at = 0_usize;
    while !patch.is_empty() {
        at = at.checked_add(pull(&mut patch)?)?;
        let count = pull(&mut patch)?;
        let bytes = patch.split_off(..count)?;
        new.get_mut(at..at.checked_add(count)?)?
            .copy_from_slice(bytes);
        at += count;
    }
    Some(new)
}

fn byte(old: &[u8], at: usize) -> u8 {
    old.get(at).copied().unwrap_or(ERASED)
}

/// How many bytes are the same from `at` on.
fn same(old: &[u8], new: &[u8], at: usize) -> usize {
    const PIECE: usize = 64;
    let mut end = at;
    // Whole pieces at once, since nearly everything is.
    while let (Some(a), Some(b)) = (old.get(end..end + PIECE), new.get(end..end + PIECE))
        && a == b
    {
        end += PIECE;
    }
    while end < new.len() && new[end] == byte(old, end) {
        end += 1;
    }
    end - at
}

fn push(patch: &mut Vec<u8>, mut number: usize) {
    while number > 0x7F {
        patch.push(number as u8 | 0x80);
        number >>= 7;
    }
    patch.push(number as u8);
}

fn pull(patch: &mut &[u8]) -> Option<usize> {
    let mut number = 0;
    // Saves are far smaller than four of these can tell.
    for shift in [0, 7, 14, 21] {
        let byte = *patch.split_off_first()?;
        number |= usize::from(byte & 0x7F) << shift;
        if byte < 0x80 {
            return Some(number);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn makes_the_new_save_out_of_the_old_one() {
        // The example in `PROTOCOL.md`.
        let patch = [6, 1, 2, b'X', b'Y'];
        assert_eq!(diff(b"abc", b"aXY\xFF\xFF\xFF"), patch);
        assert_eq!(apply(b"abc", &patch).unwrap(), b"aXY\xFF\xFF\xFF");

        let long: Vec<u8> = (0..100_000_u64).map(|i| ((i * i) >> 7) as u8).collect();
        let mut changed = long.clone();
        for at in [0, 1, 5, 6, 700, 64_000, 99_999] {
            changed[at] ^= 0x55;
        }
        assert!(diff(&long, &changed).len() < 40);
        let saves: [&[u8]; 8] = [
            b"",
            b"a",
            b"\xFF\xFF",
            b"abcdefgh",
            b"abXdeXgh",
            b"abcdefgh\xFF\xFFi",
            &long,
            &changed,
        ];
        for old in saves {
            assert!(diff(old, old).len() <= 3, "only the length");
            for new in saves {
                assert_eq!(apply(old, &diff(old, new)).as_deref(), Some(new));
            }
        }
    }

    #[test]
    fn refuses_nonsense() {
        for patch in [
            &b""[..],
            // Too long, or longer than any number.
            b"\xFF\xFF\xFF\x7F",
            b"\x80\x80\x80\x80\x01",
            // Cut short.
            b"\x04\x01",
            b"\x04\x01\x02a",
            // Beyond the end.
            b"\x04\x03\x02ab",
            b"\x04\xFF\xFF\xFF\x7F\x00",
        ] {
            assert_eq!(apply(b"abcd", patch), None, "{patch:?}");
        }
    }
}
