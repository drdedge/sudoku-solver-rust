// The coach's own solver: bitmask propagation, and a human-style trace ("explain") that
// produces the hint texts. Levels: naked singles, hidden singles, locked candidates, then
// subsets, fish, wings, chains. Plain JavaScript, no DOM; types are in engine.d.ts.
//
// The texts name the highlights, which style.css must keep: "shaded blue" (.unit),
// "ringed" (.why), "shaded orange" (.spot), "outlined in orange" (.target) and pencil
// notes "in grey" (.notes.ghost). test/coach.test.ts checks every hint against them.
export const SudokuEngine = (() => {
  const ALL = 0x1ff;
  const POP = new Uint8Array(512), LOW = new Int8Array(512);
  for (let m = 1; m < 512; m++) { POP[m] = POP[m >> 1] + (m & 1); LOW[m] = (m & 1) ? 0 : LOW[m >> 1] + 1; }
  const UNITS = [];
  for (let i = 0; i < 9; i++) {
    const r = [], c = [], b = [];
    for (let j = 0; j < 9; j++) {
      r.push(i * 9 + j); c.push(j * 9 + i);
      b.push((Math.floor(i / 3) * 3 + Math.floor(j / 3)) * 9 + (i % 3) * 3 + (j % 3));
    }
    UNITS.push(r, c, b);
  }
  const UNIT = new Uint8Array(UNITS.flat());
  const PEERS = new Uint8Array(81 * 20);
  for (let c = 0; c < 81; c++) {
    const s = new Set();
    for (const u of UNITS) if (u.includes(c)) for (const p of u) if (p !== c) s.add(p);
    PEERS.set([...s], c * 20);
  }
  // 54 box/line intersections: I(3) | rest of box(6) | rest of line(6)
  const LOCK = [];
  for (let b = 0; b < 9; b++) {
    const box = UNITS[b * 3 + 2];
    const br = Math.floor(b / 3) * 3, bc = (b % 3) * 3;
    for (let k = 0; k < 3; k++) {
      for (const isRow of [true, false]) {
        const line = isRow ? UNITS[(br + k) * 3] : UNITS[(bc + k) * 3 + 1];
        const I = line.filter(x => box.includes(x));
        LOCK.push(...I, ...box.filter(x => !I.includes(x)), ...line.filter(x => !I.includes(x)));
      }
    }
  }
  const LK = new Uint8Array(LOCK);

  const MAXD = 82;
  const G = new Uint16Array(81 * MAXD), P = new Uint8Array(81 * MAXD);
  const Q = new Uint8Array(81 * 4);
  let stats;

  // Assign + naked-single propagation on grid at offset o. Returns false on contradiction.
  function assign(o, c, bit, qs) {
    if (!(G[o + c] & bit)) return false;
    G[o + c] = bit; let qh = 0, qt = 0; Q[qt++] = c;
    return drain(o, qh, qt);
  }
  function drain(o, qh, qt) {
    while (qh < qt) {
      const c = Q[qh++];
      if (P[o + c]) continue;
      P[o + c] = 1;
      const b = G[o + c], pb = c * 20;
      for (let k = 0; k < 20; k++) {
        const p = o + PEERS[pb + k], m = G[p];
        if (m & b) {
          const n = m & ~b;
          if (!n) return false;
          G[p] = n;
          if (!(n & (n - 1))) Q[qt++] = p - o;
        }
      }
      if (qt > 300) { // compact queue
        Q.copyWithin(0, qh, qt); qt -= qh; qh = 0;
      }
    }
    return true;
  }
  function hidden(o) { // returns -1 contradiction, else number of placements
    let placed = 0;
    for (let u = 0; u < 27; u++) {
      const ub = u * 9;
      let once = 0, twice = 0, solved = 0;
      for (let k = 0; k < 9; k++) {
        const m = G[o + UNIT[ub + k]];
        twice |= once & m; once |= m;
        if (!(m & (m - 1))) solved |= m;
      }
      if (once !== ALL) return -1;
      let h = once & ~twice & ~solved;
      while (h) {
        const bit = h & -h; h ^= bit;
        for (let k = 0; k < 9; k++) {
          const c = UNIT[ub + k];
          if (G[o + c] & bit) {
            if (!assign(o, c, bit)) return -1;
            placed++; break;
          }
        }
      }
    }
    return placed;
  }
  function locked(o) { // returns -1 contradiction, else number of eliminations
    let elim = 0, qt = 0;
    for (let i = 0; i < 54; i++) {
      const b = i * 15;
      const mI = G[o + LK[b]] | G[o + LK[b + 1]] | G[o + LK[b + 2]];
      let mB = 0, mL = 0;
      for (let k = 3; k < 9; k++) mB |= G[o + LK[b + k]];
      for (let k = 9; k < 15; k++) mL |= G[o + LK[b + k]];
      const point = mI & ~mB, claim = mI & ~mL;
      if (point & mL) for (let k = 9; k < 15; k++) {
        const c = LK[b + k], m = G[o + c];
        if (m & point) { const n = m & ~point; if (!n) return -1; G[o + c] = n; elim++; if (!(n & (n - 1))) Q[qt++] = c; }
      }
      if (claim & mB) for (let k = 3; k < 9; k++) {
        const c = LK[b + k], m = G[o + c];
        if (m & claim) { const n = m & ~claim; if (!n) return -1; G[o + c] = n; elim++; if (!(n & (n - 1))) Q[qt++] = c; }
      }
      if (qt) { if (!drain(o, 0, qt)) return -1; qt = 0; }
    }
    return elim;
  }
  function propagate(o, level) {
    for (;;) {
      if (level >= 2) { const h = hidden(o); if (h < 0) return false; if (h) continue; }
      if (level >= 3) { const e = locked(o); if (e < 0) return false; if (e) continue; }
      return true;
    }
  }
  // Solve. puzzle: string of 81 chars (1-9, anything else blank). Returns {solution, count, guesses}
  function solve(puzzle, opts = {}) {
    const level = opts.level ?? 3, limit = opts.limit ?? 2, lockDepth = opts.lockDepth ?? 3, tie = opts.tie ?? 0;
    stats = { guesses: 0, nodes: 0 };
    G.fill(ALL, 0, 81); P.fill(0, 0, 81);
    for (let c = 0; c < 81; c++) {
      const ch = puzzle.charCodeAt(c) - 49;
      if (ch >= 0 && ch < 9) if (!assign(0, c, 1 << ch)) return { solution: null, count: 0, ...stats };
    }
    let count = 0, solution = null;
    function search(d) {
      const o = d * 81;
      stats.nodes++;
      if (!propagate(o, d <= lockDepth ? level : Math.min(level, 2))) return;
      let best = -1, bc = 10;
      for (let c = 0; c < 81; c++) {
        const n = POP[G[o + c]];
        if (n > 1 && n < bc) { bc = n; best = c; if (n === 2 && !tie) break; }
      }
      if (best < 0) {
        count++;
        if (!solution) { let s = ''; for (let c = 0; c < 81; c++) s += LOW[G[o + c]] + 1; solution = s; }
        return;
      }
      let m = G[o + best];
      const n = o + 81;
      while (m && count < limit) {
        const bit = m & -m; m ^= bit;
        stats.guesses++;
        G.copyWithin(n, o, o + 81); P.copyWithin(n, o, o + 81);
        if (assign(n, best, bit)) search(d + 1);
      }
    }
    search(0);
    return { solution, count, ...stats };
  }
  // ---- Plain-English place names (for older, non-technical solvers) ----
  const ORD = ['first', 'second', 'third', 'fourth', 'fifth', 'sixth', 'seventh', 'eighth', 'ninth'];
  const BOXN = ['top-left', 'top-middle', 'top-right', 'middle-left', 'middle', 'middle-right', 'bottom-left', 'bottom-middle', 'bottom-right'];
  const IN_BOX = ['top-left', 'top-middle', 'top-right', 'middle-left', 'centre', 'middle-right', 'bottom-left', 'bottom-middle', 'bottom-right'];
  const rowOf = i => Math.floor(i / 9), colOf = i => i % 9, boxOf = i => Math.floor(i / 27) * 3 + Math.floor(i % 9 / 3);
  const rowName = r => r === 0 ? 'the top row' : r === 8 ? 'the bottom row' : `the ${ORD[r]} row down`;
  const colName = c => c === 0 ? 'the left-hand column' : c === 8 ? 'the right-hand column' : `the ${ORD[c]} column from the left`;
  const boxName = b => `the ${BOXN[b]} box`;
  const fromLeft = c => c === 0 ? 'at the far left' : c === 8 ? 'at the far right' : `${ORD[c]} from the left`;
  const ref = i => `(row ${rowOf(i) + 1}, column ${colOf(i) + 1})`;
  const squareName = i => `${rowName(rowOf(i))}, ${fromLeft(colOf(i))}`;
  const inBoxName = i => IN_BOX[(rowOf(i) % 3) * 3 + colOf(i) % 3];
  const areaName = (kind, n) => kind === 'row' ? rowName(n) : kind === 'column' ? colName(n) : boxName(n);
  const areaOf = (kind, i) => kind === 'row' ? rowOf(i) : kind === 'column' ? colOf(i) : boxOf(i);
  const unitCells = (kind, n) => [...UNITS[n * 3 + ['row', 'column', 'box'].indexOf(kind)]];
  const andList = a => a.length <= 1 ? a.join('') : a.slice(0, -1).join(', ') + ' and ' + a[a.length - 1];
  // Several lines of one kind, said compactly: "the second and third rows down", "the top and bottom rows".
  const linesName = (kind, idx) => {
    if (kind === 'box') return andList(idx.map(boxName));
    const ends = kind === 'row' ? ['top', 'bottom'] : ['left-hand', 'right-hand'];
    const tail = kind === 'row' ? 'rows down' : 'columns from the left';
    const inner = idx.filter(i => i > 0 && i < 8), edge = idx.filter(i => i === 0 || i === 8);
    if (!inner.length) return `the ${andList(edge.map(i => ends[i ? 1 : 0]))} ${kind}s`;
    if (!edge.length) return `the ${andList(inner.map(i => ORD[i]))} ${tail}`;
    return andList(idx.map(i => areaName(kind, i)));
  };
  const aN = d => (d === 8 ? 'an ' : 'a ') + d;
  const cap = s => s[0].toUpperCase() + s.slice(1);
  const NUMW = ['no', 'one', 'two', 'three', 'four', 'five', 'six', 'seven', 'eight', 'nine'];
  const HS_ORDER = [...Array(27).keys()].sort((a, b) => ((a % 3 === 2 ? 0 : 1) - (b % 3 === 2 ? 0 : 1)) || a - b);
  const words = { rowName, colName, boxName, squareName, ref, fromLeft, inBoxName, areaName, andList, cap };

  // Human-style trace for explanation: returns steps until stuck or solved.
  // Each step keeps the original fields {cell, digit, tech, why} and adds:
  //   ev    structured evidence (which placed numbers block what, and how)
  //   focus {area, why, target, spots, ruled} cell lists for highlighting
  //   text  {title, nudge[], look[], answer[], name, lesson[]} in plain UK English
  //   needs indexes of earlier (no-placement) steps this one relies on
  function explain(puzzle, opts = {}) {
    const solution = opts.solution || null;
    const g = new Uint16Array(81).fill(ALL), steps = [];
    const given = [];
    for (let c = 0; c < 81; c++) { const ch = puzzle.charCodeAt(c) - 49; if (ch >= 0 && ch < 9) given.push([c, 1 << ch]); }
    const val = new Uint16Array(81);
    const ruledBy = new Int16Array(81 * 9).fill(-1); // which earlier step ruled digit d out of square c
    const place = (c, bit) => { val[c] = bit; g[c] = bit; for (let k = 0; k < 20; k++) g[PEERS[c * 20 + k]] &= ~bit; };
    for (const [c, b] of given) place(c, b);
    const uname = u => ['Row', 'Column', 'Box'][u % 3] + ' ' + (Math.floor(u / 3) + 1);
    const KINDS = ['row', 'column', 'box'];
    const digitAt = c => val[c] ? LOW[val[c]] + 1 : 0;
    // Where is digit d already placed?
    const placedCells = d => { const out = []; for (let c = 0; c < 81; c++) if (val[c] === 1 << (d - 1)) out.push(c); return out; };
    // How a placed d at b stops d going into the squares of area (kind,n): via its row, column or box.
    function viaFor(kind, n, b) {
      if (kind === 'box') return boxOf(b) !== n && unitCells('box', n).some(c => rowOf(c) === rowOf(b)) ? 'row' : 'column';
      const line = unitCells(kind, n);
      if (line.some(c => boxOf(c) === boxOf(b))) return 'box';
      return kind === 'row' ? 'column' : 'row';
    }
    const sameVia = (via, a, b) => via === 'row' ? rowOf(a) === rowOf(b) : via === 'column' ? colOf(a) === colOf(b) : boxOf(a) === boxOf(b);
    // Explain why d cannot go in each of `squares` (all inside area kind/n), using the fewest placed d's.
    function cover(kind, n, squares, d) {
      const left = new Set(squares), groups = [], others = [];
      const cands = placedCells(d).filter(b => areaOf(kind, b) !== n).map(b => {
        const via = viaFor(kind, n, b); return { cell: b, via, hits: squares.filter(s => sameVia(via, s, b)) };
      }).filter(x => x.hits.length);
      for (;;) {
        let best = null, bn = 0;
        for (const x of cands) { const k = x.hits.filter(s => left.has(s)).length; if (k > bn) { bn = k; best = x; } }
        if (!best) break;
        const covers = best.hits.filter(s => left.has(s));
        covers.forEach(s => { left.delete(s); others.push({ cell: s, by: best.cell, via: best.via }); });
        groups.push({ cell: best.cell, digit: d, via: best.via, covers });
      }
      for (const s of left) {
        const st = ruledBy[s * 9 + d - 1];
        if (st < 0) throw new Error(`explain: no reason found for ${d} at ${s}`);
        others.push({ cell: s, earlier: st });
      }
      return { groups, others };
    }
    const filledIn = cells => cells.filter(c => val[c]).map(c => ({ cell: c, filled: digitAt(c) }));
    const filledRest = (filled, groups, skip = []) => filled.filter(f => !skip.includes(f.cell) && !groups.some(gp => sameVia(gp.via, f.cell, gp.cell)));

    // ---- text builders ----
    function blockerSentences(kind, n, groups, d) {
      const out = [], here = 'this ' + kind;
      for (const via of ['row', 'column', 'box']) {
        const gs = groups.filter(x => x.via === via).sort((a, b) => areaOf(via, a.cell) - areaOf(via, b.cell)); if (!gs.length) continue;
        const names = gs.map(x => areaName(via, areaOf(via, x.cell))), many = linesName(via, gs.map(x => areaOf(via, x.cell)));
        const what = via === 'box' ? 'box' : via;
        const plural = what === 'box' ? 'boxes' : what + 's';
        out.push(gs.length === 1
          ? `There's already ${aN(d)} in ${names[0]}. So ${here}'s ${d} can't be in that ${what}.`
          : gs.length === 2
            ? `There are already ${d}s in ${many}. So ${here}'s ${d} can't be in those ${plural}.`
            : `The ${d}s ringed sit in ${NUMW[gs.length]} different ${plural}. So ${here}'s ${d} can't be in any of those ${plural}.`);
      }
      return out;
    }
    function earlierSentence(cells, d, kindHere) {
      if (!cells.length) return '';
      return cells.length === 1
        ? `Earlier we worked out that the ${d} can't go in ${squareName(cells[0])}.`
        : `Earlier we worked out that the ${d} can't go in ${NUMW[cells.length]} of the other squares in this ${kindHere}.`;
    }

    function nakedStep(c, d) {
      const blockers = [];
      let fullHouse = null;
      for (let u = 0; u < 3; u++) { // full house: a row, column or box with one gap
        const kind = KINDS[u], n = areaOf(kind, c), cs = unitCells(kind, n);
        if (cs.filter(x => !val[x]).length === 1) { fullHouse = { kind, index: n }; break; }
      }
      const order = fullHouse ? [fullHouse.kind, ...KINDS.filter(k => k !== fullHouse.kind)] : KINDS;
      for (let e = 1; e <= 9; e++) {
        if (e === d) continue;
        let hit = null;
        for (const kind of order) {
          const b = unitCells(kind, areaOf(kind, c)).find(x => x !== c && digitAt(x) === e);
          if (b !== undefined) { hit = { digit: e, cell: b, via: kind }; break; }
        }
        if (!hit) { const st = ruledBy[c * 9 + e - 1]; if (st < 0) throw new Error('explain: naked single without reason'); hit = { digit: e, earlier: st }; }
        blockers.push(hit);
      }
      const ev = { type: fullHouse ? 'full house' : 'naked single', cell: c, digit: d, fullHouse, blockers };
      const by = k => blockers.filter(x => x.via === k).map(x => x.digit).sort((a, b) => a - b);
      const early = blockers.filter(x => x.earlier !== undefined).map(x => x.digit);
      const sq = squareName(c), box = boxName(boxOf(c));
      let text;
      if (fullHouse) {
        const U = areaName(fullHouse.kind, fullHouse.index);
        text = {
          title: `The ${d} goes in ${sq}`,
          nudge: ['Have a look for a row, column or box with only one gap left.', 'Which number is it missing?'],
          look: [`Look at ${U}, shaded blue.`, 'It has just one empty square left. Which number from 1 to 9 is not there yet?'],
          answer: [
            `Look at ${U}. It has only one empty square left. It's in ${sq} ${ref(c)}.`,
            `It already has ${andList(by(fullHouse.kind).map(String))}.`,
            `The only number missing is ${d}. So the ${d} goes there.`],
          name: `Puzzle fans call this a 'full house'.`,
          lesson: [
            'Look for a row, column or box with just one gap.',
            'Count from 1 to 9 and find the number that is not there.',
            'That number fills the gap.',
            'These are the easiest moves, so it is worth checking for them first.'],
        };
      } else {
        const ans = [`Look at the empty square in ${sq} ${ref(c)}.`];
        if (by('row').length) ans.push(`Along its row you can see ${andList(by('row').map(String))}.`);
        if (by('column').length) ans.push(`Down its column you can see ${andList(by('column').map(String))}.`);
        let boxLine = by('box').length ? `Its 3×3 box ${ans.length > 1 ? 'also has' : 'has'} ${andList(by('box').map(String))}.` : '';
        if (early.length) boxLine += (boxLine ? ' ' : '') + `Earlier we worked out it can't be ${andList(early.map(String))}.`;
        if (boxLine) ans.push(boxLine);
        ans.push(`That's eight numbers it can't be. Only the ${d} is left, so the ${d} goes there.`);
        const look = [`Look at the square outlined in orange: ${sq}.`,
          'The numbers ringed are in the same row, column or box.',
          'Which number from 1 to 9 is not among them?'];
        if (early.length) look.push(`Remember, we found earlier that it can't be ${andList(early.map(String))}.`);
        text = {
          title: `The ${d} goes in ${sq}`,
          nudge: [`Have a look at ${box}.`, 'One of its empty squares has room for only one number.'],
          look, answer: ans,
          name: `Puzzle fans call this a 'naked single'.`,
          lesson: [
            'Pick an empty square that has lots of numbers around it.',
            'Look along its row, down its column and around its 3×3 box.',
            'Cross off each number you see.',
            'If only one number is left, it goes in that square.'],
        };
      }
      const focus = {
        area: fullHouse ? unitCells(fullHouse.kind, fullHouse.index) : [],
        why: blockers.filter(x => x.cell !== undefined).map(x => x.cell), target: [c], spots: [], ruled: [],
      };
      const needs = [...new Set(early.length ? blockers.filter(x => x.earlier !== undefined).map(x => x.earlier) : [])];
      return { cell: c, digit: d, tech: 'Naked single', why: 'only candidate left in this cell', ev, focus, text, needs };
    }

    function hiddenStep(u, c, d) {
      const kind = KINDS[u % 3], n = Math.floor(u / 3), cs = unitCells(kind, n);
      const empty = cs.filter(x => !val[x] && x !== c);
      const { groups, others } = cover(kind, n, empty, d);
      const filled = filledIn(cs);
      const ev = { type: 'hidden single', cell: c, digit: d, unit: { kind, index: n, cells: cs }, others: [...others, ...filled], groups };
      const U = areaName(kind, n), early = others.filter(x => x.earlier !== undefined);
      const ans = [`Look at ${U}. It still needs ${aN(d)}. Where could it go?`];
      const bl = blockerSentences(kind, n, groups, d);
      if (bl.length) ans.push(...bl.slice(0, 2), ...(bl.length > 2 ? [bl.slice(2).join(' ')] : []));
      if (early.length) ans.push(earlierSentence(early.map(x => x.cell), d, kind));
      ans.push((filledRest(filled, groups).length
        ? `Of the squares that are left, only one is empty.`
        : `That leaves just one square for the ${d}.`) + ` It's in ${squareName(c)} ${ref(c)}. So the ${d} goes there.`);
      while (ans.length > 5) ans.splice(ans.length - 2, 2, ans[ans.length - 2] + ' ' + ans[ans.length - 1]);
      const text = {
        title: `The ${d} goes in ${squareName(c)}`,
        nudge: [`Have a look at the number ${d}.`, `There's one ${kind} where it fits in only one place.`],
        look: [`Look at ${U}, shaded blue. Where in it could ${aN(d)} go?`,
          ...(groups.length > 1 ? [`The ${d}s ringed are the ones that matter.`, 'See which squares each one rules out.']
            : groups.length ? [`The ${d} ringed is the one that matters.`, 'See which squares it rules out.']
            : [early.length ? `Remember the squares we ruled out for the ${d} earlier.` : 'Count its empty squares.'])],
        answer: ans,
        name: `Puzzle fans call this a 'hidden single'.`,
        lesson: [
          'Pick one number, say 7, and a box that has no 7 yet.',
          'Find the 7s in the rows and columns that run through that box.',
          'Each one rules out a whole line of squares in the box.',
          'If only one square is left, the 7 goes there.',
          'Try this with each number from 1 to 9. It finds most moves in an easy puzzle.'],
      };
      const focus = { area: cs, why: groups.map(x => x.cell), target: [c], spots: [], ruled: [] };
      return { cell: c, digit: d, tech: 'Hidden single', why: `only place for ${d} in ${uname(u)}`, ev, focus, text, needs: [...new Set(early.map(x => x.earlier))] };
    }

    function lockedStep(i, d, pointing, ruled) {
      const b = i * 15, I = [LK[b], LK[b + 1], LK[b + 2]];
      const box = boxOf(I[0]);
      const lineKind = rowOf(I[0]) === rowOf(I[1]) ? 'row' : 'column';
      const line = areaOf(lineKind, I[0]);
      const bit = 1 << (d - 1);
      const srcKind = pointing ? 'box' : lineKind, srcN = pointing ? box : line;
      const src = unitCells(srcKind, srcN);
      const spots = I.filter(x => !val[x] && (g[x] & bit));
      const empty = src.filter(x => !val[x] && !spots.includes(x));
      const { groups, others } = cover(srcKind, srcN, empty, d);
      const filled = filledIn(src);
      const B = boxName(box), L = areaName(lineKind, line), S = areaName(srcKind, srcN);
      const ev = { type: pointing ? 'pointing' : 'box-line', digit: d, box, line: { kind: lineKind, index: line }, source: { kind: srcKind, index: srcN }, spots, affected: ruled, others: [...others, ...filled], groups };
      const early = others.filter(x => x.earlier !== undefined);
      const bl = blockerSentences(srcKind, srcN, groups, d);
      const why = [...bl, ...(early.length ? [earlierSentence(early.map(x => x.cell), d, srcKind)] : [])];
      const nSp = NUMW[spots.length], allIn = spots.length === 2 ? 'both are' : 'all are';
      const restFull = filledRest(filled, groups, spots).length > 0;
      const sqs = ruled.length > 1 ? 'squares' : 'square';
      const ruledSq = ruled.length > 3 ? `${NUMW[ruled.length]} squares`
        : pointing ? (lineKind === 'row' ? `the ${sqs} ${andList(ruled.map(x => ORD[colOf(x)]))} from the left` : `the ${sqs} ${andList(ruled.map(x => ORD[rowOf(x)]))} from the top`)
        : `the ${andList(ruled.map(inBoxName))} ${sqs} of that box`;
      const leaves = restFull
        ? `Of the squares that are left, only ${nSp} are empty. ${spots.length === 2 ? 'They are both' : 'They are all'} ${pointing ? 'in ' + L : 'inside ' + B}.`
        : `That leaves only ${nSp} squares, and ${allIn} ${pointing ? 'in ' + L : 'inside ' + B}.`;
      const pencil = `You can't place a number yet. Pencil a small note if it helps. Then press Hint again to see where this leads.`;
      const answer = pointing ? [
        `Look at ${B}. Where could ${aN(d)} go in it?`,
        why.join(' ') || `Most of the box is already filled in.`,
        leaves + ` So ${L}'s ${d} must be one of those ${nSp} squares.`,
        `That means no other square in ${L} can be ${aN(d)}. So rule out ${aN(d)} in ${ruledSq}, outlined in orange.`,
        pencil,
      ] : [
        `Look at ${L}. Where could ${aN(d)} go in it?`,
        why.join(' ') || `Most of the ${lineKind} is already filled in.`,
        leaves + ` So this ${lineKind}'s ${d} will also be the ${d} for ${B}.`,
        `That means the ${d} can't go anywhere else in that box. So rule out ${aN(d)} in ${ruledSq}, outlined in orange.`,
        pencil,
      ];
      const text = {
        title: pointing ? `In ${B}, the ${d} must sit in ${L}` : `In ${L}, the ${d} must sit in ${B}`,
        nudge: [`Have a look at the number ${d} in ${S}.`, `You can't place it yet, but it tells you something useful.`],
        look: [`Look at ${S}, shaded blue. Where could ${aN(d)} go in it?`,
          ...(groups.length > 1 ? [`The ${d}s ringed rule out some squares.`]
            : groups.length ? [`The ${d} ringed rules out some squares.`]
            : early.length ? [`Remember the squares we ruled out for the ${d} earlier.`] : []),
          pointing ? 'Do the squares that are left all sit in one straight line?' : 'Are the squares that are left all in the same box?'],
        answer: answer.map(s => s.replace(/  +/g, ' ').trim()),
        name: pointing ? `Puzzle fans call this 'pointing'.` : `Puzzle fans call this a 'box-line reduction'.`,
        lesson: pointing ? [
          'Pick a number, say 4, and a box that still needs one.',
          'Find every square in the box where a 4 could go.',
          "Do they all sit in one row? Then the row's 4 has to be inside this box.",
          'So no other square in that row can be a 4.',
          'The same works for columns. Small pencil notes make it easier to see.'] : [
          'Pick a number, say 4, and a row that still needs one.',
          'Find every square in the row where a 4 could go.',
          "Are they all inside one box? Then the box's 4 has to be in this row.",
          'So no other square in that box can be a 4.',
          'The same works for columns. Small pencil notes make it easier to see.'],
      };
      const focus = { area: src, why: groups.map(x => x.cell), target: [], spots, ruled };
      const legacyWhy = `removed ${d} — confined to a box/line intersection`;
      return { cell: I[0], digit: 0, tech: (pointing ? 'Pointing' : 'Claiming') + ' (locked candidates)', why: legacyWhy, ev, focus, text, needs: [...new Set(early.map(x => x.earlier))] };
    }

    // ======== Advanced techniques: used only when no single or locked step is left ========
    // Each finder returns true if it pushed one step (eliminations applied, ruledBy stamped).
    const digs = m => { const a = []; for (let d = 0; d < 9; d++) if (m >> d & 1) a.push(d + 1); return a; };
    const orList = a => a.length <= 1 ? a.join('') : a.slice(0, -1).join(', ') + ' or ' + a[a.length - 1];
    const sees = (a, b) => a !== b && (rowOf(a) === rowOf(b) || colOf(a) === colOf(b) || boxOf(a) === boxOf(b));
    const UNI = [...Array(27).keys()].map(u => ({ u, kind: KINDS[u % 3], n: Math.floor(u / 3), cells: [...UNITS[u]] }));
    const uName = U => areaName(U.kind, U.n);
    const empties = cs => cs.filter(c => !val[c]);
    const canBe = c => `${squareName(c)} can only be ${orList(digs(g[c]))}`;
    function combos(arr, k, start = 0, pre = [], out = []) {
      if (pre.length === k) { out.push(pre.slice()); return out; }
      for (let i = start; i < arr.length; i++) { pre.push(arr[i]); combos(arr, k, i + 1, pre, out); pre.pop(); }
      return out;
    }
    // Earlier steps this step's candidate picture depends on: missing digits not explained by a placed peer.
    function needsOf(cells, onlyDigits) {
      const out = new Set();
      for (const c of cells) for (let d = 1; d <= 9; d++) {
        if (val[c] || (g[c] >> (d - 1) & 1)) continue;
        if (onlyDigits && !onlyDigits.includes(d)) continue;
        let byPeer = false; for (let k = 0; k < 20; k++) if (val[PEERS[c * 20 + k]] === 1 << (d - 1)) { byPeer = true; break; }
        if (!byPeer && ruledBy[c * 9 + d - 1] >= 0) out.add(ruledBy[c * 9 + d - 1]);
      }
      return [...out];
    }
    const notesOf = cells => cells.filter(c => !val[c]).map(c => [c, g[c]]);
    const ruledText = (elims) => {
      const cells = [...new Set(elims.map(e => e[0]))];
      const byCell = cells.map(c => `${orList(digs(elims.filter(e => e[0] === c).reduce((m, e) => m | e[1], 0)))} from ${squareName(c)}`);
      return cells.length <= 3 ? `So rule out ${andList(byCell)}.` : `So rule those numbers out of the ${NUMW[cells.length] || cells.length} squares outlined in orange.`;
    };
    const PENCIL = 'For this one, it helps to pencil the possible numbers into the empty squares. I have shown them in grey.';
    function pushElim(o) {
      const elims = o.elims.filter(([c, m]) => !val[c] && (g[c] & m)).map(([c, m]) => [c, g[c] & m]);
      if (!elims.length) return false;
      const ruled = [...new Set(elims.map(e => e[0]))];
      const step = {
        cell: (o.spots && o.spots[0]) ?? ruled[0], digit: 0, tech: o.tech, why: o.tech,
        ev: { type: o.type, key: o.type + '|' + o.keyBits, digit: o.digit || 0, elims, pattern: o.spots },
        focus: { area: o.area || [], why: o.why || [], target: [], spots: o.spots || [], ruled, notes: notesOf([...new Set([...(o.spots || []), ...ruled, ...(o.noteCells || [])])]) },
        text: { title: o.title, nudge: o.nudge, look: [PENCIL, ...o.look], answer: [...o.answer, ruledText(elims), `You can't place a number yet, but this clears the way. Press Hint again to see where it leads.`], name: o.name, lesson: o.lesson },
        needs: o.needs || [],
      };
      for (const [c, m] of elims) { g[c] &= ~m; for (const d of digs(m)) ruledBy[c * 9 + d - 1] = steps.length; }
      steps.push(step);
      return true;
    }

    // --- naked pairs / triples / quads
    function nakedSubset(k) {
      const NAME = ['', '', 'pair', 'triple', 'quad'][k];
      for (const U of UNI) {
        const es = empties(U.cells), small = es.filter(c => POP[g[c]] >= 2 && POP[g[c]] <= k);
        if (es.length <= k) continue;
        for (const set of combos(small, k)) {
          const m = set.reduce((a, c) => a | g[c], 0);
          if (POP[m] !== k) continue;
          const rest = es.filter(c => !set.includes(c) && (g[c] & m));
          if (!rest.length) continue;
          const ds = digs(m), W = uName(U);
          if (pushElim({
            type: 'naked ' + NAME, keyBits: U.u + ':' + m, tech: `Naked ${NAME}`, spots: set, area: U.cells, elims: rest.map(c => [c, m]),
            title: `In ${W}, ${k === 2 ? 'two' : NUMW[k]} squares share ${andList(ds.map(String))}`,
            nudge: [`Have a look at ${W}.`, `${cap(NUMW[k])} of its squares can only hold the same ${NUMW[k]} numbers.`],
            look: [`Look at ${W}, shaded blue.`, `Find ${NUMW[k]} squares whose pencil notes use only the same ${NUMW[k]} numbers.`],
            answer: [...set.map(c => cap(canBe(c)) + '.'),
              `Between them, these ${NUMW[k]} squares must take the ${andList(ds.map(String))}. There's no room for those numbers anywhere else in ${W}.`],
            name: `Puzzle fans call this a 'naked ${NAME}'.`,
            lesson: [`Pencil in the possible numbers for a row, column or box.`, k === 2 ? 'Look for two squares that both say the same two numbers, like "3 7" and "3 7".' : `Look for ${NUMW[k]} squares that only use the same ${NUMW[k]} numbers between them.`,
              'Those squares will use up those numbers.', 'So you can cross those numbers off every other square in that row, column or box.'],
            needs: needsOf(set),
          })) return true;
        }
      }
      return false;
    }
    // --- hidden pairs / triples / quads
    function hiddenSubset(k) {
      const NAME = ['', '', 'pair', 'triple', 'quad'][k];
      for (const U of UNI) {
        const es = empties(U.cells);
        if (es.length <= k) continue;
        const free = []; for (let d = 1; d <= 9; d++) { const b = 1 << (d - 1); if (U.cells.some(c => val[c] === b)) continue; const pos = es.filter(c => g[c] & b); if (pos.length >= 2 && pos.length <= k) free.push([d, pos]); }
        for (const set of combos(free, k)) {
          const cells = [...new Set(set.flatMap(x => x[1]))];
          if (cells.length !== k) continue;
          const m = set.reduce((a, x) => a | 1 << (x[0] - 1), 0);
          const elims = cells.filter(c => g[c] & ~m).map(c => [c, g[c] & ~m]);
          if (!elims.length) continue;
          const ds = set.map(x => x[0]), W = uName(U);
          if (pushElim({
            type: 'hidden ' + NAME, keyBits: U.u + ':' + m, tech: `Hidden ${NAME}`, spots: cells, area: U.cells, elims,
            title: `In ${W}, the ${andList(ds.map(String))} have only ${NUMW[k]} homes`,
            nudge: [`Have a look at ${W}.`, `${cap(andList(ds.map(n => 'the ' + n)))} can only go in the same ${NUMW[k]} squares.`],
            look: [`Look at ${W}, shaded blue.`, `Where could the ${andList(ds.map(String))} go? Count the spots for each.`],
            answer: [`In ${W}, ${andList(ds.map(String))} can only go in ${NUMW[k]} squares, the ones shaded orange. Every other square in it is already ruled out for those numbers.`,
              `So those ${NUMW[k]} squares are reserved for ${andList(ds.map(String))}. Nothing else can go in them.`],
            name: `Puzzle fans call this a 'hidden ${NAME}'.`,
            lesson: ['Pick a row, column or box with several gaps.', 'For each missing number, count the squares where it could go.',
              `If ${NUMW[k]} numbers can only go in the same ${NUMW[k]} squares, those squares are taken.`, 'Cross every other number off those squares.'],
            needs: needsOf(U.cells.filter(c => !cells.includes(c)), ds),
          })) return true;
        }
      }
      return false;
    }
    // --- X-Wing (2), Swordfish (3), Jellyfish (4)
    function fish(n) {
      const NAME = ['', '', 'X-Wing', 'Swordfish', 'Jellyfish'][n];
      for (let d = 1; d <= 9; d++) {
        const b = 1 << (d - 1);
        for (const [baseK, coverK] of [['row', 'column'], ['column', 'row']]) {
          const bases = [];
          for (let i = 0; i < 9; i++) {
            const cs = unitCells(baseK, i);
            if (cs.some(c => val[c] === b)) continue;
            const pos = cs.filter(c => !val[c] && (g[c] & b));
            if (pos.length >= 2 && pos.length <= n) bases.push([i, pos]);
          }
          for (const set of combos(bases, n)) {
            const covers = [...new Set(set.flatMap(x => x[1].map(c => areaOf(coverK, c))))].sort((a, b2) => a - b2);
            if (covers.length !== n) continue;
            const baseIdx = set.map(x => x[0]);
            const elims = covers.flatMap(ci => unitCells(coverK, ci)).filter(c => !baseIdx.includes(areaOf(baseK, c)) && !val[c] && (g[c] & b)).map(c => [c, b]);
            if (!elims.length) continue;
            const spots = set.flatMap(x => x[1]), BL = linesName(baseK, baseIdx), CL = linesName(coverK, covers);
            if (pushElim({
              type: NAME, digit: d, keyBits: d + baseK + baseIdx.join(''), tech: NAME, spots, area: baseIdx.flatMap(i => unitCells(baseK, i)), elims,
              title: `The ${d}s in ${BL} lock ${CL}`,
              nudge: [`Have a look at the number ${d}.`, `In ${NUMW[n]} ${baseK}s, it has very few places to go, and they line up.`],
              look: [`Look at ${BL}, shaded blue.`, `Where can ${aN(d)} go in each of them? Do those spots line up in ${NUMW[n]} ${coverK}s?`],
              answer: [`In ${BL}, the ${d} can only go in the squares shaded orange.`,
                `Those spots all sit in ${CL}. Each of these ${baseK}s needs its own ${d}, so the ${NUMW[n]} ${d}s will fill ${CL}, one in each.`,
                `That means no other square in ${CL} can be ${aN(d)}.`],
              name: `Puzzle fans call this ${NAME === 'X-Wing' ? 'an' : 'a'} '${NAME}'.`,
              lesson: [`Pick one number and pencil in where it can go.`, `Find ${NUMW[n]} ${baseK}s where it can only go in ${n === 2 ? 'two' : 'a few'} places.`,
                `If all those places sit in the same ${NUMW[n]} ${coverK}s, those ${coverK}s get their ${d} from these ${baseK}s.`, `So cross that number off the rest of those ${coverK}s.`],
              needs: needsOf(baseIdx.flatMap(i => unitCells(baseK, i)), [d]),
            })) return true;
          }
        }
      }
      return false;
    }
    // --- XY-Wing
    function xyWing() {
      const bi = []; for (let c = 0; c < 81; c++) if (!val[c] && POP[g[c]] === 2) bi.push(c);
      for (const p of bi) {
        const [a, bb] = digs(g[p]);
        const wings = bi.filter(q => sees(p, q) && POP[g[q] & g[p]] === 1);
        for (const q1 of wings) for (const q2 of wings) {
          if (q1 >= q2) continue;
          const s1 = g[q1] & g[p], s2 = g[q2] & g[p];
          if (s1 === s2) continue;
          const z = g[q1] & ~g[p]; if (z !== (g[q2] & ~g[p]) || POP[z] !== 1) continue;
          const zd = LOW[z] + 1;
          const elims = []; for (let c = 0; c < 81; c++) if (!val[c] && c !== p && (g[c] & z) && sees(c, q1) && sees(c, q2)) elims.push([c, z]);
          if (!elims.length) continue;
          const x1 = LOW[s1] + 1, x2 = LOW[s2] + 1;
          if (pushElim({
            type: 'XY-Wing', digit: zd, keyBits: [p, q1, q2].join(','), tech: 'XY-Wing', spots: [p, q1, q2], elims,
            title: `Either way, one of two squares is ${aN(zd)}`,
            nudge: ['Look for squares that can only be one of two numbers.', `Three of them link up to tell you something about the ${zd}.`],
            look: [`Look at ${squareName(p)}. It can only be ${a} or ${bb}.`, 'Two other two-number squares share a row, column or box with it.'],
            answer: [`${cap(canBe(p))}.`,
              `If it's ${x1}, then ${squareName(q1)} can't be ${x1}, so it must be ${zd}.`,
              `If it's ${x2}, then ${squareName(q2)} can't be ${x2}, so it must be ${zd}.`,
              `Either way, one of those two squares is ${aN(zd)}. Any square that shares a row, column or box with both of them can't be ${aN(zd)}.`],
            name: `Puzzle fans call this an 'XY-Wing'.`,
            lesson: ['Pencil in the squares that have just two possible numbers.', 'Find one (say 3 or 7) that links to two others: one that is 3 or 9, one that is 7 or 9.',
              'Whatever the middle one is, one of the outer two must be 9.', 'So any square that can see both outer squares cannot be 9.'],
            needs: needsOf([p, q1, q2]),
          })) return true;
        }
      }
      return false;
    }
    // --- XYZ-Wing
    function xyzWing() {
      for (let p = 0; p < 81; p++) {
        if (val[p] || POP[g[p]] !== 3) continue;
        const wings = []; for (let c = 0; c < 81; c++) if (!val[c] && POP[g[c]] === 2 && (g[c] & ~g[p]) === 0 && sees(p, c)) wings.push(c);
        for (const q1 of wings) for (const q2 of wings) {
          if (q1 >= q2 || (g[q1] | g[q2]) !== g[p] || g[q1] === g[q2]) continue;
          const z = g[q1] & g[q2]; if (POP[z] !== 1) continue;
          const zd = LOW[z] + 1;
          const elims = []; for (let c = 0; c < 81; c++) if (!val[c] && c !== p && c !== q1 && c !== q2 && (g[c] & z) && sees(c, p) && sees(c, q1) && sees(c, q2)) elims.push([c, z]);
          if (!elims.length) continue;
          if (pushElim({
            type: 'XYZ-Wing', digit: zd, keyBits: [p, q1, q2].join(','), tech: 'XYZ-Wing', spots: [p, q1, q2], elims,
            title: `One of three squares must be ${aN(zd)}`,
            nudge: [`Have a look at the number ${zd}.`, 'Three linked squares between them are sure to hold it.'],
            look: [`Look at ${squareName(p)}. It can only be ${orList(digs(g[p]))}.`, 'Two two-number squares share a row, column or box with it.'],
            answer: [`${cap(canBe(p))}. ${cap(canBe(q1))}. ${cap(canBe(q2))}.`,
              `Whatever the middle square is, one of the three ends up as ${aN(zd)}: if the middle square isn't ${zd}, one of the outer squares is forced to be.`,
              `So any square that shares a row, column or box with all three can't be ${aN(zd)}.`],
            name: `Puzzle fans call this an 'XYZ-Wing'.`,
            lesson: ['Find a square with three possible numbers, say 3, 7 or 9.', 'Look for two linked squares: one that is 3 or 9, one that is 7 or 9.',
              'One of the three is sure to be 9.', 'Any square that can see all three cannot be 9.'],
            needs: needsOf([p, q1, q2]),
          })) return true;
        }
      }
      return false;
    }
    // --- Unique rectangle, type 1
    function uniqueRect() {
      for (let r1 = 0; r1 < 9; r1++) for (let r2 = r1 + 1; r2 < 9; r2++) for (let c1 = 0; c1 < 9; c1++) for (let c2 = c1 + 1; c2 < 9; c2++) {
        const q = [r1 * 9 + c1, r1 * 9 + c2, r2 * 9 + c1, r2 * 9 + c2];
        if (q.some(c => val[c]) || new Set(q.map(boxOf)).size !== 2) continue;
        const bis = q.filter(c => POP[g[c]] === 2);
        if (bis.length !== 3 || !bis.every(c => g[c] === g[bis[0]])) continue;
        const odd = q.find(c => !bis.includes(c)), m = g[bis[0]];
        if ((g[odd] & m) !== m) continue;
        const [x, y] = digs(m);
        if (pushElim({
          type: 'Unique rectangle', keyBits: q.join(','), tech: 'Unique rectangle', spots: q, elims: [[odd, m]],
          title: `${cap(squareName(odd))} can't be ${x} or ${y}`,
          nudge: ['Look for four squares at the corners of a rectangle, spread over two boxes.', `Three of them can only be ${x} or ${y}.`],
          look: [`Look at the four squares shaded orange.`, `Three of them can only be ${x} or ${y}. What about the fourth?`],
          answer: [`Three corners of this rectangle can only be ${x} or ${y}.`,
            `If the fourth corner were ${x} or ${y} too, the ${x}s and ${y}s could swap round and the puzzle would have two answers.`,
            `A proper puzzle has only one answer, so ${squareName(odd)} must be one of its other numbers.`],
          name: `Puzzle fans call this a 'unique rectangle'.`,
          lesson: ['Proper puzzles have exactly one answer. You can use that.', 'Look for four squares making a rectangle across two boxes.',
            'If three corners can only be the same two numbers, the fourth corner cannot be either of them.'],
          needs: needsOf(q),
        })) return true;
      }
      return false;
    }
    // --- Single-number chains (simple colouring): trap and wrap
    function colouring() {
      for (let d = 1; d <= 9; d++) {
        const b = 1 << (d - 1), adj = new Map(), link = new Map();
        for (const U of UNI) {
          if (U.cells.some(c => val[c] === b)) continue;
          const pos = U.cells.filter(c => !val[c] && (g[c] & b));
          if (pos.length !== 2) continue;
          const [x, y] = pos;
          if (!adj.has(x)) adj.set(x, new Set()); if (!adj.has(y)) adj.set(y, new Set());
          adj.get(x).add(y); adj.get(y).add(x);
          link.set(x + ',' + y, U); link.set(y + ',' + x, U);
        }
        const colour = new Map();
        for (const start of adj.keys()) {
          if (colour.has(start)) continue;
          const comp = [start]; colour.set(start, 0);
          for (let i = 0; i < comp.length; i++) for (const nb of adj.get(comp[i])) if (!colour.has(nb)) { colour.set(nb, 1 - colour.get(comp[i])); comp.push(nb); }
          if (comp.length < 4) continue;
          const path = (from, to) => { // BFS path inside the component
            const prev = new Map([[from, -1]]), q = [from];
            for (let i = 0; i < q.length; i++) for (const nb of adj.get(q[i])) if (!prev.has(nb)) { prev.set(nb, q[i]); q.push(nb); }
            const out = []; for (let c = to; c !== -1; c = prev.get(c)) out.unshift(c); return out;
          };
          const chainLines = p => p.slice(1).map((c, i) => `In ${uName(link.get(p[i] + ',' + c))}, the ${d} must go in ${squareName(p[i])} or ${squareName(c)}.`);
          // trap: a square that sees both colours
          for (let c = 0; c < 81; c++) {
            if (val[c] || !(g[c] & b) || colour.has(c)) continue;
            const s0 = comp.find(x => colour.get(x) === 0 && sees(x, c)), s1 = comp.find(x => colour.get(x) === 1 && sees(x, c));
            if (s0 === undefined || s1 === undefined) continue;
            const p = path(s0, s1);
            if (pushElim({
              type: 'Chain of ' + d + 's', digit: d, keyBits: p.join(','), tech: 'Simple colouring', spots: p, elims: [[c, b]],
              title: `A chain of ${d}s rules out ${squareName(c)}`,
              nudge: [`Follow the number ${d}.`, `Look for rows, columns and boxes where the ${d} has only two possible places.`],
              look: [`The squares shaded orange are linked: each pair are the only two spots for ${d} in their row, column or box.`, `Start at one end and follow the chain.`],
              answer: [...chainLines(p).slice(0, 6), ...(p.length > 7 ? ['…and so on along the orange squares.'] : []),
                `Along the chain the ${d} must switch on and off: if one square isn't ${d}, the next one is. So one of the two ends, ${squareName(p[0])} or ${squareName(p[p.length - 1])}, is sure to be ${aN(d)}.`,
                `${cap(squareName(c))} shares a row, column or box with both ends, so it can't be ${aN(d)}.`],
              name: `Puzzle fans call this a 'chain' or 'simple colouring'.`,
              lesson: [`Pick a number and find places where it has only two spots in a row, column or box.`, 'Link those pairs up into a chain, colouring them alternately, like on and off.',
                'One colour is the real one, so one of the two ends is sure to be that number.', 'Any square that can see both ends cannot be that number.'],
              needs: needsOf(p.flatMap(x => [...UNITS[rowOf(x) * 3], ...UNITS[colOf(x) * 3 + 1], ...UNITS[boxOf(x) * 3 + 2]]), [d]),
            })) return true;
          }
          // wrap: two same-coloured squares see each other -> that colour is false
          for (const x of comp) for (const y of comp) {
            if (x >= y || colour.get(x) !== colour.get(y) || !sees(x, y)) continue;
            const bad = comp.filter(z => colour.get(z) === colour.get(x));
            const p = path(x, y);
            if (pushElim({
              type: 'Chain of ' + d + 's', digit: d, keyBits: 'w' + bad.join(','), tech: 'Simple colouring', spots: comp, elims: bad.map(z => [z, b]),
              title: `Half of a chain of ${d}s can't be right`,
              nudge: [`Follow the number ${d}.`, `Link the places where it has only two spots, and see what goes wrong.`],
              look: [`The squares shaded orange are linked pairs: the only two spots for ${d} in their row, column or box.`, 'Colour them alternately along the chain.'],
              answer: [...chainLines(p).slice(0, 6), `Along the chain the ${d} switches on and off. ${cap(squareName(x))} and ${squareName(y)} end up on the same side, but they share a row, column or box, so they can't both be ${aN(d)}.`,
                `So every square on that side of the chain is not ${aN(d)}.`],
              name: `Puzzle fans call this a 'chain' or 'simple colouring'.`,
              lesson: ['Pick a number and link up the places where it has only two spots.', 'Colour the chain alternately.',
                'If two squares of the same colour can see each other, that colour is wrong.', 'Cross the number off every square of that colour.'],
              needs: needsOf(comp.flatMap(z => [...UNITS[rowOf(z) * 3], ...UNITS[colOf(z) * 3 + 1], ...UNITS[boxOf(z) * 3 + 2]]), [d]),
            })) return true;
          }
        }
      }
      return false;
    }
    // --- XY-Chain: a chain of two-number squares
    function xyChain(maxLen = 8) {
      const bi = []; for (let c = 0; c < 81; c++) if (!val[c] && POP[g[c]] === 2) bi.push(c);
      let best = null;
      for (const s of bi) for (const z of digs(g[s])) {
        const zb = 1 << (z - 1), first = g[s] & ~zb;
        const q = [[s, first, [s], [LOW[first] + 1]]]; const seen = new Set([s + ':' + first]);
        while (q.length) {
          const [c, v, path, vals] = q.shift();
          if (path.length > maxLen) break;
          for (const n of bi) {
            if (path.includes(n) || !sees(c, n) || !(g[n] & v)) continue;
            const nv = g[n] & ~v, key = n + ':' + nv; if (seen.has(key)) continue; seen.add(key);
            const P = [...path, n], V = [...vals, LOW[nv] + 1];
            if (nv === zb && P.length >= 3) {
              const elims = []; for (let c2 = 0; c2 < 81; c2++) if (!val[c2] && !P.includes(c2) && (g[c2] & zb) && sees(c2, s) && sees(c2, n)) elims.push([c2, zb]);
              if (elims.length && (!best || P.length < best.P.length)) best = { P, V, z, elims };
            }
            q.push([n, nv, P, V]);
          }
        }
      }
      if (!best) return false;
      const { P, V, z, elims } = best;
      const lines = [`Suppose ${squareName(P[0])} is not ${z}. Then it's ${V[0]}.`];
      for (let i = 1; i < P.length; i++) lines.push(`So ${squareName(P[i])} can't be ${V[i - 1]}, which makes it ${V[i]}.`);
      return pushElim({
        type: 'XY-Chain', digit: z, keyBits: P.join(','), tech: 'XY-Chain', spots: P, elims,
        title: `A chain of two-number squares ends in ${aN(z)}`,
        nudge: ['Look at the squares that can only be one of two numbers.', `Some of them link up in a chain about the number ${z}.`],
        look: ['The squares shaded orange each have just two possible numbers.', `Follow them from one end to the other, starting with "what if the first one isn't ${z}?"`],
        answer: [...(lines.length > 6 ? [...lines.slice(0, 3), '…and so on along the orange squares…', lines[lines.length - 1]] : lines),
          `So either the first square is ${z}, or the last one is. Any square that shares a row, column or box with both ends can't be ${aN(z)}.`],
        name: `Puzzle fans call this an 'XY-Chain'.`,
        lesson: ['Pencil in the squares with only two possible numbers.', 'Link them where they share a row, column or box and a number.',
          'Ask: if the first square is not 4, what happens down the chain?', 'If the chain ends in a 4 either way, any square seeing both ends cannot be 4.'],
        needs: needsOf(P),
      });
    }
    // --- "What if?" chain: assume a number, follow the forced moves until something breaks.
    function whatIf(maxSteps = 30) {
      // Fast trial: assume d at c, apply forced moves (singles) with a work queue; stop at the first clash.
      // Bivalue squares first (they read best: "it's 3 or 7, and 3 breaks"); give up on chains longer than the best so far.
      let best = null;
      const order = []; for (let c = 0; c < 81; c++) if (!val[c]) order.push(c);
      order.sort((a, b) => POP[g[a]] - POP[g[b]]);
      const gg = new Uint16Array(81), vv = new Uint16Array(81);
      let trials = 0;
      for (const c of order) {
        if (best && POP[g[c]] > 2 && best.trail.length <= 8) break;
        for (const d of digs(g[c])) {
          if (++trials > 400 && best) break;
          gg.set(g); vv.set(val);
          const trail = []; let broke = null;
          const limit = best ? best.trail.length - 1 : maxSteps;
          const put = (x, bit) => { vv[x] = bit; gg[x] = bit; for (let k = 0; k < 20; k++) { const p = PEERS[x * 20 + k]; if (!vv[p]) { gg[p] &= ~bit; if (!gg[p]) broke = broke || { kind: 'cell', cell: p }; } } };
          put(c, 1 << (d - 1));
          while (!broke && trail.length <= limit) {
            let moved = false;
            // hidden singles first (they read naturally), checking for a unit with no room for a missing number
            for (let u = 0; u < 27 && !moved && !broke; u++) {
              const ub = u * 9; let seen = 0, once = 0, twice = 0;
              for (let k = 0; k < 9; k++) { const x = UNIT[ub + k]; if (vv[x]) seen |= vv[x]; else { twice |= once & gg[x]; once |= gg[x]; } }
              const missing = ALL & ~seen;
              if ((missing & once) !== missing) { const e = LOW[missing & ~once] + 1; broke = { kind: 'unit', U: UNI[u], digit: e }; break; }
              const h = once & ~twice;
              if (h) { const bit = h & -h; for (let k = 0; k < 9; k++) { const x = UNIT[ub + k]; if (!vv[x] && (gg[x] & bit)) { trail.push({ cell: x, digit: LOW[bit] + 1, how: `it's the only place left for ${aN(LOW[bit] + 1)} in ${uName(UNI[u])}` }); put(x, bit); moved = true; break; } } }
            }
            for (let x = 0; x < 81 && !moved && !broke; x++) if (!vv[x] && POP[gg[x]] === 1) { trail.push({ cell: x, digit: LOW[gg[x]] + 1, how: `it's the only number left for that square` }); put(x, gg[x]); moved = true; }
            if (!moved) break;
          }
          if (broke && trail.length <= limit && (!best || trail.length < best.trail.length)) best = { c, d, trail: trail.slice(), broke };
          if (best && best.trail.length <= 2) break;
        }
        if (best && best.trail.length <= 2) break;
        if (trials > 400 && best) break;
      }
      if (!best) return false;
      const { c, d, trail, broke } = best;
      const end = broke.kind === 'cell' ? `Then the square in ${squareName(broke.cell)}, would have no number left that fits.` : `Then ${uName(broke.U)} would have nowhere left for its ${broke.digit}.`;
      const sqIn = x => `the square in ${squareName(x)}`;
      const lines = trail.map(t => `${cap(sqIn(t.cell))}, would have to be ${t.digit}, because ${t.how}.`);
      const shown = lines.length > 6 ? [...lines.slice(0, 4), `…${lines.length - 5} more forced moves like this…`, lines[lines.length - 1]] : lines;
      return pushElim({
        type: 'What if', digit: d, keyBits: c + ':' + d, tech: 'Forcing chain', spots: [c, ...trail.map(t => t.cell)], elims: [[c, 1 << (d - 1)]],
        title: `${cap(squareName(c))} can't be ${aN(d)}`,
        nudge: [`Have a look at ${squareName(c)}. It could be ${orList(digs(g[c]))}.`, `Try asking "what if it were ${aN(d)}?" and follow where that leads.`],
        look: [`Pencil a small ${d} in ${squareName(c)} as a "what if".`, 'Then see which squares that forces, one at a time. Watch for a clash.'],
        answer: [`Suppose the square in ${squareName(c)}, were ${aN(d)}.`, ...shown, end, `That can't happen, so that first square is not ${aN(d)}.`],
        name: `Puzzle fans call this a 'forcing chain'. It's a tidy version of "try it and see".`,
        lesson: ['When the usual tricks run out, pick a square with only two or three possible numbers.', 'Lightly pencil one of them in and follow the moves it forces.',
          'If you reach a clash, such as a square with nothing left, that number was wrong. Rub it out and cross it off.', 'Short chains are best. If it runs on for ages, try a different square.'],
        needs: needsOf([c, ...trail.map(t => t.cell)]),
      });
    }
    // --- Last resort: give one square, honestly
    function gift() {
      if (!solution) return false;
      let c = -1; for (let x = 0; x < 81; x++) if (!val[x] && (c < 0 || POP[g[x]] < POP[g[c]])) c = x;
      if (c < 0) return false;
      const d = +solution[c];
      steps.push({ cell: c, digit: d, tech: 'Gift', why: 'very long chain needed',
        ev: { type: 'gift', key: 'gift|' + c, digit: d }, focus: { area: [], why: [], target: [c], spots: [], ruled: [], notes: [] },
        text: { title: `Here's one to get you going: ${aN(d)} in ${squareName(c)}`, nudge: ['This puzzle is a real stinker.', 'The next step needs a very long chain of reasoning.'],
          look: [`Have a look at ${squareName(c)}. It's the square with the fewest possible numbers.`], answer: [`This is one of the hardest kinds of puzzle. Even experts need long "what if" chains here.`, `So here's one square for free: ${aN(d)} in ${squareName(c)}.`, 'With that in place, the normal tricks should work again.'],
          name: 'No shame in a helping hand on a puzzle this hard.', lesson: ['Very hard puzzles sometimes need trial and error.', 'Pick a square with only two possible numbers, try one lightly in pencil, and see if it leads to a clash.'] },
        needs: [] });
      place(c, 1 << (d - 1));
      return true;
    }
    function advanced() {
      return nakedSubset(2) || hiddenSubset(2) || fish(2) || nakedSubset(3) || hiddenSubset(3) || fish(3)
        || xyWing() || xyzWing() || uniqueRect() || nakedSubset(4) || hiddenSubset(4) || fish(4)
        || colouring() || xyChain() || whatIf() || gift();
    }

    for (let guard = 0; guard < 2000; guard++) {
      let done = false;
      // Order follows the learner's ladder: full house, hidden single (boxes first), naked single, then pointing/box-line.
      for (let u = 0; u < 27 && !done; u++) {
        let gap = -1, n = 0;
        for (let k = 0; k < 9; k++) { const c = UNIT[u * 9 + k]; if (!val[c]) { n++; gap = c; } }
        if (n === 1 && POP[g[gap]] === 1) { steps.push(nakedStep(gap, LOW[g[gap]] + 1)); place(gap, g[gap]); done = true; }
      }
      if (done) continue;
      for (const u of HS_ORDER) { if (done) break; for (let d = 0; d < 9 && !done; d++) {
        const bit = 1 << d; let where = -1, n = 0;
        for (let k = 0; k < 9; k++) { const c = UNIT[u * 9 + k]; if (val[c] === bit) { n = 9; break; } if (g[c] & bit) { n++; where = c; } }
        if (n === 1 && !val[where]) { steps.push(hiddenStep(u, where, d + 1)); place(where, bit); done = true; }
      } }
      if (done) continue;
      for (let c = 0; c < 81 && !done; c++) if (!val[c] && POP[g[c]] === 1) {
        steps.push(nakedStep(c, LOW[g[c]] + 1));
        place(c, g[c]); done = true;
      }
      if (done) continue;
      for (let i = 0; i < 54 && !done; i++) {
        const b = i * 15;
        const mI = g[LK[b]] | g[LK[b + 1]] | g[LK[b + 2]];
        let mB = 0, mL = 0;
        for (let k = 3; k < 9; k++) mB |= g[LK[b + k]];
        for (let k = 9; k < 15; k++) mL |= g[LK[b + k]];
        for (const [mask, from, to, pointing] of [[mI & ~mB, 9, 15, true], [mI & ~mL, 3, 9, false]]) {
          for (let d = 0; d < 9 && !done; d++) {
            const bit = 1 << d; if (!(mask & bit)) continue;
            const ruled = [];
            for (let k = from; k < to; k++) { const c = LK[b + k]; if (!val[c] && (g[c] & bit)) ruled.push(c); }
            if (!ruled.length) continue;
            const st = lockedStep(i, d + 1, pointing, ruled); // describe before changing the grid
            for (const c of ruled) { g[c] &= ~bit; ruledBy[c * 9 + d] = steps.length; }
            steps.push(st); done = true;
          }
          if (done) break;
        }
      }
      if (!done && !(opts.basicOnly) ) done = advanced();
      if (!done) break;
      if (opts.untilPlacement && steps.length && steps[steps.length - 1].digit) break;
    }
    return steps;
  }
  return { solve, explain, words };
})();
