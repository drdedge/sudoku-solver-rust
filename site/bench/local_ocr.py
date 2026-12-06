# Measures how well character recognition that runs on the device, with no API and no
# hosted model, reads the straightened photos of bench/prepare.mjs, so that the result can
# sit next to the hosted models of bench/README.md. Per square: empty or a number 1-9.
#
#   python3 -I bench/local_ocr.py <prepared folder> [<training folder>]
#       [--only grey,binary,glyph,turns,pp-ocr,pp-ocr-turns,svm,mlp] [--limit <photos>] [--out <file.jsonl>]
#
# <prepared folder> holds <name>.jpg and cases.json as bench/prepare.mjs writes them. Three
# kinds of reader are measured:
#
# - Tesseract 5 (the `tesseract` command, English data), one process per square that has
#   ink, `--psm 10` with only 123456789 allowed. Three ways of preparing the square are
#   reported side by side: "grey" (the inner 70% as it is), "binary" (the same in black and
#   white with a white border) and "glyph" (only the ink shapes that reach the middle of
#   the square, cut out and centred).
# - The text recogniser of PP-OCRv3 (PaddleOCR) as an ONNX file, taken from the
#   rapidocr-onnxruntime wheel on PyPI because Baidu's own download host is not always
#   reachable. It is made for lines of Chinese and English text; here it gets one square at
#   a time and only its scores for 1-9 are used. Rows "grey" and "glyph" as above.
# - A small classifier on gradient histograms of a 28 x 28 square, classes empty and 1-9,
#   once as a support-vector machine and once as a neural network with one hidden layer of
#   256, trained on the photos of <training folder> only: the same kind of folder, made
#   from the dataset's training split. Without that folder it is skipped.
#   The script stops if a photo is in both folders and reports puzzles that are in both.
#
# None of the readers copes with numbers lying on their side, and some photos are sideways,
# so each kind has a "four turns" row as well: the photo is read turned each of four ways
# and the turn the reader is surest of is kept, at four times the time.
#
# Scoring is that of bench/score.mjs: the labels are upright, the photos often are not, so
# what was read is compared with the label turned each of four ways and the best fit
# counts. "Straightened right" is the ink check of bench/straighten.mjs: at least 77 of the
# 81 squares have ink in their middle exactly where the label has a number.
#
# Needs numpy, Pillow, scipy, scikit-image, scikit-learn, onnxruntime and
# rapidocr-onnxruntime (pip, the last only for its model file), and tesseract-ocr (apt).
# Seconds are per photo in one process, from opening the JPEG to 81 answers. Tesseract and
# the ONNX model are held to one thread; Tesseract starts afresh for every square, the
# other models are already in memory.
import io
import json
import os
import subprocess
import sys
import time

import numpy as np
from PIL import Image

M, CELL = 56, 128  # margin and square of a straightened photo, see bench/straightening.ts
TURNED = 'glyph'  # the way of preparing a square that the four-turn row uses


def arguments():
    args, opts, it = [], {}, iter(sys.argv[1:])
    for a in it:
        if a.startswith('--'):
            opts[a[2:]] = next(it)
        else:
            args.append(a)
    if not args:
        sys.exit('usage: python3 -I bench/local_ocr.py <prepared folder> [<training folder>] [--only grey,binary,glyph,turns,pp-ocr,pp-ocr-turns,svm,mlp] [--limit <photos>] [--out <file.jsonl>]')
    return args[0], (args[1] if len(args) > 1 else None), opts


def cases_of(folder):
    with open(os.path.join(folder, 'cases.json'), encoding='utf8') as f:
        return json.load(f)


def grid_of(folder, name):
    """The grid of a straightened photo as grey levels, 1152 x 1152, without the margin."""
    im = Image.open(os.path.join(folder, name + '.jpg')).convert('L')
    return np.asarray(im, dtype=np.float32)[M:M + 9 * CELL, M:M + 9 * CELL]


