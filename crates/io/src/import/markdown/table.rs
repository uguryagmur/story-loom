//! Tables of Markdown: a line with the names of the columns, a line of dashes, and the rows.

use super::{inline::inline, notes::Notes};
use crate::import::pieces::without_notes;
use loom_core::{Align, Para, Table, Text};

/// More columns than this are no table. Cells behind them go into the last one.
const MAX_COLUMNS: usize = 63;

/// The cells of a row. `\|` is a sign in the text.
fn cells(line: &str) -> Vec<&str> {
    let line = line.trim();
    let line = line.strip_prefix('|').unwrap_or(line);
    let mut out = vec![];
    let mut start = 0;
    let mut escaped = false;
    for (i, c) in line.char_indices() {
        if c == '|' && !escaped && out.len() + 1 < MAX_COLUMNS {
            out.push(line[start..i].trim());
            start = i + 1;
        }
        escaped = c == '\\' && !escaped;
    }
    if !line[start..].trim().is_empty() {
        out.push(line[start..].trim());
    }
    out
}

/// How the columns are aligned: `:---`, `:-:`, `--:`.
fn dashes(line: &str) -> Option<Vec<Align>> {
    if !line.contains('|') || !line.contains('-') || line.contains(|c| !matches!(c, '|' | '-' | ':' | ' ')) {
        return None;
    }
    let align = |cell: &str| {
        let inner = cell.trim_matches(':');
        let is_dashes = !inner.is_empty() && inner.bytes().all(|b| b == b'-');
        is_dashes.then(|| match (cell.starts_with(':'), cell.ends_with(':')) {
            (true, true) => Align::Center,
            (false, true) => Align::Right,
            _ => Align::default(),
        })
    };
    cells(line).into_iter().map(align).collect()
}

/// The table that starts here, how many lines it has, and how many pictures were in it.
pub fn table(lines: &[(bool, String)], notes: &mut Notes) -> Option<(Para, usize, usize)> {
    let [(_, first), (_, second), ..] = lines else { return None };
    let aligns = dashes(second).filter(|_| first.contains('|'))?;
    let names = cells(first);
    if names.len() != aligns.len() && names.len() + 1 != aligns.len() {
        return None;
    }
    let below = lines[2..].iter().take_while(|l| l.1.contains('|')).count();
    let mut rows: Vec<Vec<&str>> = lines[2..2 + below].iter().map(|l| cells(&l.1)).collect();
    let header = names.iter().any(|n| !n.is_empty());
    if header || rows.is_empty() {
        rows.insert(0, names);
    }
    let columns = rows.iter().map(Vec::len).max().unwrap_or(0).max(aligns.len());
    let mut out = Table::new(rows.len(), columns);
    out.header = header;
    let mut pictures = 0;
    for (row, to) in rows.iter().zip(&mut out.rows) {
        for (n, (cell, to)) in row.iter().zip(to).enumerate() {
            let align = aligns.get(n).copied().unwrap_or_default();
            let mut lines: Vec<Para> = vec![];
            for line in cell.split("<br>").flat_map(|l| l.split("<br/>")).flat_map(|l| l.split("<br />")) {
                let mut p = Para { align, ..Para::default() };
                pictures += inline(line.trim(), &mut p, notes);
                lines.push(without_notes(p));
            }
            *to = Text::from(lines);
        }
    }
    Some((Para::table(out, ""), 2 + below, pictures))
}
