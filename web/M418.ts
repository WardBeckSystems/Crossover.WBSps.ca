/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The face of the M418 Crossover (DSP audit 2026-12-13, issue #127; was XOV), three modules wide: one input, 2 … 6
 * ways, each its own flow `wbs-xov-<n>-<way>`.
 *
 *   curve            each way's response (white ink on clear glass), 20 Hz … 20 kHz, +12 … −48 dB
 *   WAYS ALIGN SLOPE  2 … 6 ways; LR (sums flat) or BW; 12 … 96 dB/oct
 *   F1 … F5          the crossover points, between the ways' columns (only the ways' − 1 lit)
 *   per way          GAIN (−40 … +12 dB), DELAY (0 … 1000 ms; the wheel 0.01 ms), its delay in samples on the red
 *                    screen, INV (polarity); their values in each knob's title
 *   IN               the red key: out, every way silent (a full-range signal never reaches a tweeter)
 *
 * The DSP is this repo's rust/ (wbs-crossover), the insert "M418" in Ward-Beck-Plugin-Core/inserts; the Tap's racks
 * write its ways. Why a separate file: each module face has its own file. Used by: index.ts.
 */

import type { InsertFace, Panel, PanelItem, Setting } from '../../src/modules/insert-rack';
import { keyName } from '../../src/modules/insert-kit';
import { dotName } from '../../src/views/xtm/lib/dot-name';

/** Three module widths, mm. Why: six ways of three controls (WBS-NUMBERS: 1 wide unless needed). */
const W = 3 * 55.49;
/** The x of way k's column (1 … 6), mm. */
const col = (k: number) => 16 + (k - 1) * ((W - 30) / 5);

/** The controls of the ways and the points. Why: one column a way, a point between two columns. */
const ways: PanelItem[] = [1, 2, 3, 4, 5, 6].flatMap((k): PanelItem[] => {
  const x = col(k);
  const items: PanelItem[] = [
    { kind: 'text', at: [x, 110], s: `WAY ${k}`, size: 2.1 },
    { kind: 'knob', key: `g${k}`, label: `WAY ${k} GAIN`, at: [x, 99], d: 10, cap: 'red', min: -40, max: 12, step: 0.5, unit: 'dB', ticks: 5,
      scale: [], small: true },
    { kind: 'text', at: [x, 89.5], s: 'GAIN', size: 1.8 },
    { kind: 'knob', key: `d${k}`, label: `WAY ${k} DELAY`, at: [x, 79], d: 10, min: 0, max: 1000, step: 0.01, unit: 'ms', ticks: 5,
      scale: [], small: true },
    { kind: 'text', at: [x, 69.5], s: 'DELAY', size: 1.8 },
    { kind: 'html', key: `s${k}`, at: [x, 62.5], w: 24 },
    { kind: 'push', key: `inv${k}`, label: `WAY ${k} INV (polarity)`, at: [x, 52], d: 7, colour: 'white' },
    { kind: 'text', at: [x, 46], s: 'INV', size: 1.9 },
  ];
  if (k < 6) {
    const xm = (x + col(k + 1)) / 2;
    items.push(
      { kind: 'knob', key: `f${k}`, label: `F${k} (way ${k} | way ${k + 1})`, at: [xm, 128], d: 11, barrel: true, min: 20, max: 20000, log: true, unit: 'Hz', ticks: 4,
        scale: [[20, '20'], [200, '200'], [2000, '2k'], [20000, '20k']], small: true },
      { kind: 'text', at: [xm, 116.5], s: `F${k}`, size: 2.1 },
    );
  }
  return items;
});

