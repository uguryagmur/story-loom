//! Encrypted books: a header, then the archive in XChaCha20-Poly1305, the key from Argon2id.
//!
//! Header, numbers little-endian: magic (8 bytes), version (2), Argon2 memory in KiB (4),
//! passes (4), lanes (4), salt (16), key check (8), checksum of all before (8), nonce (24).

use super::{StoreError, disk};
use argon2::{Algorithm, Argon2, Block, Params, Version};
use chacha20poly1305::{AeadInOut, KeyInit, XChaCha20Poly1305, XNonce};
use std::{
    fmt,
    fs::File,
    io::{self, Read},
    path::Path,
};
use unicode_normalization::UnicodeNormalization;
use zeroize::Zeroizing;

pub const MAGIC: [u8; 8] = *b"LOOMLOCK";
/// The copy for an editor. Versions of the program that do not know what an editor may do with it
/// do not open it.
pub const EDITORIAL: [u8; 8] = *b"LOOMEDIT";
const VERSION: u16 = 1;
const CHECKED: usize = 46;
const NONCE: usize = CHECKED + 8;
const HEADER: usize = NONCE + 24;
const TAG: usize = 16;

/// How expensive one guess of the password is.
#[derive(Clone, Copy)]
struct Cost {
    memory_kib: u32,
    passes: u32,
    lanes: u32,
}
const COST: Cost = Cost { memory_kib: 64 * 1024, passes: 3, lanes: 1 };
/// A copy for an editor leaves the house, so a guess costs four times as much.
const EDITORIAL_COST: Cost = Cost { memory_kib: 256 * 1024, passes: 3, lanes: 1 };
/// More than this is a damaged or hostile file, not a careful author.
const MAX_COST: Cost = Cost { memory_kib: 256 * 1024, passes: 10, lanes: 4 };

/// The key made from a password. Wiped from memory when dropped.
#[derive(Clone)]
pub struct Key {
    cost: Cost,
    salt: [u8; 16],
    /// Goes into the header, to tell a wrong password from a damaged file. It is a separate
    /// part of the Argon2 output and says nothing about the secret.
    check: [u8; 8],
    /// On the heap, so that moving the key leaves no copies behind.
    secret: Zeroizing<Vec<u8>>,
}

impl fmt::Debug for Key {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Key")
    }
}

impl Key {
    /// Slow on purpose (about a quarter second), so that guessing passwords is expensive.
    pub fn new(password: &str) -> Self {
        Self::with_cost(password, COST)
    }

    /// The key for the copy of an editor.
    pub fn for_editor(password: &str) -> Self {
        Self::with_cost(password, EDITORIAL_COST)
    }

    fn with_cost(password: &str, cost: Cost) -> Self {
        let salt = random().expect("the system gives random numbers");
        Self::derive(password, salt, cost).expect("the cost is within the limits")
    }

    /// For tests that need many keys.
    #[cfg(test)]
    pub fn cheap(password: &str) -> Self {
        Self::with_cost(password, Cost { memory_kib: 8, passes: 1, lanes: 1 })
    }

    fn derive(password: &str, salt: [u8; 16], cost: Cost) -> Result<Self, StoreError> {
        let damaged = || StoreError::Damaged("its password settings make no sense".into());
        if cost.memory_kib > MAX_COST.memory_kib
            || cost.passes > MAX_COST.passes
            || cost.lanes > MAX_COST.lanes
        {
            return Err(damaged());
        }
        let mut out = Zeroizing::new([0; 64]);
        let params = Params::new(cost.memory_kib, cost.passes, cost.lanes, Some(out.len()));
        let params = params.map_err(|_| damaged())?;
        let mut memory = Zeroizing::new(vec![Block::default(); params.block_count()]);
        Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
            .hash_password_into_with_memory(password.as_bytes(), &salt, &mut out[..], memory.as_mut_slice())
            .map_err(|_| damaged())?;
        let secret = Zeroizing::new(out[..32].to_vec());
        Ok(Self { cost, salt, check: field(&out[..], 32), secret })
    }

    /// Whether this is the password the key was made from. As slow as [`Key::new`], and slower if
    /// it is wrong and has accents.
    pub fn opens_with(&self, password: &str) -> bool {
        Self::find(password, self.salt, self.cost, |k| k.secret == self.secret).is_ok()
    }

    /// The key of the password, in whichever way of writing it that `fits`.
    fn find(
        password: &str,
        salt: [u8; 16],
        cost: Cost,
        fits: impl Fn(&Self) -> bool,
    ) -> Result<Self, StoreError> {
        for password in spellings(password) {
            let key = Self::derive(&password, salt, cost)?;
            if fits(&key) {
                return Ok(key);
            }
        }
        Err(StoreError::WrongPassword)
    }

    fn cipher(&self) -> XChaCha20Poly1305 {
        XChaCha20Poly1305::new_from_slice(&self.secret).expect("the secret has 32 bytes")
    }
}

