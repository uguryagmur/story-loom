//! The numbers behind the progress screen, computed once per change of the book.

use crate::{
    app::sentences,
    clock,
    i18n::{count, number, tr},
    tree::titles,
    views::publish::books::{Shelved, shelf},
};
use jiff::civil::Date;
use loom_core::{Book, Counts, Day, Language, NodeId, NodeKind, Rgb, progress};

/// Weeks in the calendar.
pub const WEEKS: usize = 53;

#[derive(Debug, PartialEq)]
pub struct Chapter {
    /// `None` for all scenes outside of chapters.
    pub id: Option<NodeId>,
    pub name: String,
    pub words: usize,
}

#[derive(Debug, PartialEq)]
pub struct Share {
    pub name: String,
    /// `None` for scenes without one.
    pub color: Option<Rgb>,
    pub scenes: usize,
}

/// One book of a series.
#[derive(Debug, PartialEq)]
pub struct Volume {
    pub book: Shelved,
    pub words: usize,
    pub goal: Option<usize>,
    pub deadline: Option<String>,
}

#[derive(Default)]
pub struct Facts {
    /// It decides whether words or characters are counted.
    pub language: Language,
    /// The books that are looked at: one, or all of the series.
    pub books: Vec<Volume>,
    pub words: usize,
    pub goal: Option<usize>,
    pub deadline: Option<String>,
    /// Words per day needed until the deadline.
    pub needed: Option<usize>,
    pub today: Day,
    pub daily: Option<usize>,
    pub streak: usize,
    /// The most days in a row in the calendar.
    pub longest: usize,
    /// Words per day of the last four weeks, or since the first day.
    pub pace: usize,
    /// When the goal is reached at this pace.
    pub arrival: Option<Date>,
    /// The days belong to more books than the one looked at.
    pub shared: bool,
    pub minutes: u64,
    /// Full weeks from Monday on, the last day is today.
    pub days: Vec<(String, Day)>,
    pub chapters: Vec<Chapter>,
    pub scenes: usize,
    pub statuses: [usize; 5],
    pub povs: Vec<Share>,
    pub plotlines: Vec<Share>,
}

/// Words a day brought; never less than nothing. The writing screen counts the same way.
pub fn written(day: &Day) -> usize {
    usize::try_from(day.net).unwrap_or(0)
}

impl Facts {
    /// About one book, or with `None` about all books together.
    pub fn of(book: &Book, volume: Option<NodeId>, counts: &mut Counts, today: &str) -> Self {
        let volumes: Vec<Volume> = shelf(book)
            .into_iter()
            .filter(|b| volume.is_none_or(|v| v == b.id))
            .map(|b| Volume {
                words: counts.words(book, b.id),
                goal: book.node(b.id).word_goal.filter(|g| *g > 0).map(|g| g as usize),
                deadline: book.volume(b.id).deadline.clone(),
                book: b,
            })
            .collect();
        let words: usize = volumes.iter().map(|v| v.words).sum();
        // The goal of a series is known when every book has one.
        let goal: Option<usize> = volumes.iter().map(|v| v.goal).sum();
        let weekday = today.parse::<Date>().map_or(0, |d| d.weekday().to_monday_zero_offset() as usize);
        let scenes: Vec<NodeId> = volumes.iter().flat_map(|v| book.scenes_in(v.book.id)).collect();
        let mut statuses = [0; 5];
        for s in &scenes {
            statuses[book.node(*s).status as usize] += 1;
        }
        let days = progress::last_days(book, today, (WEEKS - 1) * 7 + weekday + 1);
        let pace = pace(&days);
        let left = goal.map_or(0, |g| g.saturating_sub(words));
        Self {
            language: book.language,
            longest: days.chunk_by(|a, b| (a.1.added > 0) == (b.1.added > 0)).map(row).max().unwrap_or(0),
            arrival: arrival(today, left, pace),
            pace,
            shared: volume.is_some() && book.is_series(),
            words,
            goal,
            deadline: volume.and_then(|v| book.volume(v).deadline.clone()),
            needed: volume.and_then(|v| progress::words_per_day(book, v, today, words)).map(|n| n as usize),
            today: book.days.get(today).copied().unwrap_or_default(),
            daily: book.goals.daily_words.filter(|n| *n > 0).map(|n| n as usize),
            streak: progress::streak(book, today),
            minutes: book.days.values().map(|d| u64::from(d.minutes)).sum(),
            days,
            chapters: volume.map_or(vec![], |v| chapters(book, v, counts)),
            scenes: scenes.len(),
            statuses,
            povs: povs(book, &scenes),
            plotlines: plotlines(book, &scenes),
            books: volumes,
        }
    }

