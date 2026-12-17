# Crossover.WBSps.ca

The **M418 Crossover** of the Ward-Beck XTM (MONITORING → CROSSOVER, three modules wide): one input (1 … 64
channels) split into 2 … 6 ways for a PA zone's loudspeakers, each way its own flow. Run by the
[Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap). From the DSP Modules Audit of
2026-12-13 (2026\|59), issue [XTM.WBSps.ca#127](https://github.com/WardBeckSystems/XTM.WBSps.ca/issues/127) (was XOV).

## How to use

Put it on the feed of a group of loudspeakers at its RECEIVER. Each way is a flow of its own: send WAY 1 to the low boxes,
the last way to the tweeters. Set the points from the data sheets of the boxes, then line the ways up with GAIN and DELAY.
With XOV out every way is silent, so that a tweeter never gets the full range.

## Controls

| Control | |
|---|---|
| curve | each way's response, +12 … −48 dB, white on clear glass |
| WAYS | 2 … 6 |
| ALIGN | LR (Linkwitz-Riley: the ways sum flat) · BW (Butterworth: −3 dB at the point) |
| SLOPE | 12 … 96 dB/oct (an LR's in steps of 12) |
| F1 … F5 | the crossover points, between the ways' columns, rising |
| GAIN | each way, −40 … +12 dB |
| DELAY | each way, 0 … 1000 ms (the DLY-1K's line; the wheel moves it 0.01 ms); its red screen: the delay in samples |
| INV | each way's polarity |
| IN (the key marked XOV) | out: every way silent (a full-range signal never reaches a tweeter) |

**Flows**: way k of the n-th M418 (M418, M418.2 …) is `wbs-xov-<n>-<k>`, labelled `<source>.Way<k>`. A PA zone takes
one as its source like any flow (PLACE.STAGE.WBSps.ca venues `zones.rs`: a source is any MXL flow).

## Reuse it

- **In a Rust program:** `M418` in the crate `wbs-crossover`: `new`, `set`, then `split` gives each way as its own planar
  block (`process` gives their sum). It stands alone, with no Tap. See
  [rust/examples/use_it.rs](rust/examples/use_it.rs).
- **As an insert:** the id `M418`, in the Tap. Its one-output form (`process`, WebAssembly) gives the sum of the ways.
- **In a page:** `m418(id)` gives the face for any `InsertRack`.

## How it works

**DSP** ([`rust/`](rust), crate `wbs-crossover`): the ways are a tree that sums to an all-pass. Way k is the high
passes of the points below it, the low pass of its own point, and the all-passes of the points above it:

```text
way 1   LP1 · AP2 · AP3 …        way k   HP1 … HP(k−1) · LPk · AP(k+1) …        way N   HP1 … HP(N−1)
```

An LR of order 2m sums as LP + (−1)^m HP (LR2 and LR6 invert the high way inside) and its all-pass is the Butterworth
all-pass of order m. The sections are the variable filter's
([Ward-Beck-Plugin-Core](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core) `filter-design` `proto.rs`, bilinear, one
warping per point, so the sum is exact in the digital domain too). Each way: gain and polarity, then a delay line to
the sample. Ward-Beck-Plugin-Core `inserts` lists it as `M418` with `Dsp::ways()` / `Dsp::split()`; the Tap's buckets
(`apps/racks/src/worker.rs`) write the ways. As a one-output insert (`process`) it gives the ways summed.

**Face** ([`web/M418.ts`](web/M418.ts), [`web/index.ts`](web/index.ts)): drawn and driven by the XTM's
`src/modules/insert-rack.ts` (`units: 3`). The CROSSOVER bucket (the XTM's `src/views/crossover-view.ts`): three M418, nine modules wide (the M404F FIR Filter
that stood first moved to PROCESSING → FILTERS on 2026-12-13).

Test procedure and link check: [TEST.md](TEST.md).

Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
