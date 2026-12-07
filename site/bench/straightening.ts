// What the site did to a photo on the device until 2026-12-06: shrink it, find the grid,
// straighten it to a square and label rows A-I and columns 1-9. Readers did worse on these
// pictures than on the photo as taken (bench/README.md, first round), so the site no longer
// does it. It is kept to reproduce those measurements (bench/prepare.mjs,
// bench/straighten.mjs, the readers of bench/local_ocr.py) and because bench/routes.mjs
// places its crops with findGrid. It runs in a browser.

type Point = [number, number];

export interface Prepared {
  blob: Blob;
  /** False when no grid was found and the shrunken photo is sent as it is. */
  straightened: boolean;
}

export async function prepare(file: Blob, max = 2000): Promise<Prepared> {
  const bitmap = await createImageBitmap(file);
  const k = Math.min(1, max / Math.max(bitmap.width, bitmap.height));
  const canvas = document.createElement('canvas');
  canvas.width = Math.round(bitmap.width * k);
  canvas.height = Math.round(bitmap.height * k);
  canvas.getContext('2d')!.drawImage(bitmap, 0, 0, canvas.width, canvas.height);
  bitmap.close();
  const corners = findGrid(canvas);
  const out = corners ? warp(canvas, corners) : canvas;
  const blob = await new Promise<Blob | null>((resolve) => out.toBlob(resolve, 'image/jpeg', 0.92));
  if (!blob) throw new Error('could not encode the photo');
  return { blob, straightened: corners !== null };
}

// Adaptive threshold, then the largest connected ink shape (the grid lines), then its four
// extreme corners: top-left, top-right, bottom-right, bottom-left.
export function findGrid(src: HTMLCanvasElement): Point[] | null {
  const s = Math.min(1, 800 / Math.max(src.width, src.height));
  const W = Math.round(src.width * s);
  const H = Math.round(src.height * s);
  const small = document.createElement('canvas');
  small.width = W;
  small.height = H;
  const ctx = small.getContext('2d')!;
  ctx.drawImage(src, 0, 0, W, H);
  const d = ctx.getImageData(0, 0, W, H).data;
  const grey = new Float32Array(W * H);
  for (let i = 0; i < W * H; i++) grey[i] = d[i * 4] * 0.299 + d[i * 4 + 1] * 0.587 + d[i * 4 + 2] * 0.114;

  // Summed-area table, so the local mean around every pixel costs four lookups.
  const sum = new Float64Array((W + 1) * (H + 1));
  for (let y = 0; y < H; y++) {
    let row = 0;
    for (let x = 0; x < W; x++) {
      row += grey[y * W + x];
      sum[(y + 1) * (W + 1) + x + 1] = sum[y * (W + 1) + x + 1] + row;
    }
  }
  const r = Math.max(5, Math.round(Math.max(W, H) / 40));
  const ink = new Uint8Array(W * H);
  for (let y = 0; y < H; y++) {
    for (let x = 0; x < W; x++) {
      const x0 = Math.max(0, x - r), x1 = Math.min(W, x + r + 1);
      const y0 = Math.max(0, y - r), y1 = Math.min(H, y + r + 1);
      const mean =
        (sum[y1 * (W + 1) + x1] - sum[y0 * (W + 1) + x1] - sum[y1 * (W + 1) + x0] + sum[y0 * (W + 1) + x0]) /
        ((x1 - x0) * (y1 - y0));
      ink[y * W + x] = grey[y * W + x] < mean - 8 ? 1 : 0;
    }
  }

  const label = new Int32Array(W * H);
  const stack = new Int32Array(W * H);
  let best: { area: number; pts: Point[] } | null = null;
  let id = 0;
  for (let p = 0; p < W * H; p++) {
    if (!ink[p] || label[p]) continue;
    id++;
    let top = 0;
    stack[top++] = p;
    label[p] = id;
    let tl = p, br = p, tr = p, bl = p;
    let minx = W, maxx = 0, miny = H, maxy = 0;
    while (top) {
      const q = stack[--top];
      const qx = q % W, qy = (q / W) | 0;
      if (qx < minx) minx = qx;
      if (qx > maxx) maxx = qx;
      if (qy < miny) miny = qy;
      if (qy > maxy) maxy = qy;
      if (qx + qy < (tl % W) + ((tl / W) | 0)) tl = q;
      if (qx + qy > (br % W) + ((br / W) | 0)) br = q;
      if (qx - qy > (tr % W) - ((tr / W) | 0)) tr = q;
      if (qx - qy < (bl % W) - ((bl / W) | 0)) bl = q;
      for (const nb of [q - 1, q + 1, q - W, q + W]) {
        if (nb >= 0 && nb < W * H && ink[nb] && !label[nb] && Math.abs((nb % W) - qx) <= 1) {
          label[nb] = id;
          stack[top++] = nb;
        }
      }
    }
    const area = (maxx - minx) * (maxy - miny);
    const ratio = (maxx - minx) / Math.max(1, maxy - miny);
    if (area > W * H * 0.12 && ratio > 0.6 && ratio < 1.6 && (!best || area > best.area)) {
      best = { area, pts: [tl, tr, br, bl].map((q): Point => [(q % W) / s, ((q / W) | 0) / s]) };
    }
  }
  return best ? best.pts : null;
}

