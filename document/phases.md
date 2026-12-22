# Plan: longer pieces and a faster solver

The goal is a 16-bar duet with rhythm in less than 60 seconds, and then quartets.
Today, a 16-bar duet with rhythm is too large to start the search in 60 seconds.

## What we measured
All times are from one Mac with 10 CPU cores, gringo 5.7.1 and clasp 3.3.10, in C major and 4/4.
The same settings can take very different times, because each try uses a different random seed.
There are only 1 to 3 tries for each case, so small differences are not proof.

### Regression tests (baseline)
The time for `./scripts/test.sh`, one test at a time, on an Apple M2 Pro with 10 cores.

| Date | Rules | Tests | Run 1 | Run 2 | Run 3 |
|---|---|---|---|---|---|
| 18 December 2026 | `eb81bda` | 77: good, valid and bad, no expected errors | 19.6 s | 19.1 s | 19.1 s |
| 19 December 2026 | `eb81bda` | 112: see below | 153.5 s | 157.3 s | 173.1 s |
| 19 December 2026 | phase 1: smaller rules in `harmony.lp` | 112 | 67.0 s | | |
| 22 December 2026 | the same rules | 125 | 71.3 s | 71.9 s | 71.8 s |

After the correction of "Highest note must be slow" there are 129 tests:

| Folder | Tests | Check |
|---|---|---|
| `good`, `valid` | 28 | `compose` has an answer with no errors |
| `rhythm` | 6 | `compose` has an answer with no errors |
| `bad` | 81 | `diagnose` finds errors, and `explain` finds exactly the rules in the `% expect:` lines |
| `bad-rhythm` | 14 | The same as `bad`. These pieces have a rhythm that does not match their bars, time signature or notes, so the app does not use them |

- Use the last row as the reference after each rule change: run `time ./scripts/test.sh` and compare with about 72 s.
  Run the tests 3 times when you add a row. The time for the 129 tests is not measured yet.
- A change of more than 20% (less than 57 s or more than 86 s) is a real change, not noise.
  In the second row, run 3 was 10% slower than the other runs with the same tests, so do not use one run alone.
- `test.sh` uses clasp with one thread. The app uses up to 8 threads, so the app is faster than these times.
- All tests must pass. A faster time with a failed test is not an improvement.
- Before phase 1, the pieces with rhythm used 70% of the time. The smaller rules in phase 1 made the full run 2.3 times faster.

### Rules that the tests cover
There are 62 error rules. Some rules have one copy in each style file, so the count is by rule and file.
Each rule is in at least one bad example. These rules do not have an example of their own:

| Rule | Always comes with | Why |
|---|---|---|
| Irregular meter | Mixed meter | "Mixed meter" has the same conditions without the last one, and it is on for all parts |
| Denormalised measure level | Measure layer has divisions that are not of the same length | Not proved: the solver found no piece with only this error, for 4 and 8 bars |
| Measure layer depth different in different Farey trees | Meter layer not consistant between Farey trees, or Too few measures | `measureDepth` is the same for all parts. The example has two `meterDepthConfig` facts for one part, so `compose` can not make it |

Corrected in `rules/rhythm.lp` on 22 December 2026:
- **Highest note must be slow:** `playsHeighestNote` used `lowestNote`, not `highestNote`, so Anton never reported
  a highest note on a short time step. Figure 9 of the paper (arXiv 1006.4948) has the same error, but its comment says
  "Lowest and highest notes must also be slower".
- 5 of the 8 quartets in `examples/rhythm` break the corrected rule and no other rule. They are now in `examples/bad`.
  `examples/rhythm` has 3 new correct pieces: a solo in 3/4, a duet in 6/8 and a trio in 4/4.
- The speed did not change (8 threads, 5 seeds, middle search time): duet with 4 bars 1.5 s, trio 3.5 s,
  quartet 6.7 s, duet with 8 bars 12.4 s.

