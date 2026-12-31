//! Writes a sorted word list as a minimal automaton; the format is described in
//! `crates/spell/src/dawg.rs`.

use std::collections::{BTreeMap, HashMap};

const LEAF: u32 = 0;
const BITS_LAST: u8 = 32;
const BITS_WORD: u8 = 64;
const BITS_NEXT: u8 = 128;

#[derive(Clone, PartialEq, Eq, Hash)]
struct Edge {
    letter: char,
    word: bool,
    to: u32,
}

/// Node 0 is the end without edges; every other node is unique.
struct Graph {
    nodes: Vec<Vec<Edge>>,
    root: u32,
}

/// `words` must be sorted by their letters and free of repeats.
pub fn build<'a>(words: impl Iterator<Item = &'a str>) -> Vec<u8> {
    let mut builder = Builder::default();
    let root = builder.words(words);
    builder.finish(root)
}

/// Makes one automaton of many: words can share an automaton of endings without being written out.
pub struct Builder {
    nodes: Vec<Vec<Edge>>,
    seen: HashMap<Vec<Edge>, u32>,
    merged: HashMap<(u32, u32), u32>,
}

impl Default for Builder {
    fn default() -> Self {
        Self { nodes: vec![vec![]], seen: HashMap::from([(vec![], LEAF)]), merged: HashMap::new() }
    }
}

impl Builder {
    fn freeze(&mut self, edges: Vec<Edge>) -> u32 {
        *self.seen.entry(edges).or_insert_with_key(|edges| {
            self.nodes.push(edges.clone());
            self.nodes.len() as u32 - 1
        })
    }

    /// The node with all words of both.
    pub fn merge(&mut self, a: u32, b: u32) -> u32 {
        let (a, b) = (a.min(b), a.max(b));
        if a == b || a == LEAF {
            return b;
        }
        if let Some(&known) = self.merged.get(&(a, b)) {
            return known;
        }
        let mut edges = self.nodes[a as usize].clone();
        for new in self.nodes[b as usize].clone() {
            match edges.binary_search_by_key(&new.letter, |e| e.letter) {
                Ok(at) => {
                    edges[at].word |= new.word;
                    edges[at].to = self.merge(edges[at].to, new.to);
                }
                Err(at) => edges.insert(at, new),
            }
        }
        let node = self.freeze(edges);
        self.merged.insert((a, b), node);
        node
    }

