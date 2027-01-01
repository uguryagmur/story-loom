//! What a map shows, worked out from the book once after every change.

use super::{camera::Share, desk::Span};
use crate::playback::Line;
use loom_core::{
    Book, NodeId, Piece, PieceId, PinTarget, SheetId, SheetKind, StoryMap, lang, moment::journey,
};
use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

/// Journeys that are shown before the author chooses.
const AT_FIRST: usize = 3;
const STOPS_AT_FIRST: usize = 30;

pub struct Journey {
    /// `None` is the story itself, scene after scene.
    pub who: Option<SheetId>,
    /// Places in the order of the scenes that stand on this map.
    pub stops: Vec<usize>,
}

#[derive(Default)]
pub struct Stage {
    pub line: Arc<Line>,
    /// The scenes that are shown, one after the other.
    pub order: Vec<NodeId>,
    /// Where each scene of `order` stands, by its own pin or that of its place.
    pub at: Vec<Option<Share>>,
    /// The place on whose pin a scene without its own stands.
    pub host: Vec<Option<SheetId>>,
    /// The scenes that stand on the pin of a place.
    pub guests: HashMap<SheetId, Vec<usize>>,
    pub places: Vec<(SheetId, Share)>,
    /// The story first, then the characters with the most stops first.
    pub journeys: Vec<Journey>,
    /// What is not on this map.
    pub loose_places: Vec<SheetId>,
    pub loose_scenes: Vec<usize>,
    /// The drawings that are not there in every scene.
    pub spans: HashMap<PieceId, Span>,
    /// The pinned places, as in `places`, that have the same name as a drawing.
    pub twins: HashMap<PieceId, Vec<usize>>,
}

impl Stage {
    pub fn new(book: &Book, map: &StoryMap, line: &Arc<Line>) -> Self {
        let order = line.shown.clone();
        let index: HashMap<NodeId, usize> = order.iter().enumerate().map(|(i, id)| (*id, i)).collect();
        let mut at = vec![None; order.len()];
        for (id, pos) in journey(book, map, &order, None) {
            at[index[&id]] = Some(pos);
        }
        let own: HashSet<NodeId> = map
            .pins
            .iter()
            .filter_map(|p| match p.target {
                PinTarget::Scene(id) => Some(id),
                PinTarget::Place(_) => None,
            })
            .collect();
        let host = order.iter().zip(&at).map(|(id, at)| {
            at.filter(|_| !own.contains(id))?;
            book.get(*id)?.place
        });
        let host: Vec<Option<SheetId>> = host.collect();
        let mut guests: HashMap<SheetId, Vec<usize>> = HashMap::new();
        for (i, host) in host.iter().enumerate() {
            if let Some(host) = host {
                guests.entry(*host).or_default().push(i);
            }
        }
        let mut places: Vec<(SheetId, Share)> = vec![];
        for p in &map.pins {
            if let PinTarget::Place(id) = p.target
                && book.sheets.contains_key(&id)
                && places.iter().all(|(known, _)| *known != id)
            {
                places.push((id, p.pos));
            }
        }

        let stops = |who| journey(book, map, &order, who).iter().map(|(id, _)| index[id]).collect();
        let people = book.sheets.iter().filter(|(_, s)| s.kind == SheetKind::Character);
        let people = people.map(|(id, _)| Journey { who: Some(*id), stops: stops(Some(*id)) });
        let mut people: Vec<Journey> = people.filter(|j| !j.stops.is_empty()).collect();
        people.sort_by_key(|j| std::cmp::Reverse(j.stops.len()));
        let mut journeys = vec![Journey { who: None, stops: stops(None) }];
        journeys.append(&mut people);

        let pinned: HashSet<SheetId> = places.iter().map(|p| p.0).collect();
        let loose = book.sheets.iter().filter(|(id, s)| s.kind == SheetKind::Place && !pinned.contains(id));
        let mut loose_places: Vec<SheetId> = loose.map(|(id, _)| *id).collect();
        let name = |id: &SheetId| &book.sheets[id].name;
        loose_places.sort_by(|a, b| loom_core::lang::compare(book.language, name(a), name(b)));
        let loose_scenes = (0..order.len()).filter(|i| at[*i].is_none()).collect();
        // One in the trash counts as the next that is left, as it will when the trash is emptied.
        let count = line.order.len();
        let place = |scene: Option<NodeId>| line.ends.before(scene?);
        let span = |p: &Piece| {
            let from = place(p.from).map(|at| at.min(count.saturating_sub(1)));
            [from, place(p.until).filter(|at| *at < count)]
        };
        let spans = map.pieces.iter().map(|p| (p.id, span(p))).filter(|(_, s)| *s != [None; 2]).collect();
        let plain = |name: &str| lang::lower(book.language, name.trim());
        let named: Vec<String> = places.iter().map(|(id, _)| plain(&book.sheets[id].name)).collect();
        let twins = map.pieces.iter().filter(|p| !p.name.is_empty()).filter_map(|p| {
            let name = plain(&p.name);
            let same: Vec<usize> = (0..named.len()).filter(|i| named[*i] == name).collect();
            (!same.is_empty()).then_some((p.id, same))
        });
        let twins = twins.collect();
        Self {
            spans,
            twins,
            line: line.clone(),
            order,
            at,
            host,
            guests,
            places,
            journeys,
            loose_places,
            loose_scenes,
        }
    }