Not corrected:
- **Meter layer depth different in different Farey trees:** the rule reports "Meter layer not consistant between Farey trees".
  The program never shows its own message. `rhythm-meter-depth-trees` is the example for this rule.

### Length
Search time in seconds. The limit was 60 seconds, and three tests ran at the same time.

| Piece | Problem size | Prepare (gringo) | Search (clasp), three tries |
|---|---|---|---|
| Solo, 128 notes, no rhythm | 35 MB | 1.6 | 2.0, 28.2, 19.5 |
| Duet, 128 notes, no rhythm | 60 MB | 2.8 | 5.5, 8.9, 5.9 |
| Quartet, 64 notes, no rhythm | 54 MB | 2.5 | 49.2, >60, 42.8 |
| Solo, 16 bars, rhythm | 237 MB | 11.0 | 28.6, 26.3, 22.5 |
| Duet, 4 bars, rhythm | 62 MB | 2.9 | 7.4, 6.9, 8.6 |
| Duet, 8 bars, rhythm | 347 MB | 14.5 | 58.2, >60, >60 |
| Duet, 16 bars, rhythm | | >60 | not started |
| Quartet, 4 bars, rhythm | 255 MB | 11.0 | 40.1, >60, >60 |
| Quartet, 8 bars, rhythm | | >60 | not started |

- Without rhythm, length is not a large problem for solos and duets.
- With rhythm, a duet with two times the bars makes a problem 5.6 times larger.

### Where the size comes from
For a 4-bar duet with rhythm, the rules make 1.9 million lines:

| Rule | Part of the size |
|---|---|
| Parts can not cross (`harmony.lp`) | 36% |
| Over maximum distance between parts (`harmony.lp`) | 23% |
| Which notes sound together, `noteOverlap` (`rhythm.lp`) | 10% |
| Repeated notes (`melody.lp`) | 7% |
| All other rules | 24% |

### A smaller form of the two largest rules
The rules compare each pair of notes. The smaller form uses "this note or higher" and "this note or lower".

| Piece | Size | Prepare | Search, now | Search, smaller form |
|---|---|---|---|---|
| Duet, 4 bars, rhythm | 62 → 32 MB | 2.8 → 1.7 | 6.2, 5.6, 10.3 | 7.2, 5.1, 5.3 |
| Duet, 8 bars, rhythm | 347 → 213 MB | 14.2 → 8.9 | 49.8, >60, >60 | >60, 53.0, 30.9 |
| Quartet, 4 bars, rhythm | 255 → 124 MB | 10.8 → 5.2 | 37.6, >60, >60 | >60, >60, 48.0 |
| Quartet, 32 notes, no rhythm | 25 → 17 MB | 1.6 → 0.8 | 10.6, 7.1, 6.7 | 8.2, 14.8, 4.7 |

Another test ran during some of the new 8-bar duet tries, so those times can be too high.

- The size and the prepare time decrease by 30% to 50%.
- The search time does not clearly decrease. **A smaller problem is not sufficient: the search itself is the limit.**
- The music rules did not change: all 77 tests pass, the number of broken rules is the same for all 49 bad examples,
  and the number of possible pieces is the same in 6 small cases.

This form is in `rules/harmony.lp` since phase 1. It replaced the two `error` rules there:

```prolog
error(P,T1,err_mdbp) :- part(P), part(P+1), noteAtLeast(P,T1,N+17), noteAtMost(P+1,T2,N), noteOverlap(P,T1,P+1,T2).
error(P,T1,err_pcc)  :- part(P), part(P+1), noteAtMost(P,T1,N), noteAtLeast(P+1,T2,N+1), noteOverlap(P,T1,P+1,T2).

noteAtLeast(P,T,N)   :- choosenNote(P,T,N), note(N).
noteAtLeast(P,T,N-1) :- noteAtLeast(P,T,N), note(N-1).
noteAtMost(P,T,N)    :- choosenNote(P,T,N), note(N).
noteAtMost(P,T,N+1)  :- noteAtMost(P,T,N), note(N+1).
```

