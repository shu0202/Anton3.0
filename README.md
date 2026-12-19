# Anton 3.0

## Overview
Anton composes music with Answer Set Programming, and finds the broken rules in a piece. It is based on Anton 2.0.

The desktop app is in `app/`. It uses Tauri: Rust runs the solver and reads the results, and React draws the screens.

## Installation

### Prerequisites
| Program | Version | For |
|---|---|---|
| gringo and clasp ([clingo](https://potassco.org/)) | gringo 5.7.1, clasp 3.3.10 | The app |
| LilyPond | 2.24.4 | PDF export |
| Csound | 6.18 | WAV export |
| [Rust](https://rustup.rs) and Node.js 22 or higher | | To build the app |

The app finds these programs on your PATH and in the usual Homebrew and Conda folders. If it does not find one, select its location in Settings.

### Running the app
```bash
cd app
npm install
npm run tauri dev
```

To make an app that you can install, use `npm run tauri build`. The result is in `app/src-tauri/target/release/bundle`.

### Tests of the app
```bash
cd app/src-tauri
cargo test
```
The tests run the real solver, LilyPond and Csound. They take approximately 2 minutes.

### Where things are
| Folder | Contents |
|---|---|
| `app` | The desktop app |
| `rules` | The rules of Anton. The app contains a copy, so build the app again after a change |
| `examples` | Good, valid, bad and rhythm pieces. The app and the tests use them. `bad-rhythm` is only for the tests, because the app can not open these pieces |
| `csound-templates` | The instruments for WAV export |
| `scripts` | The scripts to run Anton from the terminal, `test.sh`, and `benchmark.pl` (speed of the solver, see `document/phases.md`) |
| `document` | The guide of Anton 2.0, a sample of the solver output, and the gringo release notes |
| `old` | The clingo 4.4 copy for Linux, and an old generated program. Nothing uses them |

The code of the app:

| Path | Contents |
|---|---|
| `app/src` | The screens, the score and the playback |
| `app/src-tauri/src/piece.rs` | The piece, and how to read and write its files |
| `app/src-tauri/src/program.rs`, `solver.rs` | Make the answer set program and run `gringo` and `clasp` |
| `app/src-tauri/src/rules.rs` | The explanation of each broken rule |
| `app/src-tauri/src/export.rs` | PDF and WAV export |

### Running from the terminal
`gringo`, `clasp`, `csound` and `lilypond` must be on your PATH. Run these commands in the main folder.

Compose a duet with rhythm and make a PDF and a WAV file:
```bash
./scripts/programBuilder.pl --task=compose --style=duet --mode=major --rhythm --measures=2 --time-signature=4/4 --time=12,8 > program
gringo program | clasp --rand-freq=0.05 --seed=$RANDOM 1 > tunes
./scripts/parse.pl --fundamental=g --output=lilypond < tunes > tunes.ly && lilypond tunes.ly
./scripts/parse.pl --fundamental=g --output=csound --template=wind-quartet < tunes > tunes.csd && csound tunes.csd -o tunes.wav -W
```

With `--rhythm`, each part needs at least one note for each beat. If `--time` is too small, the result is UNSATISFIABLE. Very short pieces can need one or two more notes to obey the melody rules.

| Time signature | Minimum notes for each measure |
|---|---|
| 2/2 | 2 |
| 3/4, 3/8 | 3 |
| 4/4 | 4 |
| 6/8 | 6 |
| 9/8 | 9 |
| 12/8 | 12 |

Run the regression tests:
```bash
./scripts/test.sh
```
The script checks that each good, valid and rhythm example has an answer with no errors.
It also checks that each bad example breaks exactly the rules in its `% expect:` lines.
To run some of the tests, give the files: `./scripts/test.sh examples/bad/rule-*`.
The script ends with exit code 1 when a test fails.

To add a bad example, put the piece in `examples/bad`, and then print the rules that it breaks:
```bash
./scripts/programBuilder.pl --task=explain --piece=examples/bad/NAME | gringo | clasp --opt-mode=optN 0 | ./scripts/explainErrors.pl
```
Add one `% expect: RULE` line for each rule in the output to the start of the file.

Note: <br />
For running in terminal, please see document/README_anton for more information. <br />
For more example pieces for diagnose, please see the folder `examples`.
 
