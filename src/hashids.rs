//! The Hashids algorithm, a port of the PHP `Hashids\Hashids` class (`hashids/hashids` 5.x, the
//! library behind `vinkla/laravel-hashids`), character by character.
//!
//! Like the PHP library it works on Unicode characters, so multibyte alphabets and salts give the
//! same ids as PHP. Numbers are `u64`, the range of PHP's GMP and BCMath backends for ids.

use std::fmt;

use crate::error::AlphabetError;

/// The default alphabet of PHP's `Hashids\Hashids`.
pub const DEFAULT_ALPHABET: &str = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ1234567890";

const SEPS: &str = "cfhistuCFHISTU";
const GUARD_DIV: usize = 12;

/// A Hashids encoder and decoder for one salt, minimum length and alphabet.
///
/// ```
/// use laravel_hashids::Hashids;
///
/// let hashids = Hashids::new("this is my salt", 0, laravel_hashids::DEFAULT_ALPHABET)?;
///
/// assert_eq!(hashids.encode(&[18_446_744_073_709_551_615]), "zXVjmzBamYlqX");
/// assert_eq!(hashids.decode("jvNx4BjM5KYjv"), vec![9_223_372_036_854_775_807]);
/// # Ok::<(), laravel_hashids::AlphabetError>(())
/// ```
#[derive(Clone)]
pub struct Hashids {
    salt: Vec<char>,
    min_length: usize,
    alphabet: Vec<char>,
    seps: Vec<char>,
    guards: Vec<char>,
}

impl fmt::Debug for Hashids {
    /// The salt and the alphabet are key material, so they are never printed.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Hashids")
            .field("min_length", &self.min_length)
            .finish_non_exhaustive()
    }
}

impl Hashids {
    /// Build an encoder. `new("", 0, DEFAULT_ALPHABET)` equals PHP's `new Hashids()`.
    ///
    /// # Errors
    ///
    /// [`AlphabetError::TooShort`] when the alphabet has fewer than 16 unique characters,
    /// [`AlphabetError::HasSpace`] when it contains a space.
    pub fn new(salt: &str, min_length: usize, alphabet: &str) -> Result<Self, AlphabetError> {
        let salt: Vec<char> = salt.chars().collect();
        let mut unique: Vec<char> = Vec::new();
        for character in alphabet.chars() {
            if !unique.contains(&character) {
                unique.push(character);
            }
        }

        if unique.len() < 16 {
            return Err(AlphabetError::TooShort);
        }
        if unique.contains(&' ') {
            return Err(AlphabetError::HasSpace);
        }

        let separators: Vec<char> = SEPS.chars().collect();
        let mut seps: Vec<char> = separators.iter().copied().filter(|c| unique.contains(c)).collect();
        let mut alphabet: Vec<char> = unique.into_iter().filter(|c| !separators.contains(c)).collect();
        seps = shuffle(&seps, &salt);

        // PHP: `!$seps || strlen($alphabet) / strlen($seps) > 3.5`, without floats.
        if seps.is_empty() || alphabet.len() * 2 > seps.len() * 7 {
            let wanted = (alphabet.len() * 2).div_ceil(7);

            if wanted > seps.len() {
                let (moved, rest) = alphabet.split_at((wanted - seps.len()).min(alphabet.len()));
                seps.extend_from_slice(moved);
                alphabet = rest.to_vec();
            }
        }

        alphabet = shuffle(&alphabet, &salt);
        let guard_count = alphabet.len().div_ceil(GUARD_DIV);
        let guards;

        if alphabet.len() < 3 {
            let (taken, rest) = seps.split_at(guard_count.min(seps.len()));
            guards = taken.to_vec();
            seps = rest.to_vec();
        } else {
            let (taken, rest) = alphabet.split_at(guard_count.min(alphabet.len()));
            guards = taken.to_vec();
            alphabet = rest.to_vec();
        }

        Ok(Self {
            salt,
            min_length,
            alphabet,
            seps,
            guards,
        })
    }

    /// Encode numbers into one id. An empty slice gives an empty string.
    #[must_use]
    pub fn encode(&self, numbers: &[u64]) -> String {
        if numbers.is_empty() {
            return String::new();
        }

        let mut alphabet = self.alphabet.clone();
        let numbers_hash: u64 = numbers
            .iter()
            .zip(100_u64..)
            .map(|(number, divisor)| number % divisor)
            .sum();
        let lottery = pick(&alphabet, numbers_hash);
        let mut ret: Vec<char> = vec![lottery];

        for (index, &number) in numbers.iter().enumerate() {
            let mut buffer = vec![lottery];
            buffer.extend_from_slice(&self.salt);
            buffer.extend_from_slice(&alphabet);
            buffer.truncate(alphabet.len());
            alphabet = shuffle(&alphabet, &buffer);

            let hashed = hash(number, &alphabet);
            let first = hashed.first().copied().unwrap_or(lottery);
            ret.extend_from_slice(&hashed);

            if index + 1 < numbers.len() {
                let remainder = number % (u64::from(u32::from(first)) + index as u64);
                ret.push(pick(&self.seps, remainder));
            }
        }

        if ret.len() < self.min_length && !self.guards.is_empty() {
            let first = ret.first().copied().map_or(0, u32::from);
            ret.insert(0, pick(&self.guards, numbers_hash + u64::from(first)));

            if ret.len() < self.min_length {
                let third = ret.get(2).copied().map_or(0, u32::from);
                ret.push(pick(&self.guards, numbers_hash + u64::from(third)));
            }
        }

        let half = alphabet.len() / 2;
        while ret.len() < self.min_length {
            alphabet = shuffle(&alphabet, &alphabet);
            let mut padded: Vec<char> = alphabet[half..].to_vec();
            padded.extend_from_slice(&ret);
            padded.extend_from_slice(&alphabet[..half]);
            ret = padded;

            let excess = ret.len().saturating_sub(self.min_length);
            if excess > 0 {
                let start = excess / 2;
                ret = ret[start..start + self.min_length].to_vec();
            }
        }

        ret.into_iter().collect()
    }

