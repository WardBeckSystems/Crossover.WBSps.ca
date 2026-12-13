# Test: M418 Crossover

## Automated

DSP, in [`rust/`](rust): `cargo test --release`.

| Test | Holds |
|---|---|
| `lr4_two_way_sums_flat` | the issue's first known answer: an LR4 2-way at 1.2 kHz sums flat **± 0.1 dB** at every 1/24 octave 20 Hz … 20 kHz, at 44.1, 48 and 96 kHz; each way −6.02 dB at the point |
| `every_lr_tree_sums_flat` | every LR slope (12 … 96 dB/oct) with 2 … 6 ways sums flat ± 0.1 dB |
| `butterworth` | an odd Butterworth (18 dB/oct) 3-way sums flat ± 0.1 dB; an even one is −3.01 dB at its point |
| `delays_are_exact_to_the_sample` | the issue's second known answer: an impulse through 0, 1.5 and 7.3 ms at 48 kHz, in odd-sized blocks: each way silent before round(ms · 48) samples (72, 350) and then exactly the undelayed way, sample for sample |
| `gain_and_polarity` | −6 dB inverted is the plain way times −0.501 |
| `out_is_silent_and_process_is_the_sum` | IN off: every way silent; the one-output insert is the sum, flat |
| `settings_round_trip_and_are_checked` | saved settings load back the same; points out of order, an LR slope not a multiple of 12, a gain out of range, an unknown control: nothing changes |

The Tap: `cargo test -p wbs-racks`; with a dry-run Tap (`WBS_DRY_RUN=1 WBS_PORT=<spare>`), POST /api/racks
`{id: "M418", source: <flow>}` and see `wbs-xov-1-1`, `wbs-xov-1-2` in GET /api/racks/flows.

The insert, in [Ward-Beck-Plugin-Core](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core): `cargo test -p wbs-inserts`
(M418 listed, two ways) and the golden file `inserts/tests/golden/M418.json` (the ways summed).

Face, from the XTM ([XTM.WBSps.ca](https://github.com/WardBeckSystems/XTM.WBSps.ca)):

```sh
node tools/module-test.mjs Crossover.WBSps.ca
```

## By hand

Start the Audio Tap and open the XTM, MONITORING → CROSSOVER.

1. On an M418 pick the zone's feed on the RECEIVER (the screw below the module).
2. WAYS 3, ALIGN LR, SLOPE 24, F1 / F2 where the boxes cross: the curve shows the three ways.
3. In LOUDSPEAKERS (or the router) take `<source>.Way1` … `.Way3` to the boxes; set each way's GAIN, DELAY (its red
   screen: the samples), INV. IN off: every way silent.