### Solver settings
| Setting | Duet, 4 bars, rhythm |
|---|---|
| Now (1 core) | 5.8, 5.5, 7.9 |
| 8 cores (`-t 8`) | 4.0, 4.6, 4.3 |
| `crafty` | 4.9, 5.5, 5.0 |
| `jumpy` | 5.5, 5.2, 5.3 |
| `trendy` | 5.3, 6.2, 5.3 |
| `handy` | 5.1, 5.5, 5.6 |
| No random choices | 6.1, 6.5, 6.5 |
| `frumpy` | 10.5, 7.1, 12.6 |

- 8 cores are the best setting: about 1.5 times faster here, and 2 to 3 times faster for a quartet without rhythm.
- 8 cores did not help the 8-bar duet.
- No setting alone makes a quartet with 4 bars of rhythm reliable.

## Approaches to test
| # | Approach | Expected result | Effort | Risk |
|---|---|---|---|---|
| A | Smaller form of the two largest rules | Half the memory and prepare time, and a faster search for pieces with rhythm. Done in phase 1 | Small | Low |
| B | Use more CPU cores | 1.2 to 3.5 times faster, and no very slow seeds. Done in phase 1 | Small | Low |
| C | Compose in phrases of 2 to 4 bars, then join them | Time grows in step with the length. Not tested | Medium | Medium: joins and dead ends |
| D | Make the rhythm first, then the notes | Two small searches, not one large search. Not tested | Medium | Medium: some rhythms can have no notes |
| E | Start again with a new seed after a short time | Not used: a fixed time stops good searches of long pieces, and B already removes the slow seeds. Measured in phase 1 | Small | Low |
| F | Smaller form of `noteOverlap` and the repetition rules | Up to 17% less size | Medium | Medium |
| G | Write the rhythm rules again, with a time grid | Faster for all pieces with rhythm. Not tested | Large | High: easy to change the music rules |
| H | Use clingo with multi-shot solving | Add one phrase at a time and keep what the solver learned. Not tested | Large | Medium: the app must use the clingo library |
| I | Pipeline: solve the rhythm first, then give `noteOverlap` to the pitch solver as facts. The same idea as D, with the rules in two programs | The harmony rules become small: each note has only the 1 to 3 notes that sound with it. Not tested | Medium | Medium: some rhythms can have no correct notes |
| J | Pipeline with feedback: when the pitch solver fails, send the cause (an unsatisfiable core) back to the rhythm solver as a new rule | Fewer failed rhythms, and the method stays complete. Not tested | Medium | Medium: a core can be too large to be a useful rule |
| K | A rhythm solver made for scheduling (CP-SAT or clingo-dl) in place of the ASP rhythm rules | A faster rhythm step for long pieces. Not tested | Medium | Medium: two copies of the rhythm rules can become different |
| L | A clingo propagator for the timeline, in Rust, inside the app. Close to G and H | No ground `noteOverlap` table at all. Not tested | Large | High: complex code inside the search |

Test each approach with 10 or more seeds, one test at a time, and compare the middle time and the number of tries that fail.

## Split the rules between solvers
The two largest rules are large because rhythm and notes are chosen in one search.
Before the rhythm is known, each note can sound with many notes of the other part.
So gringo makes a copy of each harmony rule for each time pair that can overlap, and for each pair of notes.
The search is also slow, because a bad note choice is found only after the rhythm is set.

Harmony needs rhythm only through `noteOverlap`: which notes sound together.
This is a small link, so the rules can be split between solvers. Each solver then does the part that it is good at.

### Rule groups
| Group | Example rules | Type of problem | Possible solver |
|---|---|---|---|
| Rhythm and meter | Farey tree, durations, `timeToNode`, one note for each beat | Scheduling of intervals on a timeline | clingo with only the rhythm rules, CP-SAT or clingo-dl |
| Melody, one part | Leaps, steps, repeated notes, tritone, range (`melody.lp`) | A sequence: each note depends on the notes before it | clingo |
| Harmony, between parts | Parts can not cross, maximum distance, parallel fifths and octaves, dissonance (`harmony.lp`) | Pitch rules on notes that sound together | clingo, with `noteOverlap` as facts |
| Whole piece | Parts meet only once (`haveMet`), lowest and highest note, form | Counts and structure for the full piece | clingo, or code in the app |

