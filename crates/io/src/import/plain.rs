use super::split::{self, Line};
use super::{Manuscript, encoding, fountain, remarks::Remarks, words};
use loom_core::{NOTE, Para};

/// Bytes of a text file in any of the usual encodings: a manuscript, or a screenplay.
pub fn read_text(bytes: &[u8]) -> Manuscript {
    let source = encoding::decode(bytes);
    if fountain::is_screenplay(&source) {
        return fountain::read(&source);
    }
    split::split(unwrap_lines(source_lines(&source)), &mut Remarks::default())
}

/// Lines without line ends, control characters and the sign of a footnote, which only stands for one
/// in the book; `true` for the first one of a page.
pub fn source_lines(source: &str) -> Vec<(bool, String)> {
    let source = loom_core::lang::composed(&source.replace("\r\n", "\n"));
    let mut out = vec![];
    for (n, page) in source.split('\u{c}').enumerate() {
        for (i, l) in page.split(['\n', '\r', '\u{b}', '\u{85}', '\u{2028}', '\u{2029}']).enumerate() {
            out.push((n > 0 && i == 0, l.replace(|c: char| c.is_control() && c != '\t' || c == NOTE, "")));
        }
    }
    out
}

/// Joins the lines of files where an editor broke every paragraph at 60 to 80 characters.
fn unwrap_lines(source: Vec<(bool, String)>) -> Vec<Line> {
    let length = |s: &str| s.chars().count();
    let long = |s: &str| (50..=100).contains(&length(s.trim_end()));
    // Lines with another line right below.
    let inner = || source.windows(2).filter(|w| !w[0].1.trim().is_empty() && !w[1].1.trim().is_empty());
    let (all, full) = (inner().count(), inner().filter(|w| long(&w[0].1)).count());
    let width = source.iter().map(|l| length(l.1.trim_end())).max().unwrap_or(0);
    let wrapped = all > 1 && full * 2 > all && width <= 100;

    let mut out: Vec<Line> = vec![];
    let mut above: Option<usize> = None;
    for (new_page, line) in source {
        let words = line.trim();
        let alone = words::is_ornament(words)
            || words::heading(words).is_some_and(|h| !h.loose)
            || words::numbered(words).is_some_and(|n| n.1.is_empty());
        let next_word = words.split_whitespace().next().map_or(0, length);
        // The next word did not fit above, so the line was broken there by the editor.
        let continues = wrapped
            && !words.is_empty()
            && !alone
            && !line.starts_with([' ', '\t'])
            && above.is_some_and(|len| len + 1 + next_word + 8 > width);
        match out.last_mut() {
            Some(last) if continues => {
                if !(last.para.text.ends_with('-') && words.starts_with(char::is_lowercase)) {
                    last.para.text.push(' ');
                }
                last.para.text.push_str(words);
            }
            _ => out.push(Line { para: Para::plain(words), new_page, ..Line::default() }),
        }
        above = (!words.is_empty() && !alone).then(|| length(line.trim_end()));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain(m: &Manuscript) -> Vec<Vec<String>> {
        m.chapters.iter().map(|c| c.scenes.iter().map(|s| s.plain()).collect()).collect()
    }

    #[test]
    fn wrapped_text_is_joined() {
        let text = "Bölüm 1\n\nElif sabah erkenden kalktı ve denize baktı; dalgalar kıyıya usulca\nvuruyor, martılar uzakta bağırıyordu. Annesi hâlâ uyuyordu, evin içi\nsessizdi.\n\n   “Gidiyorum,” dedi kendi kendine, sonra kapıyı yavaşça açtı ve taş\nmerdivenlerden indi.\n   “Dur!”\n\n* * *\n\nRoses are red\nviolets are blue\n";
        assert_eq!(
            plain(&read_text(text.as_bytes())),
            [[
                "Elif sabah erkenden kalktı ve denize baktı; dalgalar kıyıya usulca vuruyor, martılar uzakta bağırıyordu. Annesi hâlâ uyuyordu, evin içi sessizdi.\n“Gidiyorum,” dedi kendi kendine, sonra kapıyı yavaşça açtı ve taş merdivenlerden indi.\n“Dur!”",
                "Roses are red\nviolets are blue"
            ]]
        );
    }

    #[test]
    fn plain_lines_stay_paragraphs() {
        let m = read_text("Chapter 1\r\nOne.\r\nTwo.\r\n\r\n\r\nThree.\u{c}Chapter 2\r\nFour.".as_bytes());
        assert_eq!(plain(&m), [vec!["One.\nTwo.", "Three."], vec!["Four."]]);
        assert!(read_text(b"").chapters.is_empty());
        // As a Mac writes some texts: every accent as a character of its own.
        let apart = read_text("Bo\u{308}lu\u{308}m 1\n\nKıs\u{327} geldi.".as_bytes());
        assert_eq!(plain(&apart), plain(&read_text("Bölüm 1\n\nKış geldi.".as_bytes())));
        assert!(!read_text(&[0, 1, 2, 0xFF, 0xD8, 200, 13, 10]).chapters.is_empty());
    }

    /// Programs from Apple leave it in a text where a picture was.
    #[test]
    fn the_sign_of_a_footnote_comes_only_with_one() {
        let source = "# Bir\u{fffc}\n\nİki \u{fffc} üç[^1].\n\n```\n\u{fffc}x\n```\n\n[^1]: Not\u{fffc}.";
        let film = "Title: \u{fffc}A\n\nINT. EV\u{fffc}\n\nELA\nGel\u{fffc}. [[Not\u{fffc}]]\n\n= Özet\u{fffc}\n\nSon.";
        for m in [
            read_text(source.as_bytes()),
            crate::import::read_markdown(source),
            fountain::read_fountain(film.as_bytes()),
        ] {
            m.chapters.iter().flat_map(|c| &c.scenes).for_each(|s| s.check());
            let titles = m.chapters.iter().map(|c| &c.title).chain([&m.title]);
            assert!(
                titles.chain(m.comments.iter().map(|c| &c.text)).all(|t| !t.contains('\u{fffc}')),
                "{m:?}"
            );
        }
    }
}
