# Anton 3.0

## Overview

## Installation

### Prerequisites
- Python 3.10.14 or higher
- clingo 5.7.1 or higher [Clingo website](https://potassco.org/)
- clasp 3.3.10
- csound 6.18
- lilypond 2.24.4

### Running
1. run main_screen.py after downloading all prerequisites
2. set up saving paths using the option function

### Running from the terminal
`gringo`, `clasp`, `csound` and `lilypond` must be on your PATH.

Compose a duet with rhythm and make a PDF and a WAV file:
```bash
./programBuilder.pl --task=compose --style=duet --mode=major --rhythm --measures=2 --time-signature=4/4 --time=12,8 > program
gringo program | clasp --rand-freq=0.05 --seed=$RANDOM 1 > tunes
./parse.pl --fundamental=g --output=lilypond < tunes > tunes.ly && lilypond tunes.ly
./parse.pl --fundamental=g --output=csound --template=wind-quartet < tunes > tunes.csd && csound tunes.csd -o tunes.wav -W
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
./test.sh
```

Note: <br />
For running in terminal, please see README_anton for more information. <br />
For more example pieces for diagnose, please see folder example.
 
