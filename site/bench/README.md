# Which model reads the photo, and does a model need to give the hints?

Measured on 2026-12-06 with the OpenAI API (Responses API, list prices of that day). No
Claude model is in these tables: this environment has no Anthropic key.

- **Reading a photo:** `gpt-6.2-sol` at low reasoning effort read all 81 squares right on all
  45 photos in each of three rounds, in a median of 3.1 seconds, for 4.12 US dollars per
  1,000 photos. `gpt-6.1-terra` without reasoning: 43 or 44 of 45 photos in each round, 2.7
  seconds, 1.87 dollars per 1,000, and every wrong square was flagged as unsure.
- **Send the photo as taken.** The site's own straightening (`src/photo.ts`) made every
  model worse: `gpt-6.2-sol` 42 of 45 photos instead of 45, with 34 wrong squares instead
  of 0. On three of the 45 photos the straightening itself goes wrong.
- **Hints need no model.** On 30 positions with an easy next move the site's coach wrote
  in the right number 30 times, in about a millisecond. `gpt-6.2-sol` also managed 30 of
  30, in 2.1 seconds each. On 10 harder positions no model gave a reason that could be
  checked, the settings that reason took a median of 14 to 118 seconds, and only
  `gpt-6.2-sol` at medium effort named 10 right numbers; the coach gave a pencil-note step
  for all 10 in about 9 ms.

## The photos

