/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * MONITORING → CROSSOVER: an M404F FIR Filter (FIR-Filter.WBSps.ca, the room's correction) and three M418 Crossovers
 * (3 wide each): ten modules wide (DSP audit 2026-12-13, issues #127 "View crossover in GROUPS MONITORING" and #143
 * "Face in Monitor area"). The signal runs left to right (rack order): correct, then split.
 *
 * Why its own repo: every module its own repo, face and DSP together (user, 2026-12-13: "each deserves its own repo").
 */

import { InsertRack, type InsertFace } from '../../src/modules/insert-rack';
import { m404f, wireImport } from '../../FIR-Filter.WBSps.ca/web';
import { m418 } from './M418';

export { m418 } from './M418';

/** The CROSSOVER rack: M404F, then M418, M418.2, M418.3. */
export const CROSSOVER_FACES: InsertFace[] = [m404f('M404F'), ...[1, 2, 3].map((k) => m418(k === 1 ? 'M418' : `M418.${k}`))];

/** The CROSSOVER view. Why: src/app.ts mounts it on #crossoverStage. */
export class CrossoverView {
  constructor(private el: HTMLElement) {}

  /** Draws the rack and starts its loop. */
  build(): this {
    wireImport();
    new InsertRack(this.el, CROSSOVER_FACES, 'XOV').build();
    return this;
  }
}
