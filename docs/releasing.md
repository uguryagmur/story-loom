# Releases

Work goes to `next`. `main` is what the next release is made from and what the website shows. A release is what is on the branch `release`. CI runs on every branch; when `main` moves up to a commit that has passed on `next`, it is not tested again.

Every push to `release` (normally a merged pull request) whose version in `Cargo.toml` has no release yet runs all tests on the three systems, builds the packages, starts each with a book, and publishes with the tag `vX.Y.Z`:

| File | For |
|---|---|
| `StoryLoom-macos-arm64.dmg`, `StoryLoom-macos-x86_64.dmg` | macOS 11 and later, with an Apple or an Intel chip |
| `StoryLoom-windows-x64-setup.exe`, `StoryLoom-windows-x64.zip` | Windows 10 and 11 |
| `StoryLoom-linux-x86_64.deb` | Ubuntu 24.04+, Debian 13+ |
| `StoryLoom-linux-x86_64.AppImage`, `StoryLoom-linux-x86_64.tar.gz` | Fedora 40+ and any Linux with glibc 2.39+; the second installs for one user |
| `StoryLoom-source.tar.gz` | the source at the tag, with the originals of the GPL dictionaries, which their licences ask for (`.github/release/source.sh`) |
| `SHA256SUMS` | checksums of all of them |

The names carry no version, so `releases/latest/download/NAME` always works. The website links there.

A system whose tests fail is left out and named in the notes; the others are published. The very first release needs all three. What is the same everywhere (style, offline, coverage, EPUB, website) is tested once: when that fails, nothing is published. A release is marked "latest" only when it has files for every system the latest one has, so the links of the website never break.

## Settings of the repository

Once, by the owner. `R` stands for `repos/uguryagmur/story-loom`.

1. **The monthly pull request:** Settings → Actions → General → Workflow permissions → "Allow GitHub Actions to create and approve pull requests".
   `gh api -X PUT R/actions/permissions/workflow -f default_workflow_permissions=read -F can_approve_pull_request_reviews=true`
2. **No force push or deletion of `main` and `release`:** Settings → Rules → Rulesets. Do not require status checks: the monthly pull request gets none and could never be merged.
   `echo '{"name":"branches","target":"branch","enforcement":"active","conditions":{"ref_name":{"include":["refs/heads/main","refs/heads/release"],"exclude":[]}},"rules":[{"type":"deletion"},{"type":"non_fast_forward"}]}' | gh api -X POST R/rulesets --input -`
3. **Release tags never move:** Rulesets → New tag ruleset.
   `echo '{"name":"tags","target":"tag","enforcement":"active","conditions":{"ref_name":{"include":["refs/tags/v*"],"exclude":[]}},"rules":[{"type":"deletion"},{"type":"update"}]}' | gh api -X POST R/rulesets --input -`
4. **Alerts about the crates:** Settings → Advanced Security → Dependabot alerts.
   `gh api -X PUT R/vulnerability-alerts`
5. **Private reports of security problems:** Settings → Advanced Security → Private vulnerability reporting.
   `gh api -X PUT R/private-vulnerability-reporting`
6. **A stranger's pull request runs nothing unasked:** Settings → Actions → General → "Require approval for all external contributors".
   `gh api -X PUT R/actions/permissions/fork-pr-contributor-approval -f approval_policy=all_external_contributors`

The website needs nothing more: its domain, HTTPS and "GitHub Actions" as the source are set.

## Notes between releases

Write what authors will notice under `## Next` in `CHANGELOG.md`, spelled exactly so. The monthly workflow turns what is new there since the last release into the section of the version, under the same headings (`**Fixed**` and such); without anything new, it lists the commit messages. Entries that are out may be deleted there at any time. `.github/release/downloads.md` stands below the notes of every release: which file, and the first start on a Mac and on Windows.

## Each month

On the 1st, the workflow "Monthly release pull request" opens a pull request from `monthly-release` (main plus a new version number) into `release`, when main has something new and its tests are green.

1. In the pull request, open `CHANGELOG.md` and put the new section into plain words: it becomes the release notes. Commit on `monthly-release`.
2. Merge it with a merge commit, not squashed or rebased: the next month knows what is out by where `main` and `release` last met, which only a merge commit moves. Your merge starts the release.
3. When the "Release" run is done, try the downloads from the website.

While that pull request is open, the workflow leaves it alone, so that your notes stay. The version number and the notes of earlier releases live on `release`; the next month's pull request brings them along. Where main and `release` changed the same lines, main wins.

## At any other time

1. Rename `## Next` in `CHANGELOG.md` to `## X.Y.Z`, raise `version` in `Cargo.toml`, run `cargo build` so that `Cargo.lock` follows, and commit to `next`.
2. When CI is green: `git push origin next:main`.
3. Rehearse if packages or workflows changed: Actions → Release → Run workflow on `main`. It builds and tests everything and prints what it would publish; the packages are at the bottom of the page of the run.
4. Merge `main` into `release`, for the first release with `git push origin main:release`. Always `main` first: GitHub may refuse a release whose workflows `main` does not have.

What `site/` says about new functions goes to `main` only right before the release that has them, because the website is published from there at once.

## When something fails

- **A machine of GitHub failed:** "Re-run failed jobs". Missing files are added; what is published stays.
- **A test failed:** before anything is published, repair it on `next`, then `main`, then `release`, with the same version. Once the release is public, missing files are built from the commit of its tag, so a repair of the code needs a new version.
- **"Publish" failed and left a draft:** run it again. A draft of the same commit is completed, one of older code is replaced.
- **"Publish" failed after the release was public**, and a file, its line in `SHA256SUMS`, the notes or "latest" is missing: "Re-run failed jobs" of that run. "Run workflow" does not repair it, as it skips systems whose files are there.
- **A system is missing for good:** the website keeps giving the release before. Release the next version, or tick "Set as the latest release" (then the website has no download for that system).
- **To try the scripts alone:** `.github/release/test.sh`, which CI runs too.

There is no `.rpm`, because rpm 6 (Fedora) refuses a package without a signature.

Nothing is signed yet (`TODO.md`). When that changes, change what says so: `.github/release/downloads.md`, `site/index.html`, `README.md`, `packaging/macos/Read me first.txt`.
