use super::*;

fn found(names: &[&str], query: &str) -> Vec<String> {
    let entry = |(i, n): (usize, &&str)| Entry {
        icon: "",
        name: (*n).into(),
        detail: String::new(),
        shortcut: None,
        target: Target::Sheet(SheetId(i as u64)),
        book: None,
        plain: plain(n),
        also: String::new(),
    };
    let entries = names.iter().enumerate().map(entry).collect();
    let mut p = Palette { query: query.into(), entries, ..Palette::default() };
    p.search(Language::Turkish, &[]);
    p.shown.iter().map(|i| p.entries[*i].name.clone()).collect()
}

#[test]
fn accents_do_not_matter_in_either_direction() {
    let names = ["Çağla", "Cagla", "IŞIL", "Işıl", "İzmir", "Gül"];
    for query in ["cagla", "ÇAĞLA", "çağla", "c\u{327}ag\u{306}la"] {
        assert_eq!(found(&names, query), ["Cagla", "Çağla"], "{query}");
    }
    assert_eq!(found(&names, "isil").len(), 2);
    assert_eq!(found(&names, "ışıl").len(), 2);
    assert_eq!(found(&names, "izm"), ["İzmir"]);
    assert_eq!(found(&names, "ızmır"), ["İzmir"]);
}

#[test]
fn the_best_match_comes_first() {
    let names = ["Akşam denizi", "Denizaltı", "Deniz", "Gece, deniz", "Bodeniz", "Kum"];
    let best = ["Deniz", "Denizaltı", "Akşam denizi", "Gece, deniz", "Bodeniz"];
    assert_eq!(found(&names, "deniz"), best);
    assert_eq!(found(&names, " gece  de "), ["Gece, deniz"]);
    assert_eq!(found(&names, "ad"), ["Akşam denizi"], "first letters");
    assert!(found(&names, "xyz").is_empty());
}