    /// `words` must be sorted by their letters and free of repeats.
    pub fn words<'a>(&mut self, words: impl Iterator<Item = &'a str>) -> u32 {
        // The nodes along the last word; their last edge still points nowhere.
        let mut open: Vec<Vec<Edge>> = vec![vec![]];
        let mut last: Vec<char> = vec![];
        for word in words {
            let word: Vec<char> = word.chars().collect();
            assert!(last < word, "not sorted: {word:?}");
            let same = extend(self, &mut open, &last, &word);
            assert!(same < word.len());
            open[word.len() - 1].last_mut().unwrap().word = true;
            last = word;
        }
        close(self, &mut open, 0);
        self.freeze(open.pop().unwrap())
    }

    /// All words made of a beginning and one of the endings in the node beside it. A beginning may
    /// come several times. An ending without letters is told by the flag.
    pub fn join<'a>(&mut self, sorted: impl Iterator<Item = (&'a str, bool, u32)>) -> u32 {
        let mut open: Vec<Vec<Edge>> = vec![vec![]];
        let mut endings: Vec<u32> = vec![LEAF];
        let mut last: Vec<char> = vec![];
        let shut = |all: &mut Self, open: &mut Vec<Vec<Edge>>, endings: &mut Vec<u32>, keep: usize| {
            while open.len() > keep + 1 {
                let node = all.freeze(open.pop().unwrap());
                let to = all.merge(node, endings.pop().unwrap());
                open.last_mut().unwrap().last_mut().unwrap().to = to;
            }
        };
        for (start, word, node) in sorted {
            let start: Vec<char> = start.chars().collect();
            assert!(last <= start, "not sorted: {start:?}");
            let same = last.iter().zip(&start).take_while(|(a, b)| a == b).count();
            shut(self, &mut open, &mut endings, same);
            for &letter in &start[same..] {
                open.last_mut().unwrap().push(Edge { letter, word: false, to: LEAF });
                open.push(vec![]);
                endings.push(LEAF);
            }
            if word && !start.is_empty() {
                open[start.len() - 1].last_mut().unwrap().word = true;
            }
            let top = endings.last_mut().unwrap();
            *top = self.merge(*top, node);
            last = start;
        }
        shut(self, &mut open, &mut endings, 0);
        let node = self.freeze(open.pop().unwrap());
        self.merge(node, endings[0])
    }

    /// Whether the word is in the automaton of a node.
    pub fn has(&self, node: u32, word: &str) -> bool {
        self.after(node, word).is_some_and(|(ends, _)| ends)
    }

    /// What follows these letters: whether a word ends there, and the node of the longer ones.
    pub fn after(&self, node: u32, letters: &str) -> Option<(bool, u32)> {
        letters.chars().try_fold((false, node), |(_, at), c| {
            let edges = &self.nodes[at as usize];
            let edge = &edges[edges.binary_search_by_key(&c, |e| e.letter).ok()?];
            Some((edge.word, edge.to))
        })
    }

    /// The words of a node, shortest beginnings first.
    pub fn each(&self, node: u32, say: &mut impl FnMut(&str)) {
        fn walk(all: &Builder, node: u32, word: &mut String, say: &mut impl FnMut(&str)) {
            for edge in &all.nodes[node as usize] {
                word.push(edge.letter);
                if edge.word {
                    say(word);
                }
                walk(all, edge.to, word, say);
                word.pop();
            }
        }
        walk(self, node, &mut String::new(), say);
    }

    /// The file with the words of a node.
    pub fn finish(self, root: u32) -> Vec<u8> {
        drop((self.seen, self.merged));
        write(&reachable(&self.nodes, root))
    }
}

/// Without the nodes that were only needed on the way.
fn reachable(nodes: &[Vec<Edge>], root: u32) -> Graph {
    let mut place = vec![u32::MAX; nodes.len()];
    place[LEAF as usize] = LEAF;
    let mut todo = vec![root];
    while let Some(node) = todo.pop() {
        if place[node as usize] == u32::MAX {
            place[node as usize] = 0;
            todo.extend(nodes[node as usize].iter().map(|e| e.to));
        }
    }
    let mut kept = vec![vec![]];
    for (edges, place) in nodes.iter().zip(&mut place).skip(1).filter(|(_, place)| **place == 0) {
        *place = kept.len() as u32;
        kept.push(edges.clone());
    }
    for edge in kept.iter_mut().flatten() {
        edge.to = place[edge.to as usize];
    }
    Graph { nodes: kept, root: place[root as usize] }
}

/// Closes what the last word had more than this one and opens its other letters.
fn extend(all: &mut Builder, open: &mut Vec<Vec<Edge>>, last: &[char], word: &[char]) -> usize {
    let same = last.iter().zip(word).take_while(|(a, b)| a == b).count();
    close(all, open, same);
    for &letter in &word[same..] {
        open.last_mut().unwrap().push(Edge { letter, word: false, to: LEAF });
        open.push(vec![]);
    }
    same
}

fn close(all: &mut Builder, open: &mut Vec<Vec<Edge>>, keep: usize) {
    while open.len() > keep + 1 {
        let to = all.freeze(open.pop().unwrap());
        open.last_mut().unwrap().last_mut().unwrap().to = to;
    }
}

/// From here on an address needs 4 bytes.
const LONG: usize = 0x5f << 16;

/// Bytes of an address.
fn width(address: usize) -> usize {
    match address {
        0..0x80 => 1,
        0x80..0x2000 => 2,
        0x2000..LONG => 3,
        _ => 4,
    }
}

