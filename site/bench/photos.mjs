// The labelled test photos: the 40 of the dataset's official test split (printed digits
// only) and the 5 hand-filled ones that have labels. The dataset is a checkout of
// github.com/wichtounet/sudoku_dataset; it states no licence, so it is fetched for local
// runs and never committed.
import { readFile } from 'node:fs/promises';
import { basename, join } from 'node:path';

/** With `other`, a list file of the dataset such as datasets/v2_train.desc, those photos instead. */
export async function photos(dataset, other) {
  const split = (await readFile(join(dataset, other ?? 'datasets/v2_test.desc'), 'utf8')).split('\n').map((l) => l.trim()).filter(Boolean);
  const filled = other ? [] : ['mixed_incomplete/image1002.jpg', ...[2002, 2003, 2004, 2005].map((n) => `mixed_natural/image${n}.jpg`)];
  const list = [];
  for (const [path, set] of [...split.map((p) => [p, other ? 'train' : 'printed']), ...filled.map((p) => [p, 'filled'])]) {
    const dat = (await readFile(join(dataset, path.replace(/\.jpg$/, '.dat')), 'latin1')).split('\n');
    const truth = dat.slice(2).join(' ').replace(/[^0-9]/g, '');
    if (truth.length !== 81) throw new Error(`${path}: ${truth.length} digits in its label file`);
    list.push({ name: basename(path, '.jpg'), set, camera: dat[0].trim(), size: dat[1].trim(), truth, file: join(dataset, path) });
  }
  return list;
}
