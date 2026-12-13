/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The M418 Crossover's face (M418.ts). It stands in MONITORING → CROSSOVER after an M404F FIR Filter; the shell
 * assembles that rack (src/views/crossover-view.ts), since a module repository may not import another.
 *
 * Why its own repo: every module its own repo, face and DSP together (user, 2026-12-13: "each deserves its own repo").
 */

export { m418 } from './M418';