/** The M418 panel. Why: the faces are data (src/modules/insert-face.ts). */
const PANEL: Panel = {
  w: W, top: 196, bottom: 20,
  items: [
    { kind: 'html', key: 'curve', at: [W / 2, 179], w: W - 14 },
    { kind: 'knob', key: 'ways', label: 'WAYS', at: [22, 153], d: 11, min: 2, max: 6, step: 1, ticks: 5, scale: [[2, '2'], [3, '3'], [4, '4'], [5, '5'], [6, '6']], small: true },
    { kind: 'text', at: [22, 140.5], s: 'WAYS', size: 2.1 },
    { kind: 'knob', key: 'align', label: 'ALIGN', values: ['lr', 'bw'], at: [52, 153], d: 11, min: 0, max: 1, step: 1, ticks: 2, arc: [-45, 45],
      fmt: (v) => (Math.round(v) ? 'BUTTERWORTH' : 'LINKWITZ-RILEY'), scale: [[0, 'LR'], [1, 'BW']], small: true },
    { kind: 'text', at: [52, 140.5], s: 'ALIGN', size: 2.1 },
    { kind: 'knob', key: 'slope', label: 'SLOPE', at: [82, 153], d: 11, min: 12, max: 96, step: 12, unit: 'dB/oct', ticks: 8,
      scale: [[12, '12'], [48, '48'], [96, '96']], small: true },
    { kind: 'text', at: [82, 140.5], s: 'dB/oct', size: 2.1 },
    ...ways,
    { kind: 'led', label: 'IN', at: [W - 30, 157], colour: 'red', meter: 'lamp' },
    { kind: 'wire', from: [W - 30, 157], to: [W - 30, 148] },
    { kind: 'push', key: 'insert', label: 'IN (out: every way silent)', at: [W - 30, 148], d: 9, colour: 'red' },
    // its short name letter over letter beside the key (user, 2026-12-13: every on key named as the M466's EQ / INS)
    keyName('XOV', [W - 30, 148]),
  ],
};

/** Gives a way's magnitude in dB at f (Hz): the high passes of the points below it, the low pass of its own. */
function wayDb(s: Record<string, Setting>, k: number, f: number): number {
  const n = Math.max(1, Math.round(+(s.slope ?? 24) / 6)), lr = s.align !== 'bw', ways = Math.round(+(s.ways ?? 2));
  const lp = (w: number) => (lr ? -20 * Math.log10(1 + w ** n) : -10 * Math.log10(1 + w ** (2 * n)));
  let db = +(s[`g${k}`] ?? 0);
  for (let j = 1; j < k; j++) db += lp(+(s[`f${j}`] ?? 1000) / f);
  if (k < ways) db += lp(f / +(s[`f${k}`] ?? 1000));
  return db;
}

/** Draws the ways' responses, +12 … −48 dB, 20 Hz … 20 kHz. Why: the split is read from its curves. */
function curveSvg(s: Record<string, Setting>): string {
  const Wd = 200, H = 40, N = 120;
  const x = (f: number) => (Math.log10(f / 20) / 3) * Wd;
  const y = (db: number) => ((12 - Math.max(-48, Math.min(12, db))) / 60) * H;
  const ways = Math.round(+(s.ways ?? 2));
  const lines = Array.from({ length: ways }, (_, i) => {
    let d = '';
    for (let j = 0; j <= N; j++) {
      const f = 20 * 1000 ** (j / N);
      d += `${j ? 'L' : 'M'}${x(f).toFixed(1)},${y(wayDb(s, i + 1, f)).toFixed(1)}`;
    }
    return `<path class="eqc-line" d="${d}"/>`;
  }).join('');
  const grid = [100, 1000, 10000].map((f) => `<line class="eqc-grid" x1="${x(f).toFixed(1)}" y1="0" x2="${x(f).toFixed(1)}" y2="${H}"/>`).join('');
  return `<svg class="eqc" viewBox="0 0 ${Wd} ${H}" preserveAspectRatio="none" aria-hidden="true">${grid}<line class="eqc-zero" x1="0" y1="${y(0)}" x2="${Wd}" y2="${y(0)}"/>${lines}</svg>`;
}

/** Makes an M418 face with id `id`. Why: the CROSSOVER rack (MONITORING) puts three. */
export function m418(id: string): InsertFace {
  return {
    id, label: 'CROSSOVER', groups: [], panel: PANEL, units: 3,
    html: (s: Record<string, Setting>) => {
      const samples = ((s as unknown as { samples?: number[] }).samples ?? []);
      const ways = Math.round(+(s.ways ?? 2));
      const out: Record<string, string> = { curve: `<div class="peq-curve xov-curve">${curveSvg(s)}</div>` };
      for (let k = 1; k <= 6; k++) {
        const on = k <= ways;
        out[`s${k}`] = `<div class="xov-smp${on ? '' : ' xov-off'}" title="way ${k}: ${on ? `${samples[k - 1] ?? 0} samples late` : 'not used'}">${dotName(on ? String(samples[k - 1] ?? 0) : '', 6, 'xov-dm')}</div>`;
      }
      return out;
    },
  };
}