fn write(graph: &Graph) -> Vec<u8> {
    let mut nodes = graph.nodes.clone();
    let mut uses = vec![0u32; nodes.len()];
    let mut letters: BTreeMap<char, u32> = BTreeMap::new();
    for edge in nodes.iter().flatten() {
        uses[edge.to as usize] += 1;
        *letters.entry(edge.letter).or_default() += 1;
    }
    let mut labels: Vec<char> = letters.keys().copied().collect();
    labels.sort_by_key(|c| std::cmp::Reverse(letters[c]));
    let label: HashMap<char, u8> = labels.iter().enumerate().map(|(i, &c)| (c, i as u8)).collect();
    let head = 5 + 4 * labels.len() + 4;

    // Nodes with many visitors get the short addresses, the others follow a visitor if they can.
    let mut order: Vec<u32> = (1..nodes.len() as u32).collect();
    order.sort_by_key(|&n| (std::cmp::Reverse(uses[n as usize]), n));
    let mut placed = vec![false; nodes.len()];
    placed[LEAF as usize] = true;
    let popular = order.len().min(3000);
    let mut sequence = vec![];
    for &node in &order[..popular] {
        placed[node as usize] = true;
        sequence.push(node);
    }
    let mut follows = vec![false; nodes.len()];
    let mut todo = vec![graph.root];
    todo.extend(order.iter().rev());
    for start in todo {
        let mut node = start;
        while !std::mem::replace(&mut placed[node as usize], true) {
            sequence.push(node);
            let edges = &mut nodes[node as usize];
            let Some(i) = edges.iter().position(|e| !placed[e.to as usize]) else { break };
            let last = edges.len() - 1;
            edges.swap(i, last);
            node = edges[last].to;
            follows[node as usize] = true;
        }
    }

    // Addresses depend on their own widths: start long and shrink until nothing changes.
    let mut address = vec![usize::MAX; nodes.len()];
    address[LEAF as usize] = 0;
    loop {
        let mut at = head;
        let mut changed = false;
        for (i, &node) in sequence.iter().enumerate() {
            changed |= address[node as usize] != at;
            address[node as usize] = at;
            let edges = &nodes[node as usize];
            for (k, edge) in edges.iter().enumerate() {
                at += 1 + usize::from(label[&edge.letter] > 30);
                let next = k + 1 == edges.len() && is_next(&sequence, i, edge, &follows);
                at += if next { 0 } else { width(address[edge.to as usize]) };
            }
        }
        if !changed {
            assert!(at < 1 << 24, "too large for 4 byte addresses");
            break;
        }
    }

    let mut out = b"LDW1".to_vec();
    out.push(u8::try_from(labels.len()).expect("at most 255 different letters"));
    for &c in &labels {
        out.extend((c as u32).to_le_bytes());
    }
    out.extend((address[graph.root as usize] as u32).to_le_bytes());
    for (i, &node) in sequence.iter().enumerate() {
        assert_eq!(out.len(), address[node as usize]);
        let edges = &nodes[node as usize];
        for (k, edge) in edges.iter().enumerate() {
            let last = k + 1 == edges.len();
            let next = last && is_next(&sequence, i, edge, &follows);
            let label = label[&edge.letter];
            let flag = |on: bool, bit: u8| if on { bit } else { 0 };
            out.push(
                label.min(31) | flag(last, BITS_LAST) | flag(edge.word, BITS_WORD) | flag(next, BITS_NEXT),
            );
            if label > 30 {
                out.push(label);
            }
            let to = address[edge.to as usize];
            match (next, width(to)) {
                (true, _) => {}
                (_, 1) => out.push(to as u8),
                (_, 2) => out.extend([0x80 + (to >> 8) as u8, to as u8]),
                (_, 3) => out.extend([0xa0 + (to >> 16) as u8, (to >> 8) as u8, to as u8]),
                _ => out.extend([0xff, (to >> 16) as u8, (to >> 8) as u8, to as u8]),
            }
        }
    }
    out
}

fn is_next(sequence: &[u32], i: usize, edge: &Edge, follows: &[bool]) -> bool {
    follows[edge.to as usize] && sequence.get(i + 1) == Some(&edge.to)
}
