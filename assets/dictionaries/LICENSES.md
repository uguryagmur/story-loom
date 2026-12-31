# Licences of the dictionaries beside the program

Each file `<language>.dawg.gz` in this folder is a dictionary of its own with its own licence. StoryLoom reads them
while it runs and holds nothing of them itself; any of them can be left out or replaced. The licences are in `licences`.

All are changed forms of other works. `tools/dict` of StoryLoom made them: it unites all forms of a Hunspell
dictionary, adds the words in its lists `<language>-extra.txt`, takes out those in `<language>-reject.txt`, and marks
how common a word is. The source of a file is the original below, these lists and that program. The originals, except
the Finnish one and the Korean nouns, are in https://github.com/LibreOffice/dictionaries at the commit
79195b017e6d70151337856c59e7d13d311d6630; `tools/dict/sources.sh` fetches them.

StoryLoom's part of the source, `tools/dict` with its lists, is in the source of StoryLoom: at
https://github.com/uguryagmur/story-loom, for version X.Y.Z under the tag `vX.Y.Z`, and as the file
`StoryLoom-source.tar.gz` at https://github.com/uguryagmur/story-loom/releases/tag/vX.Y.Z (the version is in the
settings, under About). That file also has the originals of all dictionaries that are under the GPL or
LGPL alone (`cs`, `de`, `hi`, `id`, `it`, `ko`, `sv`, `vi`), in `tools/dict/originals`.

| File | By | Licence |
|---|---|---|
| `ar` | Ayaspell, © Mohamed Kebdani, Taha Zerrouki | MPL 1.1 (also GPL 2, LGPL 2.1) |
| `cs` | Petr Kolář, Miroslav Pošta and others | GPL 2 |
| `de` | igerman98, © 1998-2016 Björn Jacke, with additions by Franz Michael Baumann | GPL 3 (also GPL 2) |
| `el` | Steve Stavropoulos, Evripidis Papakostas and others | MPL 1.1 (also GPL 2, LGPL 2.1) |
| `es` | RLA-ES, Santiago Bosio and others | MPL 1.1 (also GPL 3, LGPL 3) |
| `fi` | hunspell-fi by Filip Ginter, https://github.com/fginter/hunspell-fi, from texts collected by TurkuNLP | CC0 1.0 |
| `fr` | Olivier R. and others, https://grammalecte.net | MPL 2.0 |
| `hi` | GNU Aspell Hindi, © 2005 Swapnil Hajare, Swapnil Sant | GPL 2 |
| `id` | © 2004-2022 hunspell-id Authors, https://github.com/shuLhan/hunspell-id | LGPL 3 |
| `it` | © 2020-2022 LibreItalia, Marina Latini, and © 2001-2015 others, Andrea Pescetti among them | GPL 3 |
| `ko` | Changwoo Ryu, https://github.com/spellcheck-ko/hunspell-dict-ko, with nouns of mecab-ko-dic by Yongwoon Lee and Yungho Yu, https://bitbucket.org/eunjeon/mecab-ko-dic | GPL 3, the nouns Apache 2.0 |
| `nb` | Ordbanken of the Nasjonalbiblioteket and Nyordsliste (hdl.handle.net/11509/152) of CLARINO Bergen, put together by Lars Bungum | CC BY 4.0, CLARIN PUB +BY |
| `nl` | Stichting OpenTaal, https://www.opentaal.org | BSD, below (also CC BY 3.0) |
| `pl` | sjp.pl, Marek Futrega and others | MPL 2.0 (also GPL, LGPL, Apache 2.0, CC SA 1.0) |
| `pt` | VERO, © 2006-2013 Raimundo Santos Moura | LGPL 3 (also MPL) |
| `ro` | © 2005-2013 Rospell Team, http://rospell.sourceforge.net | MPL 1.1 (also GPL 2, LGPL 2.1) |
| `ru` | © 1997-2008 Alexander I. Lebedev | BSD, below |
| `sv` | © 2003-2019 Göran Andersson | LGPL 3 |
| `uk` | dict_uk, Andriy Rysin and others, https://github.com/brown-uk/dict_uk | MPL 1.1 |
| `vi` | Ivan Garcia, Nguyễn Xuân Minh, from the word list of Hồ Ngọc Đức | GPL 2 |

How common a word is was counted in the sentences of Tatoeba, https://tatoeba.org, by its contributors, CC BY 2.0 FR
(https://creativecommons.org/licenses/by/2.0/fr/). Only word counts were taken, no sentences.

## Dutch

```text
Copyright (c) 2020, OpenTaal
All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

* Redistributions of source code must retain the above copyright notice, this
  list of conditions and the following disclaimer.

* Redistributions in binary form must reproduce the above copyright notice,
  this list of conditions and the following disclaimer in the documentation
  and/or other materials provided with the distribution.

* Neither the name of the copyright holder nor the names of its
  contributors may be used to endorse or promote products derived from
  this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE
FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER
CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY,
OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

## Russian

This is a modified version.

```text
Copyright (c) 1997-2008, Alexander I. Lebedev

All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions
are met:
* Redistributions of source code must retain the above copyright
  notice, this list of conditions and the following disclaimer.
* Redistributions in binary form must reproduce the above copyright
  notice, this list of conditions and the following disclaimer in the
  documentation and/or other materials provided with the distribution.
* Modified versions must be clearly marked as such.
* The name of Alexander I. Lebedev may not be used to endorse or promote
  products derived from this software without specific prior written
  permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE
ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT OWNER OR CONTRIBUTORS BE
LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR
CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF
SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS
INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN
CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE)
ARISING IN ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE
POSSIBILITY OF SUCH DAMAGE.
```
