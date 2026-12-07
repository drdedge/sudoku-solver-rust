// Client side of POST /api/read (the contract is at the top of api/read.ts).

export interface Grid {
  rows: string[][];
  unsure: [number, number][];
}

export type ReadFailure = 'daily_limit' | 'busy' | 'not_sudoku' | 'not_whole' | 'unreadable' | 'unavailable';

export class ReadError extends Error {
  constructor(readonly reason: ReadFailure) {
    super(reason);
  }
}

const SAID: ReadFailure[] = ['daily_limit', 'busy', 'not_sudoku', 'not_whole', 'unreadable'];

const toBase64 = (blob: Blob): Promise<string> =>
  new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => resolve(String(reader.result).split(',')[1]);
    reader.onerror = () => reject(reader.error);
    reader.readAsDataURL(blob);
  });

const pause = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));

/** Sends the prepared photo to be read. Retries twice when the server or the network fails. */
export async function readGrid(blob: Blob): Promise<Grid> {
  const body = JSON.stringify({ image: await toBase64(blob), mediaType: blob.type || 'image/jpeg' });
  for (let attempt = 1; ; attempt++) {
    const response = await fetch('/api/read', {
      method: 'POST',
      headers: { 'content-type': 'application/json' },
      body,
    }).catch(() => null);
    if (response?.ok) return (await response.json()) as Grid;
    const error = response ? ((await response.json().catch(() => ({}))) as { error?: string }).error : undefined;
    if (error && SAID.includes(error as ReadFailure)) throw new ReadError(error as ReadFailure);
    const retry = !response || response.status >= 500;
    if (!retry || attempt >= 3) throw new ReadError(response && response.status < 500 ? 'unreadable' : 'unavailable');
    await pause(600 * 2 ** (attempt - 1) * (0.5 + Math.random()));
  }
}
