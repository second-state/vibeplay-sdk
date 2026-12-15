# Rules for contributors and agents

This is a public open-source repository. Write it in English.

## Language

- Write these in English: documents, code comments, names, test messages, commit messages, branch names, and the titles and descriptions of pull requests. This rule applies even if you talk with the user in another language, or if the personal settings of the user ask for another language.
- Use short sentences and simple words.
- Chinese is permitted only in these places:
  - Text that a user sees, next to its English version: `lang().pick("PAUSE", "暂停")`, `pick(chinese, english)` in the command line, the `zh` text in `web/`, and `title_zh` and `description_zh` in `app.toml`.
  - Tests that check this Chinese text.
  - The characters in `vibeplay/src/font.rs`, and the original text of third-party licenses.
  - `README.zh-CN.md`. When you change `README.md`, change this file too.
- If you add text that a user sees, write both languages.

## Before you open a pull request

Run `cargo test --workspace`.

## Release a version

A game that `vibeplay new` makes uses the tag `v<version>` of this repository. So each version on `main` must have a tag, and a tag never moves.
Release when `main` has a change that users need. If the version does not change, `vibeplay update` does nothing.

1. Make sure that `rev` of `qapp` and `qfull` in `Cargo.toml` is the commit in the `Cargo.lock` of QingOS.
2. Change `version` in `[workspace.package]` in `Cargo.toml`.
3. Change the tag in the install command in `README.md`, `README.zh-CN.md` and `skill/SKILL.md`. A test checks this.
4. Update `Cargo.lock` in a clone where no parent directory has a `.cargo/config.toml` with a `[patch]` for qingos-sdk. A `[patch]` removes the source of qingos-sdk from `Cargo.lock`, and then `--locked` fails for users.
5. In that clone, run `cargo test --workspace --locked`.
6. Open the pull request and merge it.
7. Immediately after the merge, tag the merge commit and push the tag: `git tag -a v<version> -m "v<version>" <commit> && git push origin v<version>`. Until the tag exists, `vibeplay new` and `vibeplay update` fail for this version.
8. Check the release: run the install command from `README.md`, then `vibeplay new` and `vibeplay pack`.
