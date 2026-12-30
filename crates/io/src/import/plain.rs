use super::Manuscript;

pub fn read_markdown(source: &str) -> Manuscript {
    _ = source;
    Manuscript::default()
}
/// Bytes of a text file: UTF-8, UTF-16 with a mark, or the Turkish Windows encoding (1254).
pub fn read_text(bytes: &[u8]) -> Manuscript {
    _ = bytes;
    Manuscript::default()
}
