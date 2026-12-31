<p align="center"><img src="assets/brand/logo.svg" width="420" alt="StoryLoom"></p>

StoryLoom is a quiet desktop studio for novelists, for macOS, Windows and Linux. Write your books, plan them, and see a whole series at once: every character, plotline and place as a thread on one line. It works without internet, keeps each project in one file on your own disk, and is made for books in Turkish and English.

![The timeline of StoryLoom with the scenes of a trilogy, one lane for each character](site/images/timeline-light.webp)

**[Website](https://uguryagmur.github.io/story-loom/)** · **[Guide for authors](docs/guide.md)** · [Later work](TODO.md)

## Install

Downloads will be on the [releases page](https://github.com/uguryagmur/story-loom/releases). The first release is in preparation; until then, build it from source.

## Build

You need [Rust](https://rustup.rs) 1.95 or newer.

```sh
cargo run --release            # start StoryLoom
tools/test.py                  # all tests, in parallel
```

It is native Rust with [egui](https://github.com/emilk/egui). [AGENTS.md](AGENTS.md) explains the architecture, the rules and how to add something; read it before you change code.

The website is the folder `site/`: plain HTML, CSS and JavaScript without a build step.

```sh
cargo test -p storyloom --test site -- --ignored   # takes all pictures of the app again (needs ImageMagick)
tools/check-site.py                                # links, HTML, sizes, nothing from other servers
```

## Licence

[MIT](LICENSE). The fonts in `assets/fonts` and `site/fonts` have their own open licences, which lie next to them.
