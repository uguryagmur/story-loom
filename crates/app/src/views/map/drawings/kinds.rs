//! The list of all kinds of drawings.

use super::{
    Group, Kind, Part, beasts, country, dry, faith, green, heights, land, modern, sea, settle, signs, story,
    war, water, ways,
};
use crate::i18n::msg;

pub(super) const fn kind(
    name: &'static str,
    title: &'static str,
    group: Group,
    size: f32,
    level: u8,
    draw: &'static [Part],
) -> Kind {
    let (mut count, mut i) = (0, 0);
    while i < draw.len() {
        count += draw[i].0;
        i += 1;
    }
    let writing = matches!(name.as_bytes(), b"banner" | b"label");
    Kind { name, title, group, count, size, level, writing, draw }
}

/// In the order of the collection inside each section.
pub const ALL: [Kind; 54] = [
    kind(
        "ocean",
        msg!("Seas and oceans"),
        Group::Water,
        0.42,
        0,
        &[(6, water::ocean), (10, water::ocean::ocean)],
    ),
    kind("lake", msg!("Lakes"), Group::Water, 0.12, 3, &[(8, water::lake), (10, water::lake::lake)]),
    kind("river", msg!("Rivers"), Group::Water, 0.22, 4, &[(8, water::river), (10, water::river::river)]),
    kind(
        "waterfall",
        msg!("Waterfalls"),
        Group::Water,
        0.07,
        6,
        &[(5, water::waterfall), (10, water::waterfall::waterfall)],
    ),
    kind("well", msg!("Wells and springs"), Group::Water, 0.06, 8, &[(16, country::well::well)]),
    kind(
        "continent",
        msg!("Continents"),
        Group::Land,
        0.5,
        1,
        &[(8, land::continent), (10, land::continent::continent)],
    ),
    kind("island", msg!("Islands"), Group::Land, 0.16, 2, &[(10, land::island), (10, land::island::island)]),
    kind(
        "coast",
        msg!("Coasts and reefs"),
        Group::Land,
        0.14,
        2,
        &[(6, land::coast), (10, water::coast::coast)],
    ),
    kind(
        "mountain",
        msg!("Mountains"),
        Group::Heights,
        0.11,
        6,
        &[(10, heights::mountain), (10, land::mountain::mountain)],
    ),
    kind(
        "volcano",
        msg!("Volcanoes"),
        Group::Heights,
        0.1,
        6,
        &[(7, heights::volcano), (10, land::volcano::volcano)],
    ),
    kind("hill", msg!("Hills"), Group::Heights, 0.1, 5, &[(7, heights::hill), (10, land::hill::hill)]),
    kind(
        "canyon",
        msg!("Cliffs and canyons"),
        Group::Heights,
        0.12,
        5,
        &[(6, heights::canyon), (10, dry::canyon::canyon)],
    ),
    kind("cave", msg!("Caves and rocks"), Group::Heights, 0.07, 6, &[(6, dry::rocks), (10, dry::cave::cave)]),
    kind(
        "forest",
        msg!("Forests"),
        Group::Green,
        0.12,
        7,
        &[(10, green::forest), (10, green::forest::forest)],
    ),
    kind(
        "jungle",
        msg!("Palms and jungle"),
        Group::Green,
        0.1,
        7,
        &[(6, green::jungle), (10, green::jungle::jungle)],
    ),
    kind(
        "grassland",
        msg!("Grassland and fields"),
        Group::Green,
        0.15,
        3,
        &[(7, green::grassland), (10, green::grassland::grassland)],
    ),
    kind("swamp", msg!("Swamps"), Group::Green, 0.14, 3, &[(5, green::swamp), (10, green::swamp::swamp)]),
    kind(
        "desert",
        msg!("Deserts"),
        Group::DryAndCold,
        0.2,
        3,
        &[(8, dry::desert), (10, dry::desert::desert)],
    ),
    kind("ice", msg!("Ice and snow"), Group::DryAndCold, 0.14, 3, &[(8, dry::ice), (10, dry::ice::ice)]),
    kind(
        "town",
        msg!("Towns and buildings"),
        Group::Settlements,
        0.07,
        8,
        &[(10, signs::town), (10, settle::town::town)],
    ),
    kind("city", msg!("Cities"), Group::Settlements, 0.1, 8, &[(16, settle::city::city)]),
    kind("castle", msg!("Castles and palaces"), Group::Settlements, 0.09, 8, &[(16, settle::castle::castle)]),
    kind("inn", msg!("Inns and markets"), Group::Settlements, 0.07, 8, &[(16, settle::inn::inn)]),
    kind(
        "building",
        msg!("Modern buildings"),
        Group::Settlements,
        0.07,
        8,
        &[(16, modern::building::building)],
    ),
    kind("temple", msg!("Temples and holy places"), Group::Faith, 0.08, 8, &[(16, faith::temple::temple)]),
    kind("ruin", msg!("Ruins and monuments"), Group::Faith, 0.08, 8, &[(16, faith::ruin::ruin)]),
    kind("grave", msg!("Graves and tombs"), Group::Faith, 0.07, 8, &[(16, faith::grave::grave)]),
    kind("mine", msg!("Mines and quarries"), Group::Work, 0.07, 8, &[(16, faith::mine::mine)]),
    kind("farm", msg!("Farms and mills"), Group::Work, 0.07, 8, &[(16, country::farm::farm)]),
    kind("oil", msg!("Oil and gas"), Group::Work, 0.07, 8, &[(16, modern::oil::oil)]),
    kind("factory", msg!("Factories and power"), Group::Work, 0.08, 8, &[(16, modern::factory::factory)]),
    kind("army", msg!("Armies"), Group::War, 0.09, 9, &[(16, war::army::army)]),
    kind("camp", msg!("Army camps"), Group::War, 0.09, 8, &[(16, war::camp::camp)]),
    kind("battle", msg!("Battles and sieges"), Group::War, 0.07, 9, &[(16, war::battle::battle)]),
    kind("fort", msg!("Forts and walls"), Group::War, 0.08, 8, &[(16, war::fort::fort)]),
    kind("modernwar", msg!("Modern warfare"), Group::War, 0.07, 9, &[(16, modern::modernwar::modernwar)]),
    kind(
        "ship",
        msg!("Ships and sea creatures"),
        Group::Sea,
        0.08,
        8,
        &[(8, signs::ship), (10, sea::ship::ship)],
    ),
    kind("pirate", msg!("Pirates"), Group::Sea, 0.07, 9, &[(16, sea::pirate::pirate)]),
    kind("treasure", msg!("Treasure"), Group::Sea, 0.06, 9, &[(16, sea::treasure::treasure)]),
    kind("warship", msg!("Warships"), Group::Sea, 0.09, 9, &[(16, sea::warship::warship)]),
    kind("harbour", msg!("Harbours and lighthouses"), Group::Sea, 0.08, 8, &[(16, beasts::harbour::harbour)]),
    kind("monster", msg!("Sea creatures"), Group::Creatures, 0.07, 9, &[(16, beasts::monster::monster)]),
    kind("dragon", msg!("Dragons and legends"), Group::Creatures, 0.07, 9, &[(16, beasts::dragon::dragon)]),
    kind("animal", msg!("Animals"), Group::Creatures, 0.05, 9, &[(16, beasts::animal::animal)]),
    kind(
        "way",
        msg!("Roads and borders"),
        Group::Travel,
        ways::SAMPLE,
        4,
        &[(ways::NAMES.len(), ways::sample)],
    ),
    kind("bridge", msg!("Bridges and crossings"), Group::Travel, 0.08, 8, &[(16, country::bridge::bridge)]),
    kind("wagon", msg!("Travellers and wagons"), Group::Travel, 0.07, 9, &[(16, country::wagon::wagon)]),
    kind("train", msg!("Trains, cars and planes"), Group::Travel, 0.08, 9, &[(16, country::train::train)]),
    kind(
        "sign",
        msg!("Signs of the story##a kind of drawings for a map: key, crown, heart"),
        Group::Story,
        0.05,
        10,
        &[(16, story::sign::sign)],
    ),
    kind("magic", msg!("Magic and wonders"), Group::Story, 0.07, 9, &[(16, story::magic::magic)]),
    kind("weather", msg!("Weather and sky"), Group::Story, 0.08, 10, &[(16, story::weather::weather)]),
    kind("label", msg!("Names for seas and lands"), Group::Writing, 0.2, 11, &[(6, story::label::label)]),
    kind("banner", msg!("Banners and scrolls"), Group::Writing, 0.18, 11, &[(16, story::banner::banner)]),
    kind(
        "compass",
        msg!("Compasses and ornaments"),
        Group::Writing,
        0.1,
        10,
        &[(16, story::compass::compass)],
    ),
];

