# Playbook

Proven winning lines of Renju openings as JSON (`playbooks/`), their JSON Schema (`schema/`) and the program that checks them (`src/`). See `README.md`.

## Rules

- **This repository is public.** Name the engines that a file's `sources` need, and nothing about programs or plans that are not public.
- Do not edit `playbooks/*.json` by hand: they are generated. A playbook is merged only when `--proof` passes.
- The schema is written by hand. A change that breaks readers of the files is a new version: a new `schema/playbook-vN.schema.json`, and the old one stays.
- What a schema cannot say belongs in the check. The check depends on the rules and the mates of quintet only, never on an engine's values.
- Changes go through pull requests. Code comments, commit messages and descriptions are in English; commits follow Conventional Commits.

## Commands

```sh
cargo fmt --check
cargo clippy --release --all-targets -- -D warnings
cargo test --release
cargo run --release -- playbooks/*.json
cargo run --release -- --proof playbooks/D13-yusei.json   # minutes
```