### Test plan
Do this test outside the app, with clingo only, before any new solver.

1. **List the rules.** For each rule, write the group, and if it uses rhythm, pitch or both.
   - Find the rules that need rhythm and pitch together, for example a rule for strong beats.
     These rules go into the pitch program, with the strong beats as facts from the rhythm program.
   - Find the rules for the whole piece.
2. **Make two programs.**
   - `rhythm-only`: the rhythm and meter rules. Output: `timeToNode` and `noteOverlap` for each part.
   - `pitch-only`: the melody, harmony and whole-piece rules. Input: the output of `rhythm-only` as facts.
3. **Make a small script** that runs `rhythm-only`, then `pitch-only`.
   When `pitch-only` has no answer, run `rhythm-only` again with a new seed. Set a limit on the number of tries.
4. **Check each result** with the full program and `explain.lp`.
   The full program is the reference for the music rules. All 77 tests must pass.
5. **Measure** with the benchmark script from phase 1: 10 seeds, one test at a time.
   Record the size, the prepare time and the search time for each step, and the number of rhythm tries.

| Piece | Now (one program) | Split: size | Split: time | Rhythm tries |
|---|---|---|---|---|
| Duet, 4 bars, rhythm | 62 MB, about 7 s | | | |
| Duet, 8 bars, rhythm | 347 MB, about 58 s or more | | | |
| Duet, 16 bars, rhythm | more than 60 s to prepare | | | |
| Quartet, 4 bars, rhythm | 255 MB, about 40 s or more | | | |

- **Done when:** the split gives the same errors as the full program for all tests,
  and an 8-bar duet is at least 2 times faster in the middle time.
- **Then:** add approach J if more than 3 of 10 tries need a new rhythm.
  Test approach K only if the rhythm step is more than half of the total time.
- **Stop if:** most rhythms have no correct notes, even with approach J.
  Then rhythm and pitch are too closely linked for a split, and approach G or H is a better choice.

Keep one full ASP program for **Diagnose**. It checks a fixed piece, so it stays fast with all the rules.

## Phases
### Phase 1: easy speed
Approaches A, B and E.
- Make a benchmark script with fixed pieces and 10 seeds.
- Put the smaller rules in `rules/harmony.lp`.
- Use more cores in the app, but leave some free for the user.
- **Done when:** all tests pass, and a 4-bar duet is at least 1.5 times faster in the middle time.

#### Results of phase 1 (19 December 2026)
Measured with `./scripts/benchmark.pl`: 10 seeds, one run at a time, a search limit of 60 seconds,
on an Apple M2 Pro with 10 cores. The app settings: `--rand-freq=0.05`, a seed and one answer.
Use `./scripts/benchmark.pl --list` to see the pieces.

Middle search time in seconds, with the slowest seed in brackets. Size and prepare time are for the program of each piece.

| Piece | Size MB, before → A | Prepare, before → A | Before | A: smaller rules | A + B: 8 threads | A + E: restart after 10 s | A + B + E |
|---|---|---|---|---|---|---|---|
| Duet, 4 bars | 47 → 24 | 2.1 → 1.2 | 2.7 (3.5) | 1.8 (2.1) | **1.5 (1.6)** | 1.6 (1.9) | 1.4 (1.7) |
| Quartet, 32 notes, no rhythm | 25 → 17 | 1.1 → 0.8 | 6.3 (43.0) | 8.7 (49.8) | **2.5 (3.2)** | 4.3 (24.5) | 2.2 (3.4) |
| Quartet, 4 bars | 179 → 92 | 7.1 → 4.0 | 11.9 (13.6) | 8.2 (10.6) | **7.0 (7.5)** | 8.2 (9.2) | 6.2 (6.5) |
| Duet, 8 bars | 253 → 158 | 9.7 → 6.6 | 16.6 (20.7) | 11.8 (16.1) | **12.6 (15.7)** | 6 of 10 at the limit | 10 of 10 at the limit |