45 phone photos of newspaper Sudoku from [wichtounet/sudoku_dataset](https://github.com/wichtounet/sudoku_dataset)
at commit `0db6de0`, with the digits of every square: the 40 photos of its official test
split (printed numbers only) and the 5 hand-filled photos that have labels (one part-filled,
four complete). The phones are from 2007 to 2014; 18 photos are 640 x 480 pixels. Five
photos are sideways. The dataset states no licence, so it is fetched for local runs and
not committed; `results/photos.json` holds the names and labels only.

Each photo is sent in two forms: **as taken**, and **straightened** by `src/photo.ts` in
headless Chromium, which is what the site sends today (`prepare.mjs`). The prompt and the
answer format are those of `api/read.ts`, and the answer goes through its `tidy()`.

## Reading, photos as taken (all 45, first round)

| model | effort | photos answered | squares right | photos with all 81 right | wrong squares | of those not flagged | flagged though right | median s | 90% within s | tokens in | out | of which reasoning | USD per 1,000 photos |
|---|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| gpt-6-luna | none | 45 of 45 | 3618 of 3645 (99.26%) | 40 | 27 | 27 | 5 | 1.5 | 2.0 | 969 | 181 | 0 | 0.19 |
| gpt-6.1-terra | low | 45 of 45 | 3643 of 3645 (99.95%) | 43 | 2 | 1 | 2 | 4.1 | 5.3 | 969 | 312 | 130 | 2.53 |
| gpt-6.1-terra | none | 45 of 45 | 3644 of 3645 (99.97%) | 44 | 1 | 0 | 4 | 2.7 | 3.3 | 969 | 181 | 0 | 1.87 |
| gpt-6.2-sol | low | 45 of 45 | 3645 of 3645 (100.00%) | 45 | 0 | 0 | 6 | 3.1 | 3.8 | 982 | 215 | 0 | 4.12 |
| gpt-6.2-astra | low | 45 of 45 | 3644 of 3645 (99.97%) | 44 | 1 | 0 | 1 | 4.3 | 5.5 | 982 | 218 | 0 | 16.56 |

Rounds 2 and 3, the three cheaper settings (`results/read_as_taken_r2.jsonl`, `_r3.jsonl`):
`gpt-6.2-sol` low 45 and 45 photos with all 81 right, 0 wrong squares; `gpt-6.1-terra` none
44 and 43 photos, 1 and 2 wrong squares, all flagged; `gpt-6-luna` none 41 and 40 photos,
68 and 17 wrong squares, all but one unflagged.

Every setting returned all five sideways photos upright, except `gpt-6-luna`, which left 3
or 4 of them sideways. On the five hand-filled photos, the squares that `gpt-6.2-sol`,
`gpt-6.1-terra` and `gpt-6.2-astra` read as printed form, in every round, a puzzle with
exactly one answer that agrees with the label; that is what the coach relies on.

## Reading, photos straightened by the site (all 45)

| model | effort | photos answered | squares right | photos with all 81 right | wrong squares | of those not flagged | flagged though right | median s | 90% within s | tokens in | out | of which reasoning | USD per 1,000 photos |
|---|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| gpt-6-luna | none | 45 of 45 | 3521 of 3645 (96.60%) | 35 | 124 | 123 | 0 | 1.6 | 2.0 | 2193 | 179 | 0 | 0.31 |
| gpt-6.1-terra | none | 45 of 45 | 3582 of 3645 (98.27%) | 41 | 63 | 32 | 80 | 2.8 | 3.9 | 2193 | 189 | 0 | 3.14 |
| gpt-6.2-sol | low | 45 of 45 | 3611 of 3645 (99.07%) | 42 | 34 | 20 | 33 | 3.2 | 4.0 | 2206 | 222 | 4 | 6.63 |
| gpt-6.2-astra | low | 45 of 45 | 3614 of 3645 (99.15%) | 43 | 31 | 25 | 26 | 4.8 | 6.3 | 2206 | 224 | 1 | 26.62 |
| gpt-6.1-terra | low | 45 of 45 | 3610 of 3645 (99.04%) | 41 | 35 | 0 | 78 | 3.0 | 4.9 | 2193 | 253 | 64 | 3.46 |
| gpt-6-luna | low | 45 of 45 | 3533 of 3645 (96.93%) | 35 | 112 | 111 | 4 | 3.0 | 4.9 | 2193 | 401 | 220 | 0.42 |

Here the answer follows the photo, so the five sideways photos come back sideways. Without
any model, `straighten.mjs` compares the ink in each straightened square with the labels of
all 208 labelled photos of the dataset: on 5 photos at most 52 of 81 squares are in place
(one is a clear 640 x 480 photo that comes out as a grey smear); 9 more reach 72 to 76,
a band that holds one visibly skewed photo and blurred photos that are straightened
correctly.

## Hints

40 positions from the site's example puzzles (`positions.mjs`): 30 where a single is
available, 10 where none is and the next step is a pencil-note trick. The model gets the
grid as text and returns a square, a number, a kind of reason and an explanation. The
number is checked against the puzzle's answer and the reason against the board
(`board.mjs`); a reason of the kind "other" cannot be checked.


### single (30 positions)

| model | effort | answered | right number and the stated reason holds | right number, reason does not hold or "other" | wrong number | not an empty square | median s | 90% within s | tokens in | out | of which reasoning | USD per 1,000 hints |
|---|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| gpt-6.1-terra | none | 30 of 30 | 11 | 6 | 12 | 1 | 1.5 | 1.7 | 309 | 70 | 0 | 0.66 |
| gpt-6.2-sol | low | 30 of 30 | 30 | 0 | 0 | 0 | 2.1 | 3.2 | 328 | 132 | 59 | 1.97 |
| gpt-6-luna | none | 30 of 30 | 2 | 4 | 16 | 8 | 0.9 | 1.1 | 309 | 75 | 0 | 0.07 |
| gpt-6.2-sol | medium | 30 of 30 | 30 | 0 | 0 | 0 | 2.5 | 4.0 | 328 | 176 | 98 | 2.42 |
| gpt-6.1-terra | low | 30 of 30 | 30 | 0 | 0 | 0 | 3.2 | 5.7 | 309 | 226 | 162 | 1.44 |
| gpt-6.1-terra | medium | 30 of 30 | 29 | 0 | 1 | 0 | 3.9 | 7.2 | 309 | 304 | 239 | 1.83 |
| gpt-6.2-astra | low | 30 of 30 | 30 | 0 | 0 | 0 | 6.3 | 8.2 | 328 | 106 | 37 | 6.84 |
| gpt-6-luna | low | 30 of 30 | 25 | 2 | 3 | 0 | 4.7 | 8.1 | 309 | 774 | 702 | 0.42 |
| gpt-6-luna | medium | 30 of 30 | 27 | 0 | 2 | 1 | 5.7 | 9.8 | 309 | 990 | 918 | 0.53 |

### stuck (10 positions)

| model | effort | answered | right number and the stated reason holds | right number, reason does not hold or "other" | wrong number | not an empty square | median s | 90% within s | tokens in | out | of which reasoning | USD per 1,000 hints |
|---|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| gpt-6.1-terra | none | 10 of 10 | 0 | 5 | 5 | 0 | 1.6 | 2.1 | 307 | 76 | 0 | 0.69 |
| gpt-6-luna | none | 10 of 10 | 0 | 3 | 7 | 0 | 0.9 | 1.3 | 307 | 82 | 0 | 0.07 |
| gpt-6.2-sol | low | 10 of 10 | 0 | 8 | 1 | 1 | 33.2 | 91.6 | 326 | 3192 | 3087 | 32.57 |
| gpt-6.1-terra | low | 10 of 10 | 0 | 3 | 6 | 1 | 31.6 | 43.7 | 307 | 2217 | 2156 | 11.39 |
| gpt-6-luna | medium | 8 of 10 | 0 | 5 | 2 | 1 | 23.4 | 97.2 | 307 | 6163 | 6096 | 3.11 |
| gpt-6.2-sol | medium | 10 of 10 | 0 | 10 | 0 | 0 | 33.4 | 147.1 | 326 | 4171 | 4050 | 42.36 |
| gpt-6-luna | low | 10 of 10 | 0 | 5 | 5 | 0 | 13.8 | 20.4 | 307 | 1830 | 1754 | 0.95 |
| gpt-6.1-terra | medium | 10 of 10 | 0 | 8 | 2 | 0 | 65.5 | 97.7 | 307 | 5489 | 5420 | 27.75 |
| gpt-6.2-astra | low | 10 of 10 | 0 | 8 | 2 | 0 | 117.8 | 183.9 | 326 | 3259 | 3142 | 132.96 |

The site's coach on the same positions (`coach.mjs`), asked three times as a person would (nudge, where to look, answer):

| set | positions | right number written in | pencil-note step instead | wrong number | median ms for the three hints | slowest ms |
|---|--:|--:|--:|--:|--:|--:|
| single | 30 | 30 | 0 | 0 | 0.9 | 5.8 |
| stuck | 10 | 0 | 10 | 0 | 8.8 | 58.8 |

## Run it

```bash
git clone https://github.com/wichtounet/sudoku_dataset /tmp/sudoku_dataset   # outside this repository
node bench/prepare.mjs /tmp/sudoku_dataset /tmp/straightened                 # photos as the site would send them
OPENAI_API_KEY=... node bench/models.mjs read /tmp/straightened out.jsonl gpt-6.2-sol:low gpt-6.1-terra:none
node bench/score.mjs read /tmp/straightened/cases.json out.jsonl
node bench/positions.mjs > bench/positions.json
OPENAI_API_KEY=... node bench/models.mjs guide bench/positions.json guide.jsonl gpt-6.2-sol:low
node bench/score.mjs guide bench/positions.json guide.jsonl
node bench/coach.mjs bench/positions.json
node bench/straighten.mjs /tmp/sudoku_dataset
```

For the photos as taken, put the original `.jpg` files and the same `cases.json` in one
folder and pass that folder to `models.mjs`. The key is read from the environment and is
written nowhere. The 1,131 calls behind these tables cost 6.57 dollars at list prices.

## What this does not show

- **45 photos, one dataset.** Newspapers from Switzerland, phones up to 2014, no photo of a
  book, a screen or a puzzle with pencil notes, and only 5 with handwriting. The count of
  photos read without error is out of 45; a 1-in-100 failure would not show.
- **Printed or handwritten** is checked only through "printed alone solve it" on 5 photos;
  the dataset has no label for it.
- **Time** is one call from one cloud machine on one day, six calls at once. Photos from a
  current phone are larger: at the 2,000-pixel limit of `src/photo.ts` a read costs up to
  about 3,300 input tokens, which makes `gpt-6.2-sol` about 9 dollars per 1,000 photos.
- **Cost** is tokens times list price (developers.openai.com/api/docs/pricing, 2026-12-06:
  astra 8 / 40, sol 2 / 10, terra 1 / 5, luna 0.10 / 0.50 dollars per million tokens in /
  out), not an invoice.
- **Explanations were not judged.** A right number with a reason that holds says nothing
  about whether a beginner would follow the wording.
- **Claude was not measured**, so nothing here says how `claude-opus-5-5`, the model
  `api/read.ts` calls today, compares.