impl Kind {
    /// For `tr`: related words the search finds it by, with commas between them.
    pub fn words(&self) -> &'static str {
        match self.name {
            "ocean" => msg!("water, waves, deep, bay, gulf##more words to find drawings by: Seas and oceans"),
            "lake" => msg!("water, pond, pool, oasis, lagoon##more words to find drawings by: Lakes"),
            "river" => msg!("water, stream, brook, delta, spring##more words to find drawings by: Rivers"),
            "waterfall" => msg!("water, cascade, river, spring##more words to find drawings by: Waterfalls"),
            "well" => msg!(
                "water, fountain, pump, bucket, cistern, oasis, thirst##more words to find drawings by: Wells and springs"
            ),
            "continent" => {
                msg!("land, country, mainland, world, realm##more words to find drawings by: Continents")
            }
            "island" => {
                msg!("land, isle, atoll, archipelago, shore##more words to find drawings by: Islands")
            }
            "coast" => msg!(
                "reef, beach, shore, cliff, lagoon, sand##more words to find drawings by: Coasts and reefs"
            ),
            "mountain" => {
                msg!("peak, summit, range, rock, snow, pass##more words to find drawings by: Mountains")
            }
            "volcano" => {
                msg!("lava, fire, crater, eruption, smoke, ash##more words to find drawings by: Volcanoes")
            }
            "hill" => msg!("down, slope, mound, meadow, barrow##more words to find drawings by: Hills"),
            "canyon" => {
                msg!("gorge, ravine, valley, chasm, rock##more words to find drawings by: Cliffs and canyons")
            }
            "cave" => msg!(
                "stone, boulder, cavern, grotto, mine, crystal##more words to find drawings by: Caves and rocks"
            ),
            "forest" => msg!("tree, wood, grove, pine, oak, leaves##more words to find drawings by: Forests"),
            "jungle" => msg!(
                "tree, palm, rainforest, tropics, oasis##more words to find drawings by: Palms and jungle"
            ),
            "grassland" => msg!(
                "meadow, steppe, farm, harvest, grass, wheat##more words to find drawings by: Grassland and fields"
            ),
            "swamp" => msg!("marsh, bog, moor, reeds, mud##more words to find drawings by: Swamps"),
            "desert" => msg!("sand, dune, cactus, oasis, heat, dry##more words to find drawings by: Deserts"),
            "ice" => msg!(
                "glacier, iceberg, winter, frost, cold, snow##more words to find drawings by: Ice and snow"
            ),
            "town" => msg!(
                "city, village, house, castle, tower, harbour, ruin, capital##more words to find drawings by: Towns and buildings"
            ),
            "city" => msg!(
                "town, capital, skyline, metropolis, walls, towers##more words to find drawings by: Cities"
            ),
            "castle" => msg!(
                "king, queen, throne, tower, fortress, manor, villa##more words to find drawings by: Castles and palaces"
            ),
            "inn" => msg!(
                "tavern, shop, bazaar, smithy, theatre, library, school##more words to find drawings by: Inns and markets"
            ),
            "building" => msg!(
                "skyscraper, hospital, police, airport, hotel, prison, museum##more words to find drawings by: Modern buildings"
            ),
            "temple" => msg!(
                "church, cathedral, mosque, synagogue, pagoda, shrine, monastery, altar##more words to find drawings by: Temples and holy places"
            ),
            "ruin" => msg!(
                "pyramid, sphinx, statue, standing stones, obelisk, aqueduct, excavation##more words to find drawings by: Ruins and monuments"
            ),
            "grave" => msg!(
                "cemetery, death, burial, crypt, mausoleum, memorial, coffin##more words to find drawings by: Graves and tombs"
            ),
            "mine" => msg!(
                "gold, silver, coal, gems, salt, ore, shaft, pickaxe##more words to find drawings by: Mines and quarries"
            ),
            "farm" => msg!(
                "barn, windmill, watermill, silo, bees, orchard, plough, harvest##more words to find drawings by: Farms and mills"
            ),
            "oil" => msg!(
                "well, derrick, pump, refinery, pipeline, tanker, platform, petrol##more words to find drawings by: Oil and gas"
            ),
            "factory" => msg!(
                "industry, power station, nuclear, dam, wind turbine, solar, steel, warehouse##more words to find drawings by: Factories and power"
            ),
            "army" => msg!(
                "soldiers, cavalry, infantry, archers, legion, knights, troops, general##more words to find drawings by: Armies"
            ),
            "camp" => msg!(
                "tent, bivouac, palisade, field hospital, depot, watch, headquarters, quarters##more words to find drawings by: Army camps"
            ),
            "battle" => msg!(
                "swords, catapult, trebuchet, ram, siege tower, cannon, duel, surrender##more words to find drawings by: Battles and sieges"
            ),
            "fort" => msg!(
                "fortress, tower, gate, bastion, citadel, watchtower, drawbridge, defence##more words to find drawings by: Forts and walls"
            ),
            "modernwar" => msg!(
                "tank, trench, bunker, aircraft, helicopter, missile, radar, soldier##more words to find drawings by: Modern warfare"
            ),
            "ship" => msg!(
                "boat, sail, pirate, whale, monster, kraken, anchor##more words to find drawings by: Ships and sea creatures"
            ),
            "pirate" => msg!(
                "skull, black flag, captain, parrot, hook, cannon, rum, robbers##more words to find drawings by: Pirates"
            ),
            "treasure" => msg!(
                "gold, chest, coins, jewels, map, cross, crown, key##more words to find drawings by: Treasure"
            ),
            "warship" => msg!(
                "navy, fleet, frigate, galley, submarine, aircraft carrier, naval battle##more words to find drawings by: Warships"
            ),
            "harbour" => msg!(
                "port, jetty, quay, dock, crane, buoy, fishing village, ferry##more words to find drawings by: Harbours and lighthouses"
            ),
            "monster" => msg!(
                "monster, kraken, mermaid, shark, dolphin, whale, octopus, fish##more words to find drawings by: Sea creatures"
            ),
            "dragon" => msg!(
                "monster, unicorn, griffin, phoenix, giant, troll, werewolf, ghost##more words to find drawings by: Dragons and legends"
            ),
            "animal" => msg!(
                "horse, wolf, bear, deer, eagle, lion, elephant, camel, cattle##more words to find drawings by: Animals"
            ),
            "way" => msg!(
                "path, trail, street, railway, train, river, wall, route, march, army, front, battle##more words to find drawings by: Roads and borders"
            ),
            "bridge" => msg!(
                "river, ford, viaduct, signpost, milestone, toll, tunnel, gate##more words to find drawings by: Bridges and crossings"
            ),
            "wagon" => msg!(
                "cart, coach, caravan, rider, pilgrims, sledge, balloon, refugees, journey##more words to find drawings by: Travellers and wagons"
            ),
            "train" => msg!(
                "railway, locomotive, station, bus, lorry, motorcycle, bicycle, airship, rocket##more words to find drawings by: Trains, cars and planes"
            ),
            "sign" => msg!(
                "heart, love, danger, secret, clue, key, crown, mask, letter, footprints##more words to find drawings by: Signs of the story"
            ),
            "magic" => msg!(
                "wizard, portal, spell, crystal, potion, rune, fairy, enchanted##more words to find drawings by: Magic and wonders"
            ),
            "weather" => msg!(
                "sun, moon, stars, rain, storm, lightning, snow, fog, wind, rainbow##more words to find drawings by: Weather and sky"
            ),
            "label" => msg!(
                "text, writing, title, letters, region, country##more words to find drawings by: Names for seas and lands"
            ),
            "banner" => msg!(
                "text, writing, title, ribbon, shield, sign, frame, flag##more words to find drawings by: Banners and scrolls"
            ),
            "compass" => msg!(
                "wind rose, north, scale, sextant, globe, corner, frame##more words to find drawings by: Compasses and ornaments"
            ),
            _ => "",
        }
    }
}