- A 4-bar duet is 1.8 times faster (search 2.7 → 1.5 s, prepare and search 4.8 → 2.7 s). Phase 1 is done.
- A: the smaller rules halve the size and the prepare time. The search is faster for the pieces with rhythm.
- B: 8 threads remove the very slow seeds. For a quartet without rhythm, the slowest seed is 3.2 s, not 50 s.
- E is not used. A search of an 8-bar duet takes 11 to 16 s, so a restart after 10 s stops a good search
  and starts again from the beginning. With B, restarts give almost no gain for the other pieces.
- The app now uses all cores but two, at most 8 (`threads()` in `app/src-tauri/src/solver.rs`).
- These times are faster than the times in "What we measured", because those tests ran three at the same time.
  Use the "Before" column as the reference, not the older tables.
- The duet with 8 bars is still at 12.6 s with 8 threads. The search, not the size, is the limit. This is the subject of phase 2.

#### Check with more types of pieces (19 December 2026)
`./scripts/benchmark.pl --all` adds 7 pieces: solo, trio, minor, 3/4, 6/8, and long pieces without rhythm.
Middle search time in seconds, with the slowest of 10 seeds in brackets:

| Piece | Before phase 1, 1 thread | New rules, 1 thread | New rules, 8 threads (app) | Old rules, 8 threads |
|---|---|---|---|---|
| Duet, 4 bars, minor | 4.2 (5.7) | 3.0 (3.9) | 1.8 (2.0) | |
| Duet, 4 bars, 3/4 | 1.7 (1.9) | 1.1 (1.4) | 0.9 (1.0) | |
| Duet, 2 bars, 6/8 | 1.6 (1.8) | 1.1 (1.3) | 0.9 (0.9) | |
| Trio, 4 bars | 6.3 (6.9) | 3.8 (4.2) | 3.7 (4.2) | |
| Solo, 8 bars | 1.9 (2.1) | 2.2 (2.5) | 1.6 (1.8) | |
| Solo, 64 notes, no rhythm | 3.1 (4.2) | 3.0 (4.0) | 0.8 (1.0) | |
| Duet, 64 notes, no rhythm | 2.5 (3.2) | 3.3 (52.8) | 2.0 (3.0) | 2.1 (2.7) |
| Quartet, 32 notes, no rhythm | 6.3 (43.0) | 8.7 (49.8) | 2.5 (3.2) | 2.4 (2.9) |

- With the app settings, all 11 pieces are as fast as before phase 1 or faster.
- The smaller rules make all pieces with rhythm and two or more parts faster, also in minor, 3/4 and 6/8.
- A solo does not use the harmony rules. The difference for the 8-bar solo shows the noise: about 15%.
- **Known limit:** with one thread, the smaller rules make some seeds of long pieces without rhythm much slower
  (3 of 10 seeds of the 64-note duet took 21 to 53 s, not more than 3.2 s before).
  With 8 threads, the old and the new rules are equal for these pieces.
  The app uses one thread on a computer with 2 or 3 cores, so this can occur there.
  We decided to keep the smaller rules for all pieces. If this becomes a problem, use the smaller rules only for
  pieces with rhythm: without rhythm, only notes at the same time sound together, so the old rules are already small.

### Phase 2: test the phrase method
Approaches C and D, outside the app.
- Make a 16-bar duet from four phrases of 4 bars.
- Give the middle phrases different start and end rules, so that the music does not stop every 4 bars.
- Check the rules across each join, and the full piece with `explain.lp` (with a time limit, because this check can also be slow).
- When a phrase has no good next phrase, go back one phrase and try again.
- **Done when:** 9 of 10 tries make a correct 16-bar duet in less than 60 seconds.
- **Stop if:** more than half of the tries end in a dead end. Then test H.
- Test approach I (the split) as the test of approach D. Use the test plan in "Split the rules between solvers".
- The split and the phrases can work together: split the rules inside each phrase.

