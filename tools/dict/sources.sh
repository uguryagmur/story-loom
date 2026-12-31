#!/bin/sh
# Fetches the Hunspell dictionaries of the other languages into a folder, as UTF-8.
# Usage: sources.sh <folder> [<language>...]     all languages if none is given
set -eu
mkdir -p "$1"
cd "$1"
shift
languages=" $* "
wanted() {
    case $languages in "  " | *" $1 "*) ;; *) return 1 ;; esac
}
libreoffice=https://raw.githubusercontent.com/LibreOffice/dictionaries/79195b017e6d70151337856c59e7d13d311d6630

fetch() { # <code> <path> [<encoding>]
    wanted "${1%-*}" || return 0
    for end in aff dic; do
        curl -fsSL --retry 3 "$libreoffice/$2.$end" | iconv -f "${3:-UTF-8}" -t UTF-8 > "$1.$end"
    done
}
fetch ar ar/ar
fetch cs cs_CZ/cs_CZ
fetch de de/de_DE_frami ISO-8859-1
fetch el el_GR/el_GR ISO-8859-7
fetch es es/es_ES
fetch es-AR es/es_AR
fetch es-MX es/es_MX
fetch fr fr_FR/dictionaries/fr
fetch hi hi_IN/hi_IN
fetch id id/id_ID ISO-8859-1
fetch it it_IT/it_IT
fetch ko ko_KR/ko_KR
fetch nb no/nb_NO
fetch nl nl_NL/nl_NL
fetch pl pl_PL/pl_PL ISO-8859-2
fetch pt pt_BR/pt_BR
fetch ro ro/ro_RO
fetch ru ru_RU/ru_RU
fetch sv sv_SE/dictionaries/sv_SE
fetch uk uk_UA/uk_UA
fetch vi vi/vi_VN

if wanted "fi"; then
    curl -fsSL --retry 3 -o fi.xpi https://github.com/fginter/hunspell-fi/releases/download/0.2/fi-spell-0.2.xpi
    unzip -p fi.xpi dictionaries/fi_FI/fi_FI.aff > fi.aff
    unzip -p fi.xpi dictionaries/fi_FI/fi_FI.dic > fi.dic
fi

if wanted ko; then
    mecab="mecab-ko-dic-2.1.1-20180720"
    curl -fsSL --retry 3 -o $mecab.tar.gz https://bitbucket.org/eunjeon/mecab-ko-dic/downloads/$mecab.tar.gz
    tar -xzf $mecab.tar.gz $mecab/NNG.csv $mecab/Foreign.csv
    cat $mecab/NNG.csv $mecab/Foreign.csv | cut -d, -f1 | LC_ALL=C sort -u > ko-nouns.txt
fi
