//! Makes `crates/core/src/lang/collation.postcard`: the alphabetical order of all languages of
//! StoryLoom, cut out of the data of Unicode, which it downloads. The same versions in
//! `Cargo.toml` give the same file. After adding a language that has rules of its own:
//!
//!     cd tools/collation && cargo run --release

use icu_collator::provider::*;
use icu_normalizer::provider::*;
use icu_provider_export::{blob_exporter::BlobExporter, prelude::*};
use icu_provider_source::SourceDataProvider;
use std::fs::File;

/// `und` has the general rules, which are enough for the languages that are not here.
const LANGUAGES: &str = "und ar cs el es fi hi ja ko no pl ro ru sv tr uk vi zh";
const FILE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../crates/core/src/lang/collation.postcard");

fn main() {
    let source = SourceDataProvider::new();
    let languages = LANGUAGES.split(' ').map(|l| DataLocaleFamily::single(l.parse().unwrap()));
    let fallback = LocaleFallbacker::try_new_unstable(&source).unwrap();
    let file = File::create(FILE).unwrap();
    ExportDriver::new(languages, DeduplicationStrategy::None.into(), fallback)
        // Only the usual order of each language, no telephone books.
        .with_marker_attributes_filter("collator", |a| a.is_empty())
        .with_markers([
            CollationSpecialPrimariesV1::INFO,
            CollationRootV1::INFO,
            CollationTailoringV1::INFO,
            CollationDiacriticsV1::INFO,
            CollationJamoV1::INFO,
            CollationMetadataV1::INFO,
            CollationReorderingV1::INFO,
            NormalizerNfdDataV1::INFO,
            NormalizerNfdTablesV1::INFO,
        ])
        .export(&source, BlobExporter::new_with_sink(Box::new(file)))
        .unwrap();
}
