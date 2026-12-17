# M418-Crossover.WBSps.ca

<!-- made:top -->
| Module | What it does | Live module | Archive document | Core code |
|---|---|---|---|---|
| **M418 Crossover** | ONE INPUT SPLIT INTO 2 TO 6 WAYS | [#crossover](https://xtm.wbsps.ca/#crossover) | new module | [wbs-crossover](https://github.com/WardBeckSystems/M418-Crossover.WBSps.ca/tree/main/rust/src) |
<!-- /made:top -->

The **M418 Crossover** of the Ward-Beck XTM (MONITORING → CROSSOVER, three modules wide): one input (1 … 64
channels) split into 2 … 6 ways for a PA zone's loudspeakers, each way its own flow. Run by the
[Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap). From the DSP Modules Audit of
2026-12-13 (2026\|59), issue [XTM.WBSps.ca#127](https://github.com/WardBeckSystems/XTM.WBSps.ca/issues/127) (was XOV).

## Front

<!-- made:front -->
<img src="docs/front.png" alt="The front of the M418 Crossover" height="560">
<!-- /made:front -->

## In its bucket

<!-- made:bucket -->
<img src="docs/bucket.png" alt="The whole bucket: CROSSOVER in the XTM" width="100%">
<!-- /made:bucket -->

## Its board

<!-- made:board -->
Hold the model number M418 for 0.6 s: the board opens.

<img src="docs/pcb.png" alt="The board: IN, GUIDE, CIRCUIT, SETTINGS, OUT" width="100%">
<!-- /made:board -->

## How to use

<!-- made:use -->
Open the XTM at [#crossover](https://xtm.wbsps.ca/#crossover). The [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap) must run on the same computer.

1. PUSH the bottom screw. PICK the source.
2. TURN WAYS to 2 for woofer and tweeter.
3. TURN F1 to the first crossover point.
4. TURN GAIN to balance the ways.
5. PUSH XOV until its lamp lights.
6. PICK .Way1 and .Way2 at the amplifier's inputs.
7. LISTEN: woofer and tweeter play their own band.
<!-- /made:use -->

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
| DELAY | each way, 0 … 1000 ms (the M423K's line; the wheel moves it 0.01 ms); its red screen: the delay in samples |
| INV | each way's polarity |
| IN (the key marked XOV) | out: every way silent (a full-range signal never reaches a tweeter) |

**Flows**: way k of the n-th M418 (M418, M418.2 …) is `wbs-xov-<n>-<k>`, labelled `<source>.Way<k>`. A PA zone takes
one as its source like any flow (PLACE.STAGE.WBSps.ca venues `zones.rs`: a source is any MXL flow).

## Ins and outs

<!-- made:io -->
| Module |  | Flow | Channels | Rate |
|---|---|---|---|---|
| M418 | in | any MXL flow (RECEIVER) | 1 … 64 | the rate of the flow |
| M418 | out | `wbs-rack-m418`, named `<source>.Equalized` | as the input | as the input |

Control by a protocol: each line of [Parameters](#parameters) has the same path in NMOS IS-12, NMOS IS-07 (a tally), Ember+ and SMPTE ST 2138. By RPC, `racks/m418/ways` is `GetRacksM418Ways` and `SetRacksM418Ways`.
<!-- /made:io -->

## API

<!-- made:api -->
The Tap answers on `http://localhost:8467`. A second copy has the id `M418.2`, and so on.

**`GET /api/racks`** gives each insert that runs: `{ "modules": […], "racks": { "<id>": { … } }, "max_channels": 64 }`. One entry of `racks`:

```json
{
  "id": "M418",
  "module": "M418",
  "on": true,
  "source": "wbs-flow-ref-tone",
  "source_label": "Ward-Beck POD-33 Precision Tone Flow (Float32 5.1)",
  "keyed": false,
  "key": "",
  "key_label": "",
  "key_dbfs": [],
  "key_db": 0,
  "channels": 6,
  "rate": 48000,
  "settings": {
    "insert": true,
    "ways": 2,
    "align": "lr",
    "slope": 24,
    "samples": [0, 0, "… 4 more"],
    "f1": 1200,
    "f2": 4000,
    "f3": 8000,
    "…": "24 more keys"
  },
  "…": "7 more keys",
  "in_dbfs": ["…"],
  "out_dbfs": ["…"]
}
```

**`POST /api/racks`** changes one module. The answer is its entry of `racks`.

```sh
curl -s localhost:8467/api/racks -d '{"id":"M418","source":"wbs-flow-ref-tone"}'   # the source
curl -s localhost:8467/api/racks -d '{"id":"M418","settings":{"ways":2}}'
curl -s localhost:8467/api/racks -d '{"id":"M418","on":false}'   # out: straight through
```
<!-- /made:api -->

## Parameters

<!-- made:params -->
| Path | Label | Kind | Range | Unit | Step |  |
|---|---|---|---|---|---|---|
| `racks/m418/on` | M418 · IN | bool | true, false | – | – | get, set |
| `racks/m418/insert` | M418 · INSERT | bool | true, false | – | – | get, set |
| `racks/m418/ways` | M418 · WAYS | number | 2 … 6 | – | – | get, set |
| `racks/m418/slope` | M418 · SLOPE | number | 12 … 96 | – | – | get, set |
| `racks/m418/f1` | M418 · F1 | number | 20 … 20000 | – | – | get, set |
| `racks/m418/f2` | M418 · F2 | number | 20 … 20000 | – | – | get, set |
| `racks/m418/f3` | M418 · F3 | number | 20 … 20000 | – | – | get, set |
| `racks/m418/f4` | M418 · F4 | number | 20 … 20000 | – | – | get, set |
| `racks/m418/f5` | M418 · F5 | number | 20 … 20000 | – | – | get, set |
| `racks/m418/g1` | M418 · G1 | number | −40 … 12 | – | – | get, set |
| `racks/m418/inv1` | M418 · INV1 | bool | true, false | – | – | get, set |
| `racks/m418/d1` | M418 · D1 | number | 0 … 1000 | – | – | get, set |
| `racks/m418/g2` | M418 · G2 | number | −40 … 12 | – | – | get, set |
| `racks/m418/inv2` | M418 · INV2 | bool | true, false | – | – | get, set |
| `racks/m418/d2` | M418 · D2 | number | 0 … 1000 | – | – | get, set |
| `racks/m418/g3` | M418 · G3 | number | −40 … 12 | – | – | get, set |
| `racks/m418/inv3` | M418 · INV3 | bool | true, false | – | – | get, set |
| `racks/m418/d3` | M418 · D3 | number | 0 … 1000 | – | – | get, set |
| `racks/m418/g4` | M418 · G4 | number | −40 … 12 | – | – | get, set |
| `racks/m418/inv4` | M418 · INV4 | bool | true, false | – | – | get, set |
| `racks/m418/d4` | M418 · D4 | number | 0 … 1000 | – | – | get, set |
| `racks/m418/g5` | M418 · G5 | number | −40 … 12 | – | – | get, set |
| `racks/m418/inv5` | M418 · INV5 | bool | true, false | – | – | get, set |
| `racks/m418/d5` | M418 · D5 | number | 0 … 1000 | – | – | get, set |
| `racks/m418/g6` | M418 · G6 | number | −40 … 12 | – | – | get, set |
| `racks/m418/inv6` | M418 · INV6 | bool | true, false | – | – | get, set |
| `racks/m418/d6` | M418 · D6 | number | 0 … 1000 | – | – | get, set |
| `racks/m418/pre_gain_db` | M418 · PRE GAIN | number | −20 … 40 | dB | 0.5 | get, set |
| `racks/m418/pre_drive` | M418 · PRE DRIVE | number | 0 … 100 | % | 1 | get, set |
| `racks/m418/out_drive` | M418 · OUT DRIVE | number | 0 … 100 | % | 1 | get, set |
| `racks/m418/out_db` | M418 · OUT | number | −20 … 20 | dB | 0.5 | get, set |

The same names, without `racks/<id>/`, are the keys of `settings` in `POST /api/racks` (`on` is beside them). A range that is not here is not stated by the registry; the DSP refuses a value that is out of its range and says why.

All of them, with their values now: `GET /api/params`.
<!-- /made:params -->

## Hooks and handles

<!-- made:hooks -->
### DSP and engine

Crate [`wbs-crossover`](https://github.com/WardBeckSystems/M418-Crossover.WBSps.ca/tree/main/rust/src). The code states no latency.

| Public item | What it does |
|---|---|
| `const WAYS_MAX: usize = 6` | The most ways. |
| `const MAX_MS: f64 = 1000.0` | The longest delay of a way, ms (the M423K's). |
| `struct Way` | The settings of one way: gain dB, polarity inverted, delay ms. |
| `struct M418` | The M418 Crossover. |
| `fn new() -> M418` (`M418`) | Makes a 2-way LR 24 dB/oct crossover at 1.2 kHz (the points above it ready for more ways), IN, every way at 0 dB, no delay. |
| `fn order(&self) -> usize` (`M418`) | Gives the order of each low and high pass. |
| `fn way_sections(&self, k: usize, rate: f64) -> Vec<Coef>` (`M418`) | Gives the sections of way `k` (0-based) at `rate`. |
| `fn way_gain(&self, k: usize) -> f64` (`M418`) | Gives the linear gain of way `k`: its gain, its polarity, and the tree's sign. |
| `fn way_response(&self, k: usize, hz: f64, rate: f64) -> (f64, f64)` (`M418`) | Gives the complex response of way `k` at `hz` (filters and gain; not the delay). |
| `fn samples(&self, k: usize) -> usize` (`M418`) | Gives the delay of way `k` in samples at the running rate. |
| `fn split(&mut self, rate: u32, input: &[&[f32]], outs: &mut Vec<Vec<Vec<f32>>>)` (`M418`) | Splits planar `input` into `outs` (one per way, each as many channels and frames; resized here), at `rate`. |
| `fn process(&mut self, rate: u32, chans: &mut [&mut [f32]])` (`M418`) | Runs as a one-output insert: the ways summed back (an all-pass of every point, with each way's gain, polarity and delay). |
| `fn settings(&self) -> Value` (`M418`) | Gives the settings: insert, ways, align (lr / bw), slope, f1 … f5 (Hz), g1 … g6 (dB), inv1 … inv6, d1 … d6 (ms), and `samples`, each way's delay in samples at … |
| `fn set(&mut self, c: &Map<String, Value>) -> Result<(), String>` (`M418`) | Changes controls; nothing changes when one is wrong (a point out of order too: F1 &lt; F2 &lt; … for the ways used). |
| `fn meters(&self) -> Value` (`M418`) | Gives the meters: `lamp` (IN), `order`, each way's delay in samples. |

Insert id: `M418`, in the list `MODULES` of [`wbs-inserts`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/inserts). Each one has the same hooks there (`Dsp`): `process`, `settings`, `set`, `meters`. Its meters: `lamp`, `order`, `samples`.

### Face

| Export | File | What it is |
|---|---|---|
| `m418(id)` | [web/M418.ts](web/M418.ts) | Makes an M418 face with id `id`. |

The bucket shell of the XTM (`src/modules/insert-rack.ts`) draws the panel and puts `data-ir-mod="<id>"` and `data-ir-key="<setting>"` on each control. The settings on this face: `ways`, `align`, `slope`, `g1`, `d1`, `inv1`, `f1`, `g2`, `d2`, `inv2`, `f2`, `g3`, `d3`, `inv3`, `f3`, `g4`, `d4`, `inv4`, `f4`, `g5`, `d5`, `inv5`, `f5`, `g6`, `d6`, `inv6`, `insert`.
<!-- /made:hooks -->

## Build with it

<!-- made:build -->
In `Cargo.toml`:

```toml
[dependencies]
wbs-crossover = { git = "https://github.com/WardBeckSystems/M418-Crossover.WBSps.ca" }
```

The example [rust/examples/use_it.rs](rust/examples/use_it.rs):

```rust
//! One channel into three ways, the third way 1.5 ms late. Run: `cargo run --example use_it`.
use serde_json::json;
use wbs_crossover::M418;

fn main() {
    let mut xov = M418::new();
    xov.set(json!({"ways": 3, "f1": 250.0, "f2": 2500.0, "d3": 1.5}).as_object().unwrap()).unwrap();
    let input = vec![0.1f32; 480];
    let mut ways = Vec::new(); // ways[way][channel][frame]
    xov.split(48000, &[&input], &mut ways);
    assert_eq!((ways.len(), ways[0].len(), ways[0][0].len()), (3, 1, 480));
    assert_eq!(xov.samples(2), 72);
}
```

Build and test:

```sh
cargo test --manifest-path rust/Cargo.toml
cargo run --manifest-path rust/Cargo.toml --example use_it

# the face, in the XTM
git clone --recurse-submodules https://github.com/WardBeckSystems/XTM.WBSps.ca && cd XTM.WBSps.ca
npm install && npx vite
```
<!-- /made:build -->

## Reuse it

<!-- made:reuse -->
- **As a crate**: `wbs-crossover` depends on no host. Add the Cargo line above to any Rust program.
- **As a face**: the XTM mounts this repo as `Crossover.WBSps.ca/`. The face imports the parts that it shares (the module shell, the dot screens) from the `src/` of the XTM, so it runs inside the XTM or a page with that folder. The XTM uses it so (`src/views/crossover-view.ts`):

  ```ts
  import { m418 } from '../../Crossover.WBSps.ca/web';
  ```
- **Licence**: Apache 2.0 ([LICENSE](LICENSE), [NOTICE](NOTICE)). Keep the notices. Ward-Beck Systems is a trademark; the licence does not cover the name.
<!-- /made:reuse -->

- **In a Rust program:** `M418` in the crate `wbs-crossover`: `new`, `set`, then `split` gives each way as its own planar
  block (`process` gives their sum). It stands alone, with no Tap. See
  [rust/examples/use_it.rs](rust/examples/use_it.rs).
- **As an insert:** the id `M418`, in the Tap. Its one-output form (`process`, WebAssembly) gives the sum of the ways.
- **In a page:** `m418(id)` gives the face for any `InsertRack`.

## Test

<!-- made:test -->
The tests and the procedure by hand: [TEST.md](TEST.md). From the XTM's folder:

```sh
node tools/module-test.mjs Crossover.WBSps.ca
```
<!-- /made:test -->

## How it works

**DSP** ([`rust/`](rust/Cargo.toml), crate `wbs-crossover`): the ways are a tree that sums to an all-pass. Way k is the high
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

## Licence

Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
