# Playbook

Winning lines of [Renju](https://www.renju.net/rules/) openings, as JSON: for each opening that one side wins, the winner's move at every position, against every reply. They are for play without swaps or offered moves.

| File | Opening | Winner | Positions |
| --- | --- | --- | --- |
| [`D4-kagetsu.json`](playbooks/D4-kagetsu.json) | 花月 Kagetsu | Black | 1,129 |
| [`I7-hogetsu.json`](playbooks/I7-hogetsu.json) | 浦月 Hogetsu | Black | 896 |
| [`D13-yusei.json`](playbooks/D13-yusei.json) | 遊星 Yusei | White | 990 |
| [`I13-suisei.json`](playbooks/I13-suisei.json) | 彗星 Suisei | White | 851 |

## Format

[`schema/playbook-v1.schema.json`](schema/playbook-v1.schema.json) is the JSON Schema of the files, and describes each field.

```json
{"black":["H8","J6"],"white":["H9"],"move":"G8","longest":73,"size":724}
```

- **A position has the winner to move**, and `move` is the move that is proven to win.
- **A position is there once.** To look one up, try the eight ways of turning and mirroring the board; the order of the moves does not matter.
- **A reply that leads to no position of the file loses** to a mate by fours or threats (VCF or VCT). Files leave those mates out: a solver such as [quintet](https://github.com/renju-note/quintet) finds them.
- **`delays` are replies that only put off the loss**: a four after whose block the win goes on as if neither had been played. The positions after it are in the file, so that it has its answer, but `longest`, `size` and `estimate` leave it out.
- **`estimate` is not proven.** It says how hard the win is by an engine's values, and which other moves look good. A file may have none.

A change that breaks readers of the format gets a new version, with a schema of its own.

## Check

`playbook-check` is a Rust program that relies on nothing but the rules and quintet.

```sh
cargo run --release -- playbooks/*.json          # format, legality, delays and numbers: seconds
cargo run --release -- --proof playbooks/D13-yusei.json   # every reply loses: minutes
```

`--proof` asks quintet, after each winning move, which replies the winner's threat does not answer, and looks for a mate after each of those that lead to no position of the file. With `--all-replies` it looks for that mate after every such reply, which takes much longer. Pull requests run `--proof` on the playbooks they change.

An error in quintet itself would not be found this way.

## Making a playbook

The files are generated: do not edit them by hand. An engine, named in `sources`, chose the winner's moves. The program that writes the files is not in this repository, but any file that passes the check is welcome.

## License

The playbooks and their schema are in the public domain under [CC0 1.0](LICENSE). The program that checks them (`src/`) is under the [MIT License](LICENSE-MIT).
