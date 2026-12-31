<p align="center"><img src="assets/brand/logo.svg" width="420" alt="StoryLoom"></p>

StoryLoom is a quiet desktop studio for novelists, for macOS, Windows and Linux. Write your books, plan them, and see a whole series at once: every character, plotline and place as a thread on one line. It works without internet, keeps each project in one file on your own disk, and is made for books in 24 languages, with menus in the same 24.

![The timeline of StoryLoom with the scenes of a trilogy, one lane for each character](site/images/timeline-light.webp)

**[Website](https://storyloom.uguryagmur.com/)** · **[Guide for authors](docs/guide.md)** · [Later work](TODO.md)

## Install

**Download it from the [website](https://storyloom.uguryagmur.com/#download)** or the [releases page](https://github.com/uguryagmur/story-loom/releases/latest).

| System | File | First start |
|---|---|---|
| **Mac**, macOS 11 or later | `StoryLoom-macos-arm64.dmg` for an Apple chip, `StoryLoom-macos-x86_64.dmg` for Intel; drag StoryLoom into Applications | macOS says that it cannot check StoryLoom: close the message, then **Open Anyway** in System Settings, Privacy & Security |
| **Windows** 10 or 11, 64-bit | `StoryLoom-windows-x64-setup.exe`, or `StoryLoom-windows-x64.zip` to run it without installing | “Windows protected your PC”: **More info**, then **Run anyway** |
| **Linux** x86_64 from 2024 on (glibc 2.39) | `.deb` for Ubuntu, Debian and Mint; `.tar.gz` with `install.sh`, or `.AppImage`, for all others | |

The warnings come because the files are not signed with a paid certificate. StoryLoom never connects to the internet, so it does not tell you about new versions: your version is in the settings, and [CHANGELOG.md](CHANGELOG.md) says what is new. Install the new one over the old; your books stay as they are.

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

[MIT](LICENSE). The fonts, dictionaries and hyphenation patterns have open licences of their own: [assets/LICENSES.md](assets/LICENSES.md) lists them. The dictionaries of some languages are under the GPL; `StoryLoom-source.tar.gz` of each release has their source.
