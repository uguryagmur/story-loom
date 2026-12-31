# Licences

StoryLoom is free software under the MIT licence (`LICENSE`), © 2026 Ugur Yagmur. It contains these works of others.
Every package has their licences in full; `packaging/licences.py` puts them there.

| What | From | Version | Licence | Text |
|---|---|---|---|---|
| Literata, Literata Italic | The Literata Project Authors, https://github.com/googlefonts/literata | 3.103 | SIL Open Font License 1.1 | `assets/fonts/OFL-Literata.txt` |
| Inter | The Inter Project Authors, https://github.com/rsms/inter | 4.001 | SIL Open Font License 1.1 | `assets/fonts/OFL-Inter.txt` |
| EB Garamond, EB Garamond Italic | The EB Garamond Project Authors, https://github.com/octaviopardo/EBGaramond12 | 1.003 | SIL Open Font License 1.1 | `assets/fonts/OFL-EBGaramond.txt` |
| Noto Emoji | Google, https://github.com/googlefonts/noto-emoji | 1.05 | SIL Open Font License 1.1 | `assets/fonts/OFL-NotoEmoji.txt` |
| Noto Sans Arabic, Noto Naskh Arabic | The Noto Project Authors, https://github.com/notofonts/arabic | 2.012, 2.021 | SIL Open Font License 1.1 | `assets/fonts/OFL-NotoArabic.txt` |
| Noto Sans Devanagari, Noto Serif Devanagari | The Noto Project Authors, https://github.com/notofonts/devanagari | 2.007, 2.006 | SIL Open Font License 1.1 | `assets/fonts/OFL-NotoDevanagari.txt` |
| Noto Sans CJK JP, cut down to the characters in the names of languages, and for tests to some hundred | Adobe, https://github.com/notofonts/noto-cjk | 2.004 | SIL Open Font License 1.1 | `assets/fonts/OFL-NotoCJK.txt` |
| Lucide icons, cut down to those in `tools/icons.txt` | Lucide Contributors, https://lucide.dev, partly from Feather by Cole Bemis | see `tools/icons.py` | ISC, partly MIT | `assets/fonts/LICENSE-Lucide.txt` |
| Turkish and English dictionaries | hunspell-tr, SCOWL, Wikidata, Tatoeba | see the text | MPL-2.0, SCOWL, CC0, CC BY 2.0 FR | `crates/spell/data/LICENSES.md` |
| Hyphenation patterns of 17 languages | their authors, through hypher, https://github.com/typst/hypher | 0.1.8 | MIT, LPPL, BSD-3-Clause and notices like them | `assets/LICENSE-Hyphenation.txt` |
| Alphabetical order of the languages, `crates/core/src/lang/collation.postcard` | Unicode CLDR, through ICU4X, https://github.com/unicode-org/icu4x | see `tools/collation` | Unicode-3.0 | `icu_collator` in `Rust crates.txt` |
| Rust crates | their authors, listed in `Cargo.lock` | see `Cargo.lock` | MIT, Apache-2.0 and similar; `deny.toml` has the list | `Rust crates.txt` in the packages |

## The source

The source of StoryLoom, with the converter and the lists of the dictionaries, is at
https://github.com/uguryagmur/story-loom, for version X.Y.Z under the tag `vX.Y.Z`. Each release has it as the file
`StoryLoom-source.tar.gz`, together with the originals of the dictionaries under the GPL or LGPL alone.

## Dictionaries of the other languages

They are not in the program: they lie beside it as files, each with its own licence, and can be replaced. Authors,
conditions and changes are in `assets/dictionaries/LICENSES.md`, the texts of the licences in
`assets/dictionaries/licences`; both come with every package. A path is one in
https://github.com/LibreOffice/dictionaries at the commit 79195b017e6d70151337856c59e7d13d311d6630.

| Language | From | Version | Licence |
|---|---|---|---|
| Arabic | `ar/ar` | 3.5 | MPL 1.1, GPL 2 or LGPL 2.1 |
| Czech | `cs_CZ/cs_CZ` | 2021.07 | GPL 2 |
| Dutch | `nl_NL/nl_NL` | 2.20.21 | BSD or CC BY 3.0 |
| Finnish | https://github.com/fginter/hunspell-fi | 0.2 | CC0 1.0 |
| French | `fr_FR/dictionaries/fr` | 7.7 | MPL 2.0 |
| German | `de/de_DE_frami` | 20161207+frami20170109 | GPL 2 or 3 |
| Greek | `el_GR/el_GR` | 0.9 | MPL 1.1, GPL 2 or LGPL 2.1 |
| Hindi | `hi_IN/hi_IN` | 2008.02.01, from aspell-hi 0.01 | GPL 2 |
| Indonesian | `id/id_ID` | 2022.09.21 | LGPL 3 |
| Italian | `it_IT/it_IT` | 5.1.1 | GPL 3 |
| Korean | `ko_KR/ko_KR` | 0.7.92 | GPL 3 |
| Korean, more nouns | https://bitbucket.org/eunjeon/mecab-ko-dic | 2.1.1-20180720 | Apache 2.0 |
| Norwegian (Bokmål) | `no/nb_NO` | 3.0 | CC BY 4.0, CLARIN PUB +BY; of its GPL 2 affix file nothing is used |
| Polish | `pl_PL/pl_PL` | 2017.05.14 | GPL, LGPL, MPL, Apache 2.0 or CC SA 1.0 |
| Portuguese (Brazil) | `pt_BR/pt_BR` | 3.3.0 | LGPL 3 or MPL |
| Romanian | `ro/ro_RO` | 3.3.10 | MPL 1.1, GPL 2 or LGPL 2.1 |
| Russian | `ru_RU/ru_RU` | 2012.12.03.2 | BSD |
| Spanish | `es/es_ES`, `es/es_AR`, `es/es_MX` | 2.9 | MPL 1.1, GPL 3 or LGPL 3 |
| Swedish | `sv_SE/dictionaries/sv_SE` | 2.42 | LGPL 3 |
| Ukrainian | `uk_UA/uk_UA` | 6.7.5 | MPL 1.1 |
| Vietnamese | `vi/vi_VN` | 1.0.45 | GPL 2 |

Japanese and Chinese have no dictionary: they write no spaces between words, and a wrong character is a right one in
the wrong place, which no list of words can find.

## StoryLoom

The logo and the app icon in `assets/brand` are part of StoryLoom.