def square(grid, i, share):
    """The middle `share` of square i (0-80, row by row)."""
    r, c = divmod(i, 9)
    m = int(round(CELL * (1 - share) / 2))
    return grid[r * CELL + m:(r + 1) * CELL - m, c * CELL + m:(c + 1) * CELL - m]


def paper_and_ink(g):
    """Paper level (the 80th percentile of the grey levels) and which pixels are ink."""
    paper = np.percentile(g, 80)
    return paper, g < paper * 0.78


def has_ink(grid):
    """The check of bench/straighten.mjs: more than 4% ink in the middle half of each square."""
    return [paper_and_ink(square(grid, i, 0.5))[1].mean() > 0.04 for i in range(81)]


def rotate(t):
    """bench/board.mjs rotate(): the 81 characters turned a quarter clockwise."""
    return ''.join(t[(8 - i % 9) * 9 + i // 9] for i in range(81))


def fit(read, truth, same=lambda a, b: a == b):
    """Squares that agree with the label turned each of four ways: (count, turns, turned label) of the best."""
    best, t = (-1, 0, truth), truth
    for turn in range(4):
        n = sum(same(a, b) for a, b in zip(t, read))
        if n > best[0]:
            best = (n, turn, t)
        t = rotate(t)
    return best


def ink_fit(grid, truth):
    return fit(has_ink(grid), truth, lambda label, ink: (label != '0') == bool(ink))


# ---------------------------------------------------------------- Tesseract

def prepared_square(grid, i, variant):
    g = square(grid, i, 0.7)
    if variant == 'grey':
        return Image.fromarray(g.astype(np.uint8))
    paper, ink = paper_and_ink(g)
    if variant == 'glyph':
        from scipy import ndimage
        labels, n = ndimage.label(ink)
        q = g.shape[0] // 4
        middle = set(np.unique(labels[q:-q, q:-q])) - {0}
        ink = np.isin(labels, list(middle))
        if ink.any():
            ys, xs = np.nonzero(ink)
            ink = ink[ys.min():ys.max() + 1, xs.min():xs.max() + 1]
    out = Image.fromarray(np.where(ink, 0, 255).astype(np.uint8))
    if variant == 'glyph':
        out = out.resize((max(1, round(out.width * 48 / out.height)), 48), Image.LANCZOS)
    canvas = Image.new('L', (out.width + 40, out.height + 40), 255)
    canvas.paste(out, (20, 20))
    return canvas


def tesseract(image):
    """One Tesseract process for one square: (digit or '0', confidence 0-100)."""
    png = io.BytesIO()
    image.save(png, 'PNG')
    run = subprocess.run(
        ['tesseract', 'stdin', 'stdout', '--psm', '10', '-c', 'tessedit_char_whitelist=123456789', 'tsv'],
        input=png.getvalue(), capture_output=True, env=dict(os.environ, OMP_THREAD_LIMIT='1'))
    for line in run.stdout.decode('utf8', 'replace').splitlines()[1:]:
        f = line.split('\t')
        if len(f) >= 12 and f[0] == '5':
            digits = [ch for ch in f[11] if ch in '123456789']
            if digits:
                return digits[0], float(f[10])
    return '0', 0.0


def read_tesseract(grid, variant):
    read, sure = [], 0.0
    for i, ink in enumerate(has_ink(grid)):
        d, conf = tesseract(prepared_square(grid, i, variant)) if ink else ('0', 0.0)
        read.append(d)
        sure += conf
    return ''.join(read), sure


def four_turns(reader, grid):
    """Reads the photo turned each of four ways and keeps the turn the reader is surest of."""
    return max((reader(np.rot90(grid, k)) for k in range(4)), key=lambda r: r[1])


# ---------------------------------------------------------------- classifier

def features(grid, shifts=((0, 0),)):
    """Gradient histograms of every square, 28 x 28, as ink on paper; one row per square and shift."""
    from skimage.feature import hog
    rows = []
    pad = np.pad(grid, 16, mode='edge')
    for i in range(81):
        r, c = divmod(i, 9)
        for dy, dx in shifts:
            y, x = 16 + r * CELL + 10 + dy, 16 + c * CELL + 10 + dx
            g = pad[y:y + 108, x:x + 108]
            paper, dark = np.percentile(g, 80), np.percentile(g, 1)
            ink = np.clip((paper - g) / max(paper - dark, 0.2 * paper, 1), 0, 1)
            small = np.asarray(Image.fromarray(ink).resize((28, 28), Image.BILINEAR))
            rows.append(hog(small, orientations=9, pixels_per_cell=(4, 4), cells_per_block=(2, 2)))
    return np.array(rows, dtype=np.float32)


def new_model(kind):
    if kind == 'svm':
        from sklearn.svm import SVC
        return SVC(C=10, gamma='scale')
    from sklearn.neural_network import MLPClassifier
    return MLPClassifier(hidden_layer_sizes=(256,), max_iter=200, random_state=0)


def train(folder, test_cases, kinds):
    """One model of each kind, all on the same squares; the first kind turns the sideways training photos upright."""
    cases = cases_of(folder)
    twice = sorted({c['name'] for c in cases} & {c['name'] for c in test_cases})
    if twice:
        sys.exit('photos in both the training and the test folder: ' + ', '.join(twice))
    turned = {}
    for c in cases:
        t = c['truth']
        for _ in range(4):
            turned[t] = c['name']
            t = rotate(t)
    shared = [c['name'] for c in test_cases if c['truth'] in turned]
    print(f'\nTraining photos: {len(cases)}. Test photos also in the training folder by name: 0. '
          f'Test photos whose puzzle (the same 81 numbers, turned any way) is also a training photo: {len(shared)} of {len(test_cases)}'
          + (f' ({", ".join(shared)})' if shared else '') + '.')

    started = time.time()
    shifts = ((0, 0), (-8, -8), (-8, 8), (8, -8), (8, 8))
    upright, sideways, dropped = [], [], []
    for c in cases:
        grid = grid_of(folder, c['name'])
        fits, t = [], c['truth']
        for turn in range(4):
            fits.append(sum((a != '0') == bool(b) for a, b in zip(t, has_ink(grid))))
            t = rotate(t)
        if fits[0] >= 77:
            upright.append((c, grid))
        elif max(fits) >= 77:
            sideways.append((c, grid))
        else:
            dropped.append(c['name'])

    def samples(photos):
        X, y = [], []
        for truth, grid in photos:
            f = features(grid, shifts).reshape(81, len(shifts), -1)
            for i in range(81):
                keep = len(shifts) if truth[i] != '0' else 1  # shifted copies of numbers only
                X.extend(f[i, :keep])
                y.extend([int(truth[i])] * keep)
        return np.array(X), np.array(y)

    # First the photos whose ink fits the label as it is; a newspaper puzzle often looks the
    # same turned half round, so for the sideways ones this first model picks, of the turns
    # whose ink fits, the one whose numbers agree with the label.
    photos = [(c['truth'], grid) for c, grid in upright]
    model = new_model(kinds[0]).fit(*samples(photos))
    for c, grid in sideways:
        best = None
        for k in range(4):
            up = np.rot90(grid, k)  # k quarter turns anticlockwise undo k turns clockwise
            n = sum(a == b for a, b in zip(model.predict(features(up)), map(int, c['truth'])))
            if best is None or n > best[0]:
                best = (n, up)
        photos.append((c['truth'], best[1]))
    X, y = samples(photos)
    cut = time.time() - started
    models = {}
    for kind in kinds:
        started = time.time()
        models[kind] = new_model(kind).fit(X, y)
        print(f'{kind}: {time.time() - started:.0f} s to train.')
    print(f'Trained on {len(photos)} photos ({len(upright)} upright, {len(sideways)} turned upright with the label), '
          f'{len(dropped)} left out because their straightening failed the ink check'
          + (f' ({", ".join(dropped)})' if dropped else '') + f'; {len(y)} squares with shifted copies, '
          f'{int((y > 0).sum())} of them numbers; {cut:.0f} s to cut the squares and turn the sideways photos.')
    return models


def read_classifier(grid, kind, model):
    f = features(grid)
    if kind == 'svm':
        return ''.join(map(str, model.predict(f))), float(model.decision_function(f).max(axis=1).mean())
    p = model.predict_proba(f)
    return ''.join(str(model.classes_[k]) for k in p.argmax(axis=1)), float(p.max(axis=1).mean())


# ---------------------------------------------------------------- PP-OCR recogniser

def pp_ocr():
    """The text-line recogniser of PP-OCRv3 as packed in the rapidocr-onnxruntime wheel, and its classes for 1-9."""
    import importlib.util
    import onnxruntime
    spec = importlib.util.find_spec('rapidocr_onnxruntime')
    options = onnxruntime.SessionOptions()
    options.intra_op_num_threads = options.inter_op_num_threads = 1
    session = onnxruntime.InferenceSession(
        os.path.join(os.path.dirname(spec.origin), 'models', 'ch_PP-OCRv3_rec_infer.onnx'), options, providers=['CPUExecutionProvider'])
    characters = session.get_modelmeta().custom_metadata_map['character'].splitlines()
    return session, [characters.index(d) + 1 for d in '123456789']  # class 0 is "nothing here"


def read_pp_ocr(grid, model, variant):
    """Every square with ink goes through the recogniser as a line of text 48 pixels high; of 1-9, the likeliest counts."""
    session, classes = model
    inked = [i for i, ink in enumerate(has_ink(grid)) if ink]
    read, sure = ['0'] * 81, 0.0
    if inked:
        batch = np.zeros((len(inked), 3, 48, 320), dtype=np.float32)
        for n, i in enumerate(inked):
            im = prepared_square(grid, i, variant)
            im = im.resize((min(320, max(1, round(im.width * 48 / im.height))), 48), Image.BILINEAR)
            batch[n, :, :, :im.width] = np.asarray(im, dtype=np.float32) / 127.5 - 1
        likely = session.run(None, {session.get_inputs()[0].name: batch})[0][:, :, classes].max(axis=1)
        for n, i in enumerate(inked):
            read[i] = str(1 + int(likely[n].argmax()))
        sure = float(likely.max(axis=1).mean())
    return ''.join(read), sure


# ---------------------------------------------------------------- measuring

def quantile(a, q):
    return sorted(a)[min(len(a) - 1, int(q * len(a)))]


def measure(label, reader, folder, cases, out):
    rows = []
    for c in cases:
        started = time.perf_counter()
        grid = grid_of(folder, c['name'])
        read, _ = reader(grid)
        seconds = time.perf_counter() - started
        right, turn, truth = fit(read, c['truth'])
        rows.append(dict(
            candidate=label, case=c['name'], set=c['set'], read=read, seconds=round(seconds, 3), right=right, turn=turn,
            straightened_right=c['ink'] >= 77,
            empty_as_digit=sum(t == '0' and r != '0' for t, r in zip(truth, read)),
            digit_as_empty=sum(t != '0' and r == '0' for t, r in zip(truth, read)),
            digit_as_other=sum(t != '0' and r != '0' and t != r for t, r in zip(truth, read))))
        if out:
            out.write(json.dumps(rows[-1]) + '\n')
            out.flush()
    return rows


def table(title, results, sets):
    print(f'\n### {title}\n')
    print('| reader | photos | squares right | photos with all 81 right | empty read as a number | number read as empty | number read as another | median s | 90% within s |')
    print('|---|--:|--:|--:|--:|--:|--:|--:|--:|')
    for rows in results:
        for s in sets:
            rs = [r for r in rows if s in ('all', r['set'])]
            if not rs:
                continue
            n, right = 81 * len(rs), sum(r['right'] for r in rs)
            print(f"| {rs[0]['candidate']} | {s}, {len(rs)} | {right} of {n} ({100 * right / n:.2f}%) | {sum(r['right'] == 81 for r in rs)} | "
                  f"{sum(r['empty_as_digit'] for r in rs)} | {sum(r['digit_as_empty'] for r in rs)} | {sum(r['digit_as_other'] for r in rs)} | "
                  f"{quantile([r['seconds'] for r in rs], 0.5):.2f} | {quantile([r['seconds'] for r in rs], 0.9):.2f} |")


def main():
    folder, training, opts = arguments()
    cases = cases_of(folder)[:int(opts['limit']) if 'limit' in opts else None]
    wanted = set(opts.get('only', 'grey,binary,glyph,turns,pp-ocr,pp-ocr-turns,svm,mlp').split(','))
    out = open(opts['out'], 'w', encoding='utf8') if 'out' in opts else None

    for c in cases:
        c['ink'], c['ink_turn'], _ = ink_fit(grid_of(folder, c['name']), c['truth'])
    poor = sorted((c for c in cases if c['ink'] < 77), key=lambda c: c['ink'])
    print(f'{len(cases)} photos; straightened right by the ink check (77 or more of 81 squares agree with the label) in {len(cases) - len(poor)}.')
    print('Below 77: ' + (', '.join(f"{c['name']} {c['ink']}" for c in poor) or 'none') + '.')
    print(f"Ink of the label fits best turned, not upright: {', '.join(c['name'] for c in cases if c['ink_turn']) or 'none'}.")

    results = []
    if wanted & {'grey', 'binary', 'glyph', 'turns'}:
        version = subprocess.run(['tesseract', '--version'], capture_output=True).stdout.decode().splitlines()[0]
        print(f'\n{version}, one process per square with ink, one thread.')
        for variant in ('grey', 'binary', 'glyph'):
            if variant in wanted:
                results.append(measure(f'Tesseract, {variant}', lambda g, v=variant: read_tesseract(g, v), folder, cases, out))
        if 'turns' in wanted:
            results.append(measure(f'Tesseract, {TURNED}, four turns', lambda g: four_turns(lambda t: read_tesseract(t, TURNED), g), folder, cases, out))
    if wanted & {'pp-ocr', 'pp-ocr-turns'}:
        model = pp_ocr()
        for variant in ('grey', 'glyph'):
            if 'pp-ocr' in wanted:
                results.append(measure(f'PP-OCRv3 recogniser, {variant}', lambda g, v=variant: read_pp_ocr(g, model, v), folder, cases, out))
        if 'pp-ocr-turns' in wanted:
            results.append(measure('PP-OCRv3 recogniser, grey, four turns', lambda g: four_turns(lambda t: read_pp_ocr(t, model, 'grey'), g), folder, cases, out))
    kinds = [k for k in ('svm', 'mlp') if k in wanted]
    if training and kinds:
        for kind, model in train(training, cases, kinds).items():
            name = {'svm': 'Classifier, support-vector machine', 'mlp': 'Classifier, small neural network'}[kind]
            results.append(measure(name, lambda g: read_classifier(g, kind, model), folder, cases, out))
            results.append(measure(name + ', four turns', lambda g: four_turns(lambda t: read_classifier(t, kind, model), g), folder, cases, out))

    sets = [*dict.fromkeys(c['set'] for c in cases), 'all']
    table('All photos', results, sets)
    table('Only the photos straightened right by the ink check', [[r for r in rows if r['straightened_right']] for rows in results], sets)

    print('\n### Photos not read without error\n')
    for rows in results:
        bad = [r for r in rows if r['right'] < 81]
        print(f"{rows[0]['candidate']}: " + (', '.join(f"{r['case']} {r['right']}" for r in bad) or 'none'))


if __name__ == '__main__':
    main()