    pub fn part(&self) -> Option<f32> {
        self.goal.filter(|g| *g > 0).map(|g| self.words as f32 / g as f32)
    }

    /// Where the pace of the last weeks leads to.
    pub fn forecast(&self) -> Option<String> {
        let arrival = self.arrival?;
        let day = clock::spoken(&arrival.to_string());
        let characters = self.language.counts_characters();
        let way = match (self.shared, characters) {
            (true, false) => count!(
                self.pace,
                "If you stay with this book at your pace of {n} word a day, you reach the goal around {day}.",
                "If you stay with this book at your pace of {n} words a day, you reach the goal around {day}.",
                day = day
            ),
            (true, true) => count!(
                self.pace,
                "If you stay with this book at your pace of {n} character a day, you reach the goal around {day}.",
                "If you stay with this book at your pace of {n} characters a day, you reach the goal around {day}.",
                day = day
            ),
            (false, false) => count!(
                self.pace,
                "At your pace of {n} word a day you reach the goal around {day}.",
                "At your pace of {n} words a day you reach the goal around {day}.",
                day = day
            ),
            (false, true) => count!(
                self.pace,
                "At your pace of {n} character a day you reach the goal around {day}.",
                "At your pace of {n} characters a day you reach the goal around {day}.",
                day = day
            ),
        };
        let due = self.deadline.as_ref().and_then(|d| d.parse::<Date>().ok());
        let early = due.and_then(|due| usize::try_from(arrival.until(due).ok()?.get_days()).ok());
        Some(match early {
            None => way,
            Some(0) => sentences(&way, tr("That is right on the deadline.")),
            Some(n) => sentences(
                &way,
                &count!(n, "That is {n} day before the deadline.", "That is {n} days before the deadline."),
            ),
        })
    }

    /// One friendly sentence about what is ahead.
    pub fn outlook(&self) -> String {
        let Some(goal) = self.goal else {
            return match self.words {
                0 => tr("Every book begins with a first word. Set a goal when you feel like it."),
                _ if self.books.len() > 1 => {
                    tr("Give every book a goal to see how far the whole series has come.")
                }
                _ => tr("Set a goal for the book to see how far you have come."),
            }
            .into();
        };
        if self.words >= goal {
            return tr("You have reached your goal. What a moment!").into();
        }
        let characters = self.language.counts_characters();
        let left = match characters {
            true => count!(
                goal - self.words,
                "{n} character to go.##length of a text",
                "{n} characters to go.##length of a text"
            ),
            false => count!(goal - self.words, "{n} word to go.", "{n} words to go."),
        };
        let Some(day) = self.deadline.as_deref().map(clock::spoken) else { return left };
        let then = match self.needed {
            Some(n) if characters => count!(
                n,
                "{n} character a day gets you there by {day}.##length of a text",
                "{n} characters a day get you there by {day}.##length of a text",
                day = day
            ),
            Some(n) => count!(
                n,
                "{n} word a day gets you there by {day}.",
                "{n} words a day get you there by {day}.",
                day = day
            ),
            None => tr!("{day} has gone by; choose a new day whenever you like.", day = day),
        };
        sentences(&left, &then)
    }
}

/// The length of a stretch of days, if she wrote on them.
fn row(days: &[(String, Day)]) -> usize {
    if days[0].1.added > 0 { days.len() } else { 0 }
}

fn pace(days: &[(String, Day)]) -> usize {
    let days = &days[days.len().saturating_sub(28)..];
    let days = &days[days.iter().position(|d| d.1.added > 0).unwrap_or(days.len())..];
    days.iter().map(|d| written(&d.1)).sum::<usize>() / days.len().max(1)
}

/// `None` when nothing is left, nothing gets written, or it would take many years.
fn arrival(today: &str, left: usize, pace: usize) -> Option<Date> {
    if left == 0 || pace == 0 {
        return None;
    }
    let days = i64::try_from(left.div_ceil(pace)).ok().filter(|d| *d < 3650)?;
    today.parse::<Date>().ok()?.checked_add(jiff::Span::new().days(days)).ok()
}

fn chapters(book: &Book, volume: NodeId, counts: &mut Counts) -> Vec<Chapter> {
    let titles = titles(book);
    let mut out = vec![];
    let (mut loose, mut inside) = (0, None);
    for (depth, id) in book.walk_in(volume) {
        inside = inside.filter(|d| depth > *d);
        match book.node(id).kind {
            NodeKind::Chapter => {
                inside = Some(depth);
                let name = titles.get(&id).map(|t| t.name.clone()).unwrap_or_default();
                out.push(Chapter { id: Some(id), name, words: counts.words(book, id) });
            }
            NodeKind::Scene if inside.is_none() => loose += counts.words(book, id),
            _ => {}
        }
    }
    if loose > 0 {
        out.push(Chapter { id: None, name: tr("Outside chapters").into(), words: loose });
    }
    out
}