/// The password as it was typed, then with every accent joined to its letter and with every one
/// apart, if that makes a difference. It looks the same, but a "ş" from a file name of macOS is
/// two characters, and that of a keyboard is one.
fn spellings(password: &str) -> impl Iterator<Item = Zeroizing<String>> {
    // Neither form is longer than this, so growing leaves no copies in memory.
    let empty = || Zeroizing::new(String::with_capacity(3 * password.len()));
    let (mut typed, mut joined, mut apart) = (empty(), empty(), empty());
    typed.push_str(password);
    joined.extend(password.nfc());
    apart.extend(password.nfd());
    let others = [joined, apart].into_iter().filter(|other| **other != *password);
    std::iter::once(typed).chain(others.collect::<Vec<_>>())
}

pub fn random<const N: usize>() -> io::Result<[u8; N]> {
    let mut bytes = [0; N];
    getrandom::fill(&mut bytes).map_err(|e| io::Error::other(e.to_string()))?;
    Ok(bytes)
}

/// `N` bytes at `at`; the caller has checked the length.
fn field<const N: usize>(bytes: &[u8], at: usize) -> [u8; N] {
    let mut out = [0; N];
    out.copy_from_slice(&bytes[at..at + N]);
    out
}

pub fn is_encrypted(bytes: &[u8]) -> bool {
    bytes.starts_with(&MAGIC) || bytes.starts_with(&EDITORIAL)
}

/// Whether a file is an encrypted book, from its first bytes.
pub fn has_password(path: &Path) -> io::Result<bool> {
    let mut start = vec![];
    File::open(path)?.take(MAGIC.len() as u64).read_to_end(&mut start)?;
    Ok(is_encrypted(&start))
}

/// Encrypts `body` in place and returns the header that belongs before it.
pub fn seal(magic: [u8; 8], key: &Key, body: &mut Vec<u8>) -> io::Result<[u8; HEADER]> {
    let mut head = Vec::with_capacity(HEADER);
    head.extend(magic);
    head.extend(VERSION.to_le_bytes());
    for n in [key.cost.memory_kib, key.cost.passes, key.cost.lanes] {
        head.extend(n.to_le_bytes());
    }
    head.extend(key.salt);
    head.extend(key.check);
    head.extend(disk::hash(&[&head]).to_le_bytes());
    let nonce: [u8; 24] = random()?;
    head.extend(nonce);
    key.cipher()
        .encrypt_in_place(&XNonce::from(nonce), &head, body)
        .map_err(|_| io::Error::other("the book could not be encrypted"))?;
    Ok(field(&head, 0))
}

/// Decrypts a whole file in place. Gives the archive inside and the key for saving.
pub fn open<'a>(bytes: &'a mut [u8], password: Option<&str>) -> Result<(&'a [u8], Key), StoreError> {
    let head = header(bytes)?;
    let number = |at| u32::from_le_bytes(field(head, at));
    let password = password.ok_or(StoreError::NeedsPassword)?;
    let cost = Cost { memory_kib: number(10), passes: number(14), lanes: number(18) };
    let key = Key::find(password, field(head, 22), cost, |key| key.check == field(head, 38))?;
    Ok((decrypt(bytes, &key)?, key))
}

/// Decrypts a file that was saved with this very key, such as a copy of the open book.
pub fn open_with<'a>(bytes: &'a mut [u8], key: &Key) -> Result<&'a [u8], StoreError> {
    let head = header(bytes)?;
    if (key.salt, key.check) != (field(head, 22), field(head, 38)) {
        return Err(StoreError::NeedsPassword);
    }
    decrypt(bytes, key)
}

fn damaged(what: &str) -> StoreError {
    StoreError::Damaged(what.into())
}

/// The header, if this version can read it and it is whole.
fn header(bytes: &[u8]) -> Result<&[u8], StoreError> {
    if bytes.len() < HEADER + TAG {
        return Err(damaged("the end is missing"));
    }
    let head = &bytes[..HEADER];
    if u16::from_le_bytes(field(head, 8)) > VERSION {
        return Err(StoreError::TooNew);
    }
    if disk::hash(&[&head[..CHECKED]]) != u64::from_le_bytes(field(head, CHECKED)) {
        return Err(damaged("the start is broken"));
    }
    Ok(head)
}

/// The caller has checked the header.
fn decrypt<'a>(bytes: &'a mut [u8], key: &Key) -> Result<&'a [u8], StoreError> {
    let (head, body) = bytes.split_at_mut(HEADER);
    let nonce: [u8; 24] = field(head, NONCE);
    let (body, tag) = body.split_at_mut(body.len() - TAG);
    let tag: [u8; TAG] = field(tag, 0);
    key.cipher()
        .decrypt_inout_detached(&XNonce::from(nonce), head, (&mut *body).into(), &tag.into())
        .map_err(|_| damaged("its contents were changed or cut off"))?;
    Ok(body)
}