### Phase 3: longer pieces in the app
- Increase the limits: 64 notes and 8 bars today.
- Show each phrase when it is ready, and keep it if the user selects Stop.
- Check that the score, PDF, WAV and Diagnose work with 16 and 32 bars.

### Phase 4: musical form
- Let the user select a form, for example A-A-B-A.
- Use a phrase again, with or without a small change.
- Today the rules have no themes or sections, so a long piece can sound aimless.

### Phase 5: quartets
Do this only if quartets with rhythm are still too slow after phase 2.
- Approaches F, then G or H.

### Phase 6: song form and layers
The goal is a song of about 3 minutes, for example a pop song with 5 to 8 parts.
At 120 beats per minute in 4/4, this is about 90 bars.
One search for all parts and all bars is not possible: the harmony rules compare each pair of parts
(1 pair for a duet, 6 for a quartet, 28 for 8 parts), and the problem grows quickly with the length.

A song repeats a small number of sections, for example:
Intro, Verse, Pre-chorus, Chorus, Verse, Pre-chorus, Chorus, Bridge, Chorus, Outro.
Each section is 4 to 8 bars, so new music is only about 16 to 32 bars. The other bars are copies, or copies with a small change.

Make the song one layer at a time. Each layer is a small search, and the layers before it are fixed facts.
Each new part is checked against the chords and the melody only, not against all other parts.

| Step | Layer | Uses | Method |
|---|---|---|---|
| 1 | Form and chord progression | Nothing | Small ASP program, or select from a list |
| 2 | Drums | Form | Templates for each style, not a search |
| 3 | Bass | Chords, kick drum | Small ASP search for each section |
| 4 | Lead melody | Chords, rhythm grid | ASP search for each phrase, as in phase 2 |
| 5 | Second melody or harmony part | Melody, chords | ASP search for each phrase |
| 6 | Arrangement: which parts play in each section | Form | Code in the app |

The rules today are for classical counterpoint. Some of them are wrong for pop music:

| Rule today | In pop music |
|---|---|
| No parallel fifths or octaves | Power chords and doubled lines are normal |
| Parts can not cross | Pads and leads cross often |
| Same interval at most 3 times | Riffs repeat the same interval many times |
| No repeated notes in a window | Hooks repeat notes on purpose |
| Maximum distance of 16 semitones between parts | Bass and lead are often 2 to 3 octaves apart |

- Make a new pop rule set, selected with `--style`. Keep the classical rules as they are.
  Examples of pop rules: chord tones on strong beats, a melody range that a singer can sing,
  the bass on the root note when the chord changes.
- Use Diagnose with the pop rules, so that the app can explain why a melody does not work in this style.
- Show each section in the app when it is ready, as in phase 3.
- Rules can make correct music that is still not interesting.
  If necessary, make many candidates for each section and select the best one with a simple score.
- Sound design, production and vocals are not part of this phase.

Do this phase only after phases 2 and 4. It needs the phrase method and the form.

- **Done when:** the app makes a song of 3 minutes with at least 4 layers in less than 2 minutes,
  and Diagnose with the pop rules finds no errors.
- **Stop if:** one layer often has no correct answer for the layers before it.
  Then add feedback between the layers, as in approach J.

## Questions to answer first
1. How long must a piece be: 16, 32 or 64 bars?
2. Is a wait of 60 seconds acceptable, if the first phrases show earlier?
3. Which is more important: long duets or quartets?
4. Which rules need rhythm and pitch at the same time?
5. Must the split method be complete, or is "try a new rhythm" sufficient?
6. Is a second solver library (for example OR-Tools for CP-SAT) acceptable in the app?
7. Is pop music a goal for the project, or only classical styles?
8. Which layers are most important first: chords, bass, melody or drums?
