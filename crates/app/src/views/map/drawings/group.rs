//! The sections of the collection.

use crate::i18n::tr;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Group {
    Water,
    Land,
    Heights,
    Green,
    DryAndCold,
    Settlements,
    Faith,
    Work,
    War,
    Sea,
    Creatures,
    Travel,
    Story,
    Writing,
}

impl Group {
    /// In the order of the collection.
    pub const ALL: [Self; 14] = [
        Self::Water,
        Self::Land,
        Self::Heights,
        Self::Green,
        Self::DryAndCold,
        Self::Settlements,
        Self::Faith,
        Self::Work,
        Self::War,
        Self::Sea,
        Self::Creatures,
        Self::Travel,
        Self::Story,
        Self::Writing,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::Water => tr("Water##drawings for a map: lakes, rivers"),
            Self::Land => tr("Land##drawings for a map: continents, islands"),
            Self::Heights => tr("Heights##drawings for a map: mountains, hills, rocks"),
            Self::Green => tr("Woods and fields##drawings for a map"),
            Self::DryAndCold => tr("Desert and ice##drawings for a map"),
            Self::Settlements => tr("Towns and houses##drawings for a map"),
            Self::Faith => tr("Faith and ruins##drawings for a map: temples, graves"),
            Self::Work => tr("Work and trade##drawings for a map: mines, mills, markets"),
            Self::War => tr("War##drawings for a map: battles, armies"),
            Self::Sea => tr("At sea##drawings for a map: ships, harbours"),
            Self::Creatures => tr("Creatures##drawings for a map: animals, monsters"),
            Self::Travel => tr("On the way##drawings for a map: roads, borders, camps"),
            Self::Story => tr("Story##drawings for a map: a heart, a key, magic, weather"),
            Self::Writing => tr("Writing and frames##drawings for a map: banners, compasses"),
        }
    }
    /// The drawing that stands for it on its button.
    pub fn picture(self) -> &'static str {
        match self {
            Self::Water => "waterfall-1",
            Self::Land => "island-2",
            Self::Heights => "mountain-3",
            Self::Green => "forest-2",
            Self::DryAndCold => "desert-7",
            Self::Settlements => "town-1",
            Self::Faith => "temple-1",
            Self::Work => "mine-13",
            Self::War => "battle-1",
            Self::Sea => "ship-2",
            Self::Creatures => "animal-13",
            Self::Travel => "bridge-11",
            Self::Story => "sign-5",
            Self::Writing => "banner-2",
        }
    }
}