fn named(name: &str) -> String {
    if name.trim().is_empty() { tr("Without a name").into() } else { name.into() }
}
/// The largest first, scenes without one at the end.
fn sorted(mut shares: Vec<Share>, without: usize, label: &'static str) -> Vec<Share> {
    shares.retain(|s| s.scenes > 0);
    shares.sort_by_key(|s| std::cmp::Reverse(s.scenes));
    if without > 0 && !shares.is_empty() {
        shares.push(Share { name: label.into(), color: None, scenes: without });
    }
    shares
}

fn povs(book: &Book, scenes: &[NodeId]) -> Vec<Share> {
    let count = |id| scenes.iter().filter(|s| book.node(**s).pov == id).count();
    let share = |(id, s): (&_, &std::sync::Arc<loom_core::Sheet>)| Share {
        name: named(&s.name),
        color: Some(s.color),
        scenes: count(Some(*id)),
    };
    let shares: Vec<Share> = book.sheets.iter().map(share).collect();
    let without = scenes.len() - shares.iter().map(|s| s.scenes).sum::<usize>();
    sorted(shares, without, tr("Not chosen yet##scenes without a point of view"))
}

fn plotlines(book: &Book, scenes: &[NodeId]) -> Vec<Share> {
    let share = |(id, p): (&_, &loom_core::Named)| Share {
        name: named(&p.name),
        color: Some(p.color),
        scenes: scenes.iter().filter(|s| book.node(**s).plotlines.contains(id)).count(),
    };
    let known = |s: &&NodeId| book.node(**s).plotlines.iter().any(|p| book.plotlines.contains_key(p));
    let without = scenes.len() - scenes.iter().filter(known).count();
    sorted(book.plotlines.iter().map(share).collect(), without, tr("In no plotline##scenes without one"))
}