// Perspective-warp the four corners to a square, enlarged, with red row and column labels
// in the margin so the reader cannot slip a square.
function warp(src: HTMLCanvasElement, corners: Point[]): HTMLCanvasElement {
  const N = 1152, M = 56, T = N + 2 * M;
  const h = homography([[0, 0], [N, 0], [N, N], [0, N]], corners);
  const sd = src.getContext('2d')!.getImageData(0, 0, src.width, src.height).data;
  const SW = src.width, SH = src.height;
  const out = document.createElement('canvas');
  out.width = out.height = T;
  const o = out.getContext('2d')!;
  o.fillStyle = '#fff';
  o.fillRect(0, 0, T, T);
  const img = o.createImageData(N, N);
  const dd = img.data;
  for (let v = 0; v < N; v++) {
    for (let u = 0; u < N; u++) {
      const w = h[6] * u + h[7] * v + 1;
      const sx = (h[0] * u + h[1] * v + h[2]) / w;
      const sy = (h[3] * u + h[4] * v + h[5]) / w;
      const x0 = Math.floor(sx), y0 = Math.floor(sy);
      const fx = sx - x0, fy = sy - y0;
      const k = (v * N + u) * 4;
      if (x0 < 0 || y0 < 0 || x0 >= SW - 1 || y0 >= SH - 1) {
        dd[k] = dd[k + 1] = dd[k + 2] = dd[k + 3] = 255;
        continue;
      }
      for (let ch = 0; ch < 3; ch++) {
        const a = (y0 * SW + x0) * 4 + ch;
        dd[k + ch] =
          sd[a] * (1 - fx) * (1 - fy) + sd[a + 4] * fx * (1 - fy) + sd[a + SW * 4] * (1 - fx) * fy + sd[a + SW * 4 + 4] * fx * fy;
      }
      dd[k + 3] = 255;
    }
  }
  o.putImageData(img, M, M);
  o.fillStyle = '#c00';
  o.font = 'bold 30px sans-serif';
  o.textAlign = 'center';
  o.textBaseline = 'middle';
  for (let i = 0; i < 9; i++) {
    const p = M + ((i + 0.5) * N) / 9;
    o.fillText(String(i + 1), p, M / 2);
    o.fillText('ABCDEFGHI'[i], M / 2, p);
  }
  return out;
}

/** The eight numbers of the projective map that takes each `from` point to its `to` point. */
export function homography(from: Point[], to: Point[]): number[] {
  const A: number[][] = [];
  const b: number[] = [];
  from.forEach(([x, y], i) => {
    const [X, Y] = to[i];
    A.push([x, y, 1, 0, 0, 0, -x * X, -y * X]);
    b.push(X);
    A.push([0, 0, 0, x, y, 1, -x * Y, -y * Y]);
    b.push(Y);
  });
  for (let i = 0; i < 8; i++) {
    let m = i;
    for (let r = i + 1; r < 8; r++) if (Math.abs(A[r][i]) > Math.abs(A[m][i])) m = r;
    [A[i], A[m]] = [A[m], A[i]];
    [b[i], b[m]] = [b[m], b[i]];
    for (let r = 0; r < 8; r++) {
      if (r === i) continue;
      const f = A[r][i] / A[i][i];
      for (let c = i; c < 8; c++) A[r][c] -= f * A[i][c];
      b[r] -= f * b[i];
    }
  }
  return b.map((v, i) => v / A[i][i]);
}
