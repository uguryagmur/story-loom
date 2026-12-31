//! Tables in a text. A table is a paragraph of its own, like a picture; its caption is the text of
//! the paragraph. The cells are texts, but without tables, pictures, breaks and footnotes.

use crate::Text;
use serde::{Deserialize, Serialize};

/// Always has at least one row and one column, and as many cells in every row.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Table {
    pub rows: Vec<Vec<Text>>,
    /// The first row names the columns.
    pub header: bool,
    /// How wide the columns are compared to each other. Empty: all the same.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub widths: Vec<u16>,
}

impl Default for Table {
    fn default() -> Self {
        Self::new(1, 1)
    }
}

impl Table {
    pub fn new(rows: usize, columns: usize) -> Self {
        let row = vec![Text::default(); columns.max(1)];
        Self { rows: vec![row; rows.max(1)], header: false, widths: vec![] }
    }
    pub fn columns(&self) -> usize {
        self.rows.first().map_or(0, Vec::len)
    }
    /// The part of the whole width each column gets; together 1.
    pub fn shares(&self) -> Vec<f32> {
        let n = self.columns();
        if self.widths.len() != n || self.widths.contains(&0) {
            return vec![1.0 / n.max(1) as f32; n];
        }
        let all: f32 = self.widths.iter().map(|w| f32::from(*w)).sum();
        self.widths.iter().map(|w| f32::from(*w) / all).collect()
    }

    pub fn insert_row(&mut self, at: usize) {
        let row = vec![Text::default(); self.columns()];
        self.rows.insert(at.min(self.rows.len()), row);
    }
    /// The last row stays: without it there is no table.
    pub fn remove_row(&mut self, at: usize) {
        if self.rows.len() > 1 && at < self.rows.len() {
            self.rows.remove(at);
        }
    }
    pub fn insert_column(&mut self, at: usize) {
        let at = at.min(self.columns());
        self.rows.iter_mut().for_each(|r| r.insert(at, Text::default()));
        if !self.widths.is_empty() {
            let usual = self.widths.iter().map(|w| u32::from(*w)).sum::<u32>() / self.widths.len() as u32;
            self.widths.insert(at.min(self.widths.len()), usual as u16);
        }
    }
    pub fn remove_column(&mut self, at: usize) {
        if self.columns() > 1 && at < self.columns() {
            self.rows.iter_mut().for_each(|r| drop(r.remove(at)));
            if at < self.widths.len() {
                self.widths.remove(at);
            }
        }
    }

    /// Gives a table from a damaged file the right shape and keeps every word.
    pub(crate) fn mend(&mut self) {
        let columns = self.rows.iter().map(Vec::len).max().unwrap_or(0).max(1);
        if self.rows.is_empty() {
            self.rows.push(vec![]);
        }
        self.rows.iter_mut().for_each(|r| r.resize(columns, Text::default()));
        if self.widths.len() != columns || self.widths.contains(&0) {
            self.widths.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(t: &Table) -> Vec<String> {
        t.rows.iter().map(|r| r.iter().map(Text::plain).collect::<Vec<_>>().join("|")).collect()
    }
    fn table() -> Table {
        let row = |s: &str| s.split('|').map(Text::from).collect();
        Table { rows: vec![row("a|b"), row("c|d")], header: true, widths: vec![1, 3] }
    }

    #[test]
    fn rows_and_columns_come_and_go() {
        let mut t = table();
        t.insert_row(1);
        t.insert_column(2);
        assert_eq!(words(&t), ["a|b|", "||", "c|d|"]);
        assert_eq!(t.widths, [1, 3, 2]);
        t.remove_column(0);
        t.remove_row(0);
        assert_eq!((words(&t), t.widths.clone()), (vec!["|".to_string(), "d|".into()], vec![3, 2]));
        for _ in 0..5 {
            t.remove_row(0);
            t.remove_column(0);
        }
        assert_eq!((t.rows.len(), t.columns()), (1, 1));
        t.insert_row(99);
        t.insert_column(99);
        t.remove_row(99);
        assert_eq!((t.rows.len(), t.columns()), (2, 2));
    }

    #[test]
    fn shares_are_of_the_whole_width() {
        let mut t = table();
        assert_eq!(t.shares(), [0.25, 0.75]);
        t.widths = vec![1];
        assert_eq!(t.shares(), [0.5, 0.5]);
    }

    #[test]
    fn a_damaged_table_gets_its_shape_back() {
        let mut t = table();
        t.rows[1].push("e".into());
        t.mend();
        assert_eq!((words(&t), t.widths.len()), (vec!["a|b|".to_string(), "c|d|e".into()], 0));
        let mut none = Table { rows: vec![], ..table() };
        none.mend();
        assert_eq!((none.rows.len(), none.columns()), (1, 1));
    }
}