    /// Decode an id into its numbers. Anything that is not an id this instance could have produced
    /// (wrong salt, foreign characters, tampering, numbers beyond `u64`) gives an empty vector.
    #[must_use]
    pub fn decode(&self, hash_value: &str) -> Vec<u64> {
        // PHP `trim()` strips these characters.
        let trimmed = hash_value.trim_matches(|c| matches!(c, ' ' | '\t' | '\n' | '\r' | '\0' | '\x0B'));
        if trimmed.is_empty() {
            return Vec::new();
        }

        let parts: Vec<&str> = trimmed.split(|c| self.guards.contains(&c) || c == ' ').collect();
        let index = usize::from(parts.len() == 2 || parts.len() == 3);
        let Some(breakdown) = parts.get(index).filter(|part| !part.is_empty()) else {
            return Vec::new();
        };

        let mut characters = breakdown.chars();
        let Some(lottery) = characters.next() else {
            return Vec::new();
        };
        let rest = characters.as_str();
        let mut alphabet = self.alphabet.clone();
        let mut numbers = Vec::new();

        for part in rest.split(|c| self.seps.contains(&c) || c == ' ') {
            let mut buffer = vec![lottery];
            buffer.extend_from_slice(&self.salt);
            buffer.extend_from_slice(&alphabet);
            buffer.truncate(alphabet.len());
            alphabet = shuffle(&alphabet, &buffer);

            match unhash(part, &alphabet) {
                Some(number) => numbers.push(number),
                None => return Vec::new(),
            }
        }

        if self.encode(&numbers) == trimmed {
            numbers
        } else {
            Vec::new()
        }
    }

    /// Encode a hexadecimal string, such as a MongoDB ObjectId. `None` when the input is empty or
    /// not hexadecimal.
    #[must_use]
    pub fn encode_hex(&self, hex: &str) -> Option<String> {
        if hex.is_empty() || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
            return None;
        }

        let chunks: Vec<char> = hex.chars().collect();
        let numbers: Option<Vec<u64>> = chunks
            .chunks(12)
            .map(|chunk| {
                let digits: String = std::iter::once('1').chain(chunk.iter().copied()).collect();
                u64::from_str_radix(&digits, 16).ok()
            })
            .collect();

        Some(self.encode(&numbers?)).filter(|id| !id.is_empty())
    }

    /// Decode an id made by [`encode_hex`](Self::encode_hex) (lowercase). `None` for an invalid id.
    #[must_use]
    pub fn decode_hex(&self, hash_value: &str) -> Option<String> {
        let numbers = self.decode(hash_value);
        if numbers.is_empty() {
            return None;
        }

        Some(
            numbers
                .iter()
                .map(|number| format!("{number:x}").chars().skip(1).collect::<String>())
                .collect(),
        )
    }
}

/// `alphabet[index % len]`. Callers keep `items` non-empty; the fallback only avoids a panic.
fn pick(items: &[char], index: u64) -> char {
    usize::try_from(index % items.len().max(1) as u64)
        .ok()
        .and_then(|index| items.get(index))
        .copied()
        .unwrap_or('\0')
}

fn shuffle(alphabet: &[char], salt: &[char]) -> Vec<char> {
    let mut shuffled = alphabet.to_vec();
    if salt.is_empty() {
        return shuffled;
    }

    let (mut v, mut p) = (0_usize, 0_usize);
    for i in (1..shuffled.len()).rev() {
        v %= salt.len();
        let int = salt.get(v).copied().map_or(0, u32::from) as usize;
        p += int;
        let j = (int + v + p) % i;
        shuffled.swap(i, j);
        v += 1;
    }

    shuffled
}

fn hash(number: u64, alphabet: &[char]) -> Vec<char> {
    let length = alphabet.len() as u64;
    let mut number = number;
    let mut out = Vec::new();

    loop {
        out.push(pick(alphabet, number));
        number /= length;
        if number == 0 {
            break;
        }
    }

    out.reverse();
    out
}

fn unhash(input: &str, alphabet: &[char]) -> Option<u64> {
    let length = alphabet.len() as u64;
    let mut number: u64 = 0;

    for character in input.chars() {
        let position = alphabet.iter().position(|c| *c == character)? as u64;
        number = number.checked_mul(length)?.checked_add(position)?;
    }

    Some(number)
}
