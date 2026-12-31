//! Tables in files that have nothing but letters.

use super::styled;
use loom_core::{ParaKind, Table, Text};
use std::iter::repeat_n;
use unicode_segmentation::UnicodeSegmentation;

/// As wide as a line of a letter or a mail.
const WIDTH: usize = 72;
const GAP: &str = "  ";

/// The lines of a cell.
fn lines(cell: &Text, md: bool) -> Vec<String> {
    let mut number = 0;
    let all = cell.paras().iter().map(|p| {
        number = if p.kind == ParaKind::Numbered { number + 1 } else { 0 };
        let text = styled(p, md);
        match p.kind {
            _ if text.is_empty() => text,
            ParaKind::Bullet => format!("• {text}"),
            ParaKind::Numbered => format!("{number}. {text}"),
            _ => text,
        }
    });
    let all: Vec<String> = all.collect();
    all.iter().flat_map(|l| l.split('\u{2028}')).map(Into::into).collect()
}

/// A table with bars, which starts with the names of the columns: empty ones if it has none.
pub fn markdown(table: &Table) -> String {
    let cells = |row: &Vec<Text>| {
        let cells = row.iter().map(|c| lines(c, true).join("<br>").replace('|', "\\|"));
        format!("| {} |", cells.collect::<Vec<_>>().join(" | "))
    };
    let bars = |inside: &str| format!("|{}", repeat_n(inside, table.columns()).collect::<String>());
    let mut out = if table.header { vec![] } else { vec![bars("  |"), bars(" --- |")] };
    out.extend(table.rows.iter().map(cells));
    if table.header {
        out.insert(1, bars(" --- |"));
    }
    out.join("\n")
}

/// Columns side by side if they fit in a line, otherwise a line for each cell.
pub fn text(table: &Table) -> String {
    let rows: Vec<Vec<Vec<String>>> =
        table.rows.iter().map(|row| row.iter().map(|c| lines(c, false)).collect()).collect();
    let widest = |column: usize| {
        let cells = rows.iter().filter_map(|r| r.get(column)).flatten();
        cells.map(|line| width(line)).max().unwrap_or(0)
    };
    let widths: Vec<usize> = (0..table.columns()).map(widest).collect();
    if widths.iter().sum::<usize>() + GAP.len() * (widths.len() - 1) > WIDTH {
        return one_by_one(&rows, table.header);
    }
    let mut out: Vec<String> = vec![];
    for (i, row) in rows.iter().enumerate() {
        for n in 0..row.iter().map(Vec::len).max().unwrap_or(0) {
            let mut line = String::new();
            for (cell, wide) in row.iter().zip(&widths) {
                let part = cell.get(n).map_or("", |l| l.as_str());
                line.push_str(part);
                line.extend(repeat_n(' ', wide - width(part)));
                line.push_str(GAP);
            }
            out.push(line.trim_end().into());
        }
        if table.header && i == 0 {
            out.push(widths.iter().map(|w| "-".repeat(*w)).collect::<Vec<_>>().join(GAP).trim_end().into());
        }
    }
    out.join("\n")
}

/// "Name: Ada", with an empty line between the rows.
fn one_by_one(rows: &[Vec<Vec<String>>], header: bool) -> String {
    let (names, rows) = rows.split_at(usize::from(header));
    let name = |column: usize| names.first().map(|n| n[column].join(" ")).unwrap_or_default();
    // A table that has only the names still has its words.
    if rows.is_empty() {
        return (0..names[0].len()).map(name).collect::<Vec<_>>().join("\n");
    }
    let cell = |(column, lines): (usize, &Vec<String>)| {
        let name = name(column);
        let mark = if name.is_empty() { "" } else { ": " };
        format!("{name}{mark}{}", lines.join("\n")).trim_end().to_string()
    };
    let row = |r: &Vec<Vec<String>>| {
        r.iter().enumerate().map(cell).filter(|l| !l.is_empty()).collect::<Vec<_>>().join("\n")
    };
    rows.iter().map(row).filter(|r| !r.is_empty()).collect::<Vec<_>>().join("\n\n")
}

/// Places a line takes where all letters are equally wide. Chinese, Japanese and Korean ones take two.
fn width(s: &str) -> usize {
    let wide = |c: char| {
        matches!(c, '\u{1100}'..='\u{115f}' | '\u{2e80}'..='\u{a4cf}' | '\u{ac00}'..='\u{d7a3}'
            | '\u{f900}'..='\u{faff}' | '\u{fe30}'..='\u{fe6f}' | '\u{ff00}'..='\u{ff60}' | '\u{1f300}'..='\u{3fffd}')
    };
    s.graphemes(true).map(|g| if g.starts_with(wide) { 2 } else { 1 }).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn width_of_letters_of_the_world() {
        assert_eq!(["Şule", "日本語", "한국", "हिन्दी", "👩‍🚀"].map(width), [4, 6, 4, 2, 2]);
    }
}