/// 95 as "1 h 35 min".
pub fn duration(minutes: u64) -> String {
    let hours = number((minutes / 60) as usize);
    match (minutes / 60, minutes % 60) {
        (0, m) => tr!("{n} min##minutes, short", n = m),
        (_, 0) => tr!("{n} h##hours, short", n = hours),
        (_, m) => tr!("{hours} h {minutes} min##short", hours = hours, minutes = m),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample;
    use loom_core::Language;

    const TODAY: &str = "2027-03-04";

    fn facts(book: &Book) -> Facts {
        Facts::of(book, Some(book.first()), &mut Counts::default(), TODAY)
    }

    #[test]
    fn the_outlook_is_friendly() {
        let mut b = Book::new("", "", Language::Turkish);
        assert!(facts(&b).outlook().starts_with("Every book"));
        let (first, scene) = (b.first(), b.scenes()[0]);
        b.node_mut(scene).text = "bir iki üç dört".into();
        assert!(facts(&b).outlook().starts_with("Set a goal"));
        b.node_mut(first).word_goal = Some(1004);
        assert_eq!(facts(&b).outlook(), "1,000 words to go.");
        b.volume_mut(first).deadline = Some("2027-03-05".into());
        assert_eq!(facts(&b).outlook(), "1,000 words to go. 500 words a day get you there by 5 March 2027.");
        b.node_mut(first).word_goal = Some(5);
        assert_eq!(facts(&b).outlook(), "1 word to go. 1 word a day gets you there by 5 March 2027.");
        b.volume_mut(first).deadline = Some("2027-03-01".into());
        assert!(facts(&b).outlook().contains("1 March 2027 has gone by"));
        b.node_mut(first).word_goal = Some(4);
        assert!(facts(&b).outlook().starts_with("You have reached"));
        assert_eq!(facts(&b).part(), Some(1.0));
    }

    #[test]
    fn the_pace_leads_to_a_day() {
        let mut b = Book::new("", "", Language::EnglishUk);
        let (first, scene) = (b.first(), b.scenes()[0]);
        b.node_mut(scene).text = "one two three four".into();
        b.node_mut(first).word_goal = Some(1004);
        assert_eq!(facts(&b).forecast(), None, "nothing written lately");
        for day in ["2027-03-01", "2027-03-02", "2027-03-04"] {
            b.days.insert(day.into(), Day { net: 100, added: 100, minutes: 5 });
        }
        let f = facts(&b);
        assert_eq!((f.pace, f.streak, f.longest), (75, 1, 2), "over the four days since the first one");
        assert_eq!(
            f.forecast().unwrap(),
            "At your pace of 75 words a day you reach the goal around 18 March 2027."
        );
        let end = |b: &mut Book, deadline: &str| {
            b.volume_mut(first).deadline = Some(deadline.into());
            facts(b).forecast().unwrap().split_once("18 March 2027.").unwrap().1.to_owned()
        };
        assert_eq!(end(&mut b, "2027-03-20"), " That is 2 days before the deadline.");
        assert_eq!(end(&mut b, "2027-03-19"), " That is 1 day before the deadline.");
        assert_eq!(end(&mut b, "2027-03-18"), " That is right on the deadline.");
        assert_eq!(end(&mut b, "2027-03-10"), "");
        b.add_volume(1, "Two");
        assert!(facts(&b).forecast().unwrap().starts_with("If you stay with this book"));
        assert!(Facts { pace: 1, ..facts(&b) }.forecast().unwrap().contains("your pace of 1 word a day"));
        b.node_mut(first).word_goal = Some(u32::MAX);
        assert_eq!(facts(&b).forecast(), None, "too far away to say");
        b.node_mut(first).word_goal = Some(4);
        assert_eq!(facts(&b).forecast(), None);
    }

    #[test]
    fn every_book_of_a_series_has_its_own_numbers() {
        let mut b = sample::book();
        let (one, before) = (b.first(), facts(&b).words);
        let two = b.add_volume(1, "The Ash Road");
        let c = b.add_node(two, 0, NodeKind::Chapter, "").unwrap();
        let s = b.add_node(c, 0, NodeKind::Scene, "").unwrap();
        b.node_mut(s).text = "Three small words".into();
        b.node_mut(two).word_goal = Some(6);
        let second = Facts::of(&b, Some(two), &mut Counts::default(), TODAY);
        assert_eq!((second.words, second.scenes, second.part()), (3, 1, Some(0.5)));
        assert_eq!(second.chapters.len(), 1);
        let first = Facts::of(&b, Some(one), &mut Counts::default(), TODAY);
        assert_eq!((first.words, first.goal), (before, Some(80_000)));

        let all = Facts::of(&b, None, &mut Counts::default(), TODAY);
        assert_eq!((all.words, all.goal, all.scenes), (before + 3, Some(80_006), first.scenes + 1));
        assert_eq!(all.books.iter().map(|v| v.words).collect::<Vec<_>>(), [before, 3]);
        assert!(all.chapters.is_empty() && all.deadline.is_none());
        b.node_mut(two).word_goal = None;
        let all = Facts::of(&b, None, &mut Counts::default(), TODAY);
        assert_eq!(all.goal, None, "not known before every book has one");
        assert!(all.outlook().starts_with("Give every book a goal"));
    }

    #[test]
    fn shares_and_chapters() {
        let mut b = sample::book();
        let f = facts(&b);
        assert_eq!((f.scenes, f.statuses), (8, [1, 2, 2, 2, 1]));
        assert_eq!(f.chapters.len(), 4);
        assert_eq!(f.chapters.iter().map(|c| c.words).sum::<usize>(), f.words);
        let seen: Vec<_> = f.povs.iter().map(|s| (s.name.as_str(), s.scenes)).collect();
        assert_eq!(seen, [("Ela Tuna", 5), ("Suna Tuna", 3)]);

        let ela = *b.sheets.keys().next().unwrap();
        b.sheets.remove(&ela); // still named by scenes
        let loose = b.add_node(b.first(), 0, NodeKind::Scene, "").unwrap();
        b.node_mut(loose).text = "tek başına".into();
        let f = facts(&b);
        assert_eq!(f.povs[1], Share { name: "Not chosen yet".into(), color: None, scenes: 6 });
        assert_eq!(f.chapters[4], Chapter { id: None, name: "Outside chapters".into(), words: 2 });
        assert_eq!(f.plotlines.last().unwrap().name, "In no plotline");
    }

    #[test]
    fn the_calendar_starts_on_a_monday() {
        let mut b = Book::default();
        b.days.insert(TODAY.into(), Day { net: -20, added: 100, minutes: 61 });
        let f = facts(&b);
        assert_eq!(f.days.len(), 52 * 7 + 4, "4 March 2027 is a Thursday");
        assert_eq!(f.days.last().unwrap().0, TODAY);
        assert_eq!((written(&f.today), f.streak, f.minutes), (0, 1, 61));
        assert_eq!([duration(5), duration(60), duration(61)], ["5 min", "1 h", "1 h 1 min"]);
    }
}
