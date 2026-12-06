// Small helpers shared by the scoring scripts.

// USD per million tokens (input, output), standard tier, from developers.openai.com/api/docs/pricing on 2026-12-06.
export const PRICE = { 'gpt-6.2-astra': [8, 40], 'gpt-6.2-sol': [2, 10], 'gpt-6.1-terra': [1, 5], 'gpt-6-luna': [0.1, 0.5] };

export const sum = (a) => a.reduce((x, y) => x + y, 0);
export const mean = (a) => (a.length ? sum(a) / a.length : NaN);
export const quantile = (a, q) => [...a].sort((x, y) => x - y)[Math.min(a.length - 1, Math.floor(q * a.length))];
/** What one call cost at list price. */
export const usd = (r) => ((r.input_tokens ?? 0) * PRICE[r.model][0] + (r.output_tokens ?? 0) * PRICE[r.model][1]) / 1e6;
export const lines = async (file, readFile) => (await readFile(file, 'utf8')).split('\n').filter(Boolean).map((l) => JSON.parse(l));
