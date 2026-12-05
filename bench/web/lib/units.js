// A "unit" is the smallest piece of work the benchmark schedules on its own: one solver on one dataset in
// one mode (limit), with all the boundaries and n values of the current plan. Shared by the page (main.js),
// the driver (run.mjs) and the orchestrator (run_matrix.mjs) so that all three agree on what is done.
export function unitTag(cfg, solver) {
  // round: the same unit measured again in another browser session (round 0 has no tag, so old keys stay valid)
  return `n=${cfg.nList.join('/')};b=${cfg.boundaries.join('+')};allN=${cfg.allNSolvers.includes(solver) ? 1 : 0}${cfg.round ? `;round=${cfg.round}` : ''}`;
}
export function unitKey(cfg, solver, dataset, limit) {
  return `${solver}|${dataset}|limit${limit}|${unitTag(cfg, solver)}`;
}
// every {solver, limit} the plan asks for, in order; first-solution-only solvers get no limit>1 unit
export function unitsFor(ADAPTERS, solvers, limits) {
  const out = [];
  for (const id of solvers) {
    const e = ADAPTERS.find((a) => a.id === id);
    if (!e) continue;
    for (const limit of limits) {
      if (limit > 1 && !e.supportsCount) continue;
      if (e.limits && !e.limits.includes(limit)) continue;
      out.push({ solver: id, limit });
    }
  }
  return out;
}
// upper bound for the time one unit can take, in ms (used to decide whether it still fits into a hold)
export function unitWorstMs(cfg, entry) {
  let bounds = cfg.boundaries.filter((b) => entry.boundaries.includes(b));
  if (cfg.boundaries.includes('best')) bounds = [...new Set([entry.boundaries.includes('native') ? 'native' : 'api', ...bounds])];
  const allN = cfg.allNSolvers.includes(entry.id);
  const firstPassWatchdog = cfg.passBudgetMs * 1.5 + 6000;
  const cell = Math.max(cfg.cellBudgetMs + cfg.passBudgetMs + 1000, firstPassWatchdog + 1500);
  return bounds.length * (allN ? cfg.nList.length * cell : cell + (cfg.nList.length - 1) * 1500);
}
