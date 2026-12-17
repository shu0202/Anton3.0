# Plan: longer pieces and a faster solver

The goal is a 16-bar duet with rhythm in less than 60 seconds, and then quartets.
Today, a 16-bar duet with rhythm is too large to start the search in 60 seconds.

## What we measured
All times are from one Mac with 10 CPU cores, gringo 5.7.1 and clasp 3.3.10, in C major and 4/4.
The same settings can take very different times, because each try uses a different random seed.
There are only 1 to 3 tries for each case, so small differences are not proof.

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

This form is not in the project yet. It replaces the two `error` rules in `rules/harmony.lp`:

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
| A | Smaller form of the two largest rules | Half the memory and prepare time. Measured | Small | Low |
| B | Use more CPU cores | 1.5 to 3 times faster on small pieces. Measured | Small | Low |
| C | Compose in phrases of 2 to 4 bars, then join them | Time grows in step with the length. Not tested | Medium | Medium: joins and dead ends |
| D | Make the rhythm first, then the notes | Two small searches, not one large search. Not tested | Medium | Medium: some rhythms can have no notes |
| E | Start again with a new seed after a short time | Fewer very slow tries, because the times differ much between seeds. Not tested | Small | Low |
| F | Smaller form of `noteOverlap` and the repetition rules | Up to 17% less size | Medium | Medium |
| G | Write the rhythm rules again, with a time grid | Faster for all pieces with rhythm. Not tested | Large | High: easy to change the music rules |
| H | Use clingo with multi-shot solving | Add one phrase at a time and keep what the solver learned. Not tested | Large | Medium: the app must use the clingo library |

Test each approach with 10 or more seeds, one test at a time, and compare the middle time and the number of tries that fail.

## Phases
### Phase 1: easy speed
Approaches A, B and E.
- Make a benchmark script with fixed pieces and 10 seeds.
- Put the smaller rules in `rules/harmony.lp`.
- Use more cores in the app, but leave some free for the user.
- **Done when:** all tests pass, and a 4-bar duet is at least 1.5 times faster in the middle time.

### Phase 2: test the phrase method
Approaches C and D, outside the app.
- Make a 16-bar duet from four phrases of 4 bars.
- Give the middle phrases different start and end rules, so that the music does not stop every 4 bars.
- Check the rules across each join, and the full piece with `explain.lp` (with a time limit, because this check can also be slow).
- When a phrase has no good next phrase, go back one phrase and try again.
- **Done when:** 9 of 10 tries make a correct 16-bar duet in less than 60 seconds.
- **Stop if:** more than half of the tries end in a dead end. Then test H.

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

## Questions to answer first
1. How long must a piece be: 16, 32 or 64 bars?
2. Is a wait of 60 seconds acceptable, if the first phrases show earlier?
3. Which is more important: long duets or quartets?
