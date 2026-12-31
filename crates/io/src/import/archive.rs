//! Zip files with limits, so that a tiny file cannot fill the memory.

use crate::IoError;
use std::io::{Cursor, Read};
use zip::{ZipArchive, result::ZipError};

/// Far more than any novel needs.
const MAX_TEXT: u64 = 200 << 20;
const MAX_TOTAL: u64 = 600 << 20;

/// All that a file may repeat: a small one can refer to the same long text again and again.
const MAX_COPIES: usize = 128 << 20;

pub struct Archive<'a> {
    zip: ZipArchive<Cursor<&'a [u8]>>,
    left: u64,
}

pub fn too_big() -> IoError {
    IoError::Unreadable("it is far too big".into())
}
pub fn damaged(e: impl std::fmt::Display) -> IoError {
    IoError::Unreadable(format!("it is damaged ({e})"))
}

/// The bytes that are left for text in the memory.
pub struct Budget(usize);

impl Default for Budget {
    fn default() -> Self {
        Self(MAX_COPIES)
    }
}
impl Budget {
    /// Call it before a text is copied.
    pub fn take(&mut self, bytes: usize) -> Result<(), IoError> {
        self.0 = self.0.checked_sub(bytes).ok_or_else(too_big)?;
        Ok(())
    }
}

impl<'a> Archive<'a> {
    /// `kind` is the wanted format, for example "Word (.docx)".
    pub fn open(bytes: &'a [u8], kind: &str) -> Result<Self, IoError> {
        if bytes.starts_with(&[0xD0, 0xCF, 0x11, 0xE0]) {
            return Err(IoError::Unreadable(format!(
                "it has a password or was saved by a very old version of Office; save it again as {kind} without a password"
            )));
        }
        if !bytes.starts_with(b"PK") {
            return Err(IoError::Unreadable(format!("it is not a {kind} file")));
        }
        Ok(Self { zip: ZipArchive::new(Cursor::new(bytes)).map_err(damaged)?, left: MAX_TOTAL })
    }

    /// The content of one file, or nothing if there is no such file.
    pub fn read(&mut self, name: &str) -> Result<Option<Vec<u8>>, IoError> {
        let file = match self.zip.by_name(name) {
            Ok(f) => f,
            Err(ZipError::FileNotFound) => return Ok(None),
            Err(e) => return Err(damaged(e)),
        };
        let limit = self.left.min(MAX_TEXT);
        let mut out = vec![];
        // Sizes written in the file can lie, so the real bytes are counted.
        file.take(limit + 1).read_to_end(&mut out).map_err(damaged)?;
        if out.len() as u64 > limit {
            return Err(too_big());
        }
        self.left -= out.len() as u64;
        Ok(Some(out))
    }

    /// Unpacks everything once without keeping it, to check size and health.
    pub fn check(&mut self) -> Result<(), IoError> {
        for i in 0..self.zip.len() {
            let file = self.zip.by_index(i).map_err(damaged)?;
            let size = std::io::copy(&mut file.take(MAX_TEXT + 1), &mut std::io::sink()).map_err(damaged)?;
            self.left = self.left.checked_sub(size).filter(|_| size <= MAX_TEXT).ok_or_else(too_big)?;
        }
        Ok(())
    }
}