    /// Shows a pin somewhere else while it is dragged.
    pub fn moved(&mut self, target: PinTarget, to: Share) {
        match target {
            PinTarget::Scene(id) => {
                if let Some(i) = self.order.iter().position(|s| *s == id) {
                    (self.at[i], self.host[i]) = (Some(to), None);
                    self.guests.values_mut().for_each(|g| g.retain(|guest| *guest != i));
                }
            }
            PinTarget::Place(id) => {
                self.places.iter_mut().filter(|p| p.0 == id).for_each(|p| p.1 = to);
                for (at, _) in self.at.iter_mut().zip(&self.host).filter(|(_, h)| **h == Some(id)) {
                    *at = Some(to);
                }
            }
        }
    }

    pub fn journey(&self, who: Option<SheetId>) -> Option<&Journey> {
        self.journeys.iter().find(|j| j.who == who)
    }
    /// The few journeys that say the most, or the story if nobody travels. In a long series
    /// one alone fills the map; more of them would be a tangle.
    pub fn first_choice(&self) -> Vec<Option<SheetId>> {
        let travels = |j: &&Journey| {
            let mut spots = j.stops.iter().filter_map(|i| self.at[*i]);
            let first = spots.next();
            spots.any(|s| Some(s) != first)
        };
        let mut stops = 0;
        let few = |j: &&Journey| {
            stops += j.stops.len();
            stops <= STOPS_AT_FIRST || stops == j.stops.len()
        };
        let some = self.journeys[1..].iter().filter(travels).take(AT_FIRST).take_while(few);
        let some: Vec<_> = some.map(|j| j.who).collect();
        if some.is_empty() { vec![None] } else { some }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use loom_core::{AssetId, MapId, Pin, PinId, moment::Order};

    fn stage(b: &Book, map: &StoryMap, order: Order) -> Stage {
        Stage::new(b, map, &Arc::new(Line::new(b, order, None)))
    }

    fn pinned(b: &Book, targets: &[(PinTarget, Share)]) -> StoryMap {
        let pins = targets.iter().enumerate();
        let pins = pins.map(|(i, (target, pos))| Pin { id: PinId(i as u64), target: *target, pos: *pos });
        assert!(b.maps.is_empty());
        StoryMap {
            id: MapId(1),
            name: String::new(),
            image: AssetId(1),
            pins: pins.collect(),
            pieces: vec![],
            water: Default::default(),
        }
    }

    #[test]
    fn a_long_series_starts_with_one_journey() {
        let shown = |b: &Book| stage(b, &b.maps[0], Order::Story).first_choice().len();
        assert_eq!((shown(&crate::sample::series()), shown(&crate::sample::book())), (1, AT_FIRST));
    }

    #[test]
    fn scenes_stand_on_their_own_pin_or_at_their_place() {
        let mut b = crate::sample::book();
        b.maps.clear();
        let scenes = b.scenes();
        let light = b.node(scenes[0]).place.unwrap();
        let (a, c) = ([0.2, 0.2], [0.7, 0.7]);
        let map = pinned(
            &b,
            &[
                (PinTarget::Place(light), a),
                (PinTarget::Scene(scenes[1]), c),
                (PinTarget::Place(SheetId(999)), c),
            ],
        );
        let mut s = stage(&b, &map, Order::Reading);
        assert_eq!((s.at[0], s.host[0]), (Some(a), Some(light)));
        assert_eq!((s.at[1], s.host[1]), (Some(c), None));
        assert_eq!(s.at[2], None);
        assert_eq!(s.places, [(light, a)], "the pin of a place that is gone does not count");
        assert_eq!((s.loose_places.len(), &s.loose_scenes[..]), (2, &[2, 3, 4, 6, 7][..]));
        assert_eq!(s.journeys[0].stops, [0, 1, 5]);

        s.moved(PinTarget::Place(light), c);
        assert_eq!((s.at[0], s.at[5]), (Some(c), Some(c)));
        s.moved(PinTarget::Scene(scenes[0]), a);
        assert_eq!((s.at[0], s.host[0], s.at[5]), (Some(a), None, Some(c)));

        b.trash_node(scenes[1]);
        let s = stage(&b, &map, Order::Story);
        assert!(!s.order.contains(&scenes[1]));
        assert_eq!(s.journeys[0].stops, [0, 1], "the confession first, then the key");
    }

    #[test]
    fn only_a_few_journeys_at_first() {
        let mut b = crate::sample::book();
        b.maps.clear();
        let scenes = b.scenes();
        let pins = |b: &Book| -> Vec<(PinTarget, Share)> {
            let places = b.sheets.iter().filter(|(_, s)| s.kind == SheetKind::Place);
            places.enumerate().map(|(i, (id, _))| (PinTarget::Place(*id), [i as f32 / 5.0, 0.5])).collect()
        };
        let s = stage(&b, &pinned(&b, &pins(&b)), Order::Story);
        assert_eq!(s.first_choice().len(), AT_FIRST);
        assert!(s.journeys[1].stops.len() >= s.journeys[2].stops.len());
        for id in scenes {
            let n = b.node_mut(id);
            (n.pov, n.characters) = (None, Default::default());
        }
        let s = stage(&b, &pinned(&b, &pins(&b)), Order::Story);
        assert_eq!(s.first_choice(), [None]);
    }

    #[test]
    fn one_book_has_only_its_own_scenes_and_journeys() {
        let mut b = crate::sample::series();
        b.maps.clear();
        b.maps.clear();
        let [one, two, _] = b.volumes()[..] else { panic!("three books") };
        let (first, second) = (b.scenes_in(one), b.scenes_in(two));
        let targets = [(PinTarget::Scene(first[2]), [0.2; 2]), (PinTarget::Scene(second[1]), [0.6; 2])];
        let map = pinned(&b, &targets);
        assert_eq!(stage(&b, &map, Order::Reading).journeys[0].stops, [2, first.len() + 1]);
        let s = Stage::new(&b, &map, &Arc::new(Line::new(&b, Order::Reading, Some(two))));
        assert_eq!((&s.order, &s.journeys[0].stops[..]), (&second, &[1][..]));
        assert_eq!(s.loose_scenes.len(), second.len() - 1);
    }

    #[test]
    fn drawings_know_the_whole_story_when_one_book_is_shown() {
        let b = crate::sample::series();
        let [one, two, _] = b.volumes()[..] else { panic!("three books") };
        let (first, second) = (b.scenes_in(one), b.scenes_in(two));
        let mut map = StoryMap::new(MapId(1), "", AssetId(1));
        let piece = Piece::new(loom_core::PieceId(1), "island-1", [0.5; 2], 0.2);
        map.pieces.push(Piece { from: Some(second[1]), ..piece });
        for only in [one, two] {
            let s = Stage::new(&b, &map, &Arc::new(Line::new(&b, Order::Reading, Some(only))));
            assert_eq!(s.spans[&loom_core::PieceId(1)], [Some(first.len() + 1), None]);
            assert_eq!(s.line.place(0), Some(if only == one { 0 } else { first.len() }));
        }
    }
}
