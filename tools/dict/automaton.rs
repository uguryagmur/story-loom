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
    write(&minimal(words))
}

fn minimal<'a>(words: impl Iterator<Item = &'a str>) -> Graph {
    let mut nodes = vec![vec![]];
    let mut seen: HashMap<Vec<Edge>, u32> = HashMap::from([(vec![], LEAF)]);
    let mut freeze = |edges: Vec<Edge>| {
        *seen.entry(edges).or_insert_with_key(|edges| {
            nodes.push(edges.clone());
            nodes.len() as u32 - 1
        })
    };
    // The nodes along the last word; their last edge still points nowhere.
    let mut open: Vec<Vec<Edge>> = vec![vec![]];
    let mut last: Vec<char> = vec![];
    for word in words {
        let word: Vec<char> = word.chars().collect();
        assert!(last < word, "not sorted: {word:?}");
        let same = last.iter().zip(&word).take_while(|(a, b)| a == b).count();
        close(&mut open, same, &mut freeze);
        for &letter in &word[same..] {
            open.last_mut().unwrap().push(Edge { letter, word: false, to: LEAF });
            open.push(vec![]);
        }
        open[word.len() - 1].last_mut().unwrap().word = true;
        last = word;
    }
    close(&mut open, 0, &mut freeze);
    let root = freeze(open.pop().unwrap());
    Graph { nodes, root }
}

fn close(open: &mut Vec<Vec<Edge>>, keep: usize, freeze: &mut impl FnMut(Vec<Edge>) -> u32) {
    while open.len() > keep + 1 {
        let to = freeze(open.pop().unwrap());
        open.last_mut().unwrap().last_mut().unwrap().to = to;
    }
}

/// Bytes of an address.
fn width(address: usize) -> usize {
    match address {
        0..0x80 => 1,
        0x80..0x2000 => 2,
        _ => 3,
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
            assert!(at < 96 << 16, "too large for 3 byte addresses");
            break;
        }
    }

    let mut out = b"LDW1".to_vec();
    out.push(labels.len() as u8);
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
                _ => out.extend([0xa0 + (to >> 16) as u8, (to >> 8) as u8, to as u8]),
            }
        }
    }
    out
}

fn is_next(sequence: &[u32], i: usize, edge: &Edge, follows: &[bool]) -> bool {
    follows[edge.to as usize] && sequence.get(i + 1) == Some(&edge.to)
}
