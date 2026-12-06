# Sudoku Nudge: the site

A patient helper for paper Sudoku. Photograph the puzzle you are stuck on; the site reads your
printed numbers, your own entries and your pencil notes, checks them kindly, and nudges you to
the next step. Every trick the coach uses has its own page with an example to step through.
Static pages, one stateless function, no database, no account.

![The puzzle page](docs/desktop.jpg)

![A trick page](docs/trick.jpg)

## Run it

```bash
npm install
```

```bash
npm run dev
```

```bash
npm run check
```

`npm run check` type-checks and runs the unit tests (24 tests). Photo reading needs
`ANTHROPIC_API_KEY` in `.env.local` (see `.env.example`); everything else works without it.

A browser check of the built site, with the same security headers as production and a
stand-in for the photo reader:

```bash
npm run build && npm run preview
```

```bash
node test/e2e.mjs
```

## Deploy on Vercel

1. Import the repository and set **Root Directory** to `site`. The framework is detected as
   Vite; build command and output folder (`dist`) need no change.
2. Add the environment variable `ANTHROPIC_API_KEY` (Production and Preview).
3. In the Anthropic Console, set a **monthly spending limit** on the workspace of that key.
   That limit is the hard cap on cost; the limits in the function are best-effort.
4. Deploy. `api/read.ts` becomes the function `/api/read`; `vercel.json` sets the security
   headers, clean addresses (`/privacy`, `/learn/x-wing`) and the function's 60-second limit.
5. For search engines: the build writes `sitemap.xml` and names it in `robots.txt` when it
   knows the site's address. On Vercel it takes the production address by itself; set
   `SITE_URL` (for example `https://example.org`) to use your own domain.

Not verified here: this has been built and tested locally, not deployed to Vercel, and the
function has not been run against the live Claude API (this environment has no key). The first
deploy should be followed by one real photo.

## Settings

| variable | where | meaning |
|---|---|---|
| `ANTHROPIC_API_KEY` | server | required for photo reading |
| `CLAUDE_MODEL` | server | model that reads photos; default `claude-opus-5-5` |
| `CLAUDE_MODEL_FIRST` | server | optional cheaper model that reads first; `CLAUDE_MODEL` reads again unless that read flags nothing and its printed numbers have exactly one answer; empty by default |
| `READS_PER_DAY` | server | free photo reads per visitor per day; default 5 |
| `SITE_URL` | build | the site's address, for `sitemap.xml`; on Vercel the production address is used when empty |
| `VITE_SITE_NAME` | public, `.env` | the name shown on every page; default "Sudoku Nudge" |
| `VITE_ADSENSE_CLIENT`, `VITE_ADSENSE_SLOT` | public | one advertisement under the puzzle; off when empty |
| `VITE_CONTACT_EMAIL` | public | contact address on the privacy page; hidden when empty |

## What is kept

- **By us: nothing.** No database, no cookies, no analytics, no account. The function logs the
  kind of a failure and nothing else: never the photo, the reply or the address.
- **In memory, for up to a day:** the times of recent photo reads per internet address, to
  apply `READS_PER_DAY` and two reads a minute. This is per function instance and is lost when
  Vercel recycles it, so a determined visitor can exceed it. A hard per-visitor allowance
  needs either a rate-limit rule in Vercel's firewall or a small key-value store.
- **On the visitor's device:** the puzzle, in the page address after `#`. It is never sent to
  the server, survives a refresh, and makes a puzzle shareable as a link. The same text is
  kept in the browser's `localStorage` under the key `puzzle`, so the puzzle is there again
  when the visitor comes back to the bare address; clearing the grid removes it, and a link
  that carries a puzzle replaces it.
- **By others:** Vercel keeps short-lived request logs. Anthropic deletes API inputs and
  outputs within 30 days by its published policy. `privacy.html` says both; have the wording
  checked before launch.

## Cost of a photo read

One read is one Claude call with one image of about 1,260 pixels square. An estimate, not a
measurement: about 2,000 input tokens and under 1,000 output tokens. At the list prices of
2026-12 that is up to about 3 US cents with `claude-opus-5-5` ($4 / $20 per million tokens),
about 1.5 cents with `claude-sonnet-5-5` ($2 / $10) and under 0.1 cent with `claude-haiku-5-5`
($0.10 / $0.50). The model is one environment variable.

Measured so far, with OpenAI models only ([`bench/README.md`](bench/README.md), 150 test
pictures, 2026-12-06):

- `gpt-6.2-sol` read every square of all 45 whole photos for 0.41 cent a photo in a median
  of 2.5 seconds, when given the photo as taken. `gpt-6.1-terra` read 43 of 45 for 0.19 cent.
  Given the photo as `src/photo.ts` straightens it, `gpt-6.2-sol` read 42 of 45.
- Both sent back all 36 cropped photos, all 8 blurred ones and all 34 pictures without a
  9x9 Sudoku, in about a second each, and neither followed any of 31 instructions planted
  in a picture.
- 523 of the 1,260 input tokens are the prompt and the answer format; the rest is the
  photo, at 1.2 tokens for every 32 x 32 pixels.

- A cheaper model first, with the stronger one reading again only when the printed numbers
  do not have exactly one answer or a square is flagged: `gpt-6.1-terra` then `gpt-6.2-sol`
  read as many photos right as `gpt-6.2-sol` alone (287 of 288 reads) for 0.23 instead of
  0.43 cent a photo; `gpt-6-luna` at low effort first, 216 of 216 for 0.08 cent. The
  setting `CLAUDE_MODEL_FIRST` turns the two steps on.

No Claude model has been measured, with one step or two, and the site still calls Claude
and still straightens.

## Advertising

Off by default: with the two AdSense settings empty, no third party is contacted. Turning it
on takes three steps, none of which has been tested here:

1. Set `VITE_ADSENSE_CLIENT` and `VITE_ADSENSE_SLOT`.
2. Add Google's advertising hosts to `script-src`, `frame-src`, `img-src` and `connect-src`
   of the Content-Security-Policy in `vercel.json`, and check the browser console.
3. Switch on the consent message in AdSense (Privacy and messaging). Google requires it for
   visitors in the UK and the EEA; its cookies are the one thing on the site that is not
   "nothing kept", and `privacy.html` then shows the paragraph that says so.

## How it is put together

| path | what it does |
|---|---|
| `index.html`, `privacy.html` | the puzzle page (with the help overlay) and the privacy page, plain HTML |
| `partials/` | the header and footer every page shares, written as `<!-- @header -->` |
| `src/lessons.ts` | the tricks: name, plain title, introduction and an example position each |
| `scripts/lesson-pages.ts` | writes `learn.html` and `learn/<trick>.html` from that list when Vite starts |
| `src/main.ts` | the puzzle page: takes numbers and photos, shows what the coach says |
| `src/lesson.ts` | a trick page: the example grid with the real coach on it |
| `src/view.ts` | drawing shared by both: the grid and the coach's message |
| `src/game.ts` | the grid's state, and its form in the page address |
| `src/coach/coach.ts` | what the coach says and shades: check and hint, each in small steps |
| `src/coach/engine.js` | the coach's own solver and the hint texts (ported from the prototype) |
| `src/solver.ts`, `src/engine/` | the fast WebAssembly solver (`apex`), copied from `../engine/npm` |
| `src/photo.ts` | on the device: find the grid in a photo, straighten it, strip metadata |
| `src/read.ts`, `api/read.ts` | the photo reader: client, and the stateless function that calls Claude |
| `src/ads.ts` | the single advertisement slot |
| `src/style.css` | all styling; the design rules are at its top and in `AGENTS.md` |
| `test/` | unit tests (`npm test`) and the browser check (`test/e2e.mjs`) |
| `bench/` | measurements, not part of the site: which model reads photos, what the reader sends back, what a read costs, and whether hints need a model |

### Tricks

`/learn` lists the tricks and `/learn/<trick>` explains one: what it is, an example grid on
which the real coach gives its three-step hint, and how to spot it. The pages are written from
`src/lessons.ts`, and the "how to spot it" steps are the coach's own words for that example,
so page and coach cannot drift apart. They are build products (`learn.html`, `learn/`) and are
not committed. When the coach explains a move on the puzzle page, "How to spot it next time"
links to that trick's page.

To add a trick, add an entry to `src/lessons.ts` with a part-solved puzzle where that trick is
the first thing a fresh coach would teach; `test/lessons.test.ts` fails if it is not.

### Help

"Help" in the header is a link to `/#help`, which opens the overlay on the puzzle page from
any page. It is not shown automatically: the site keeps nothing, so it cannot know a first
visit from a hundredth. Pressing a button on an empty grid leads to it.

### Hints

Three things keep hints honest. Every hint's words are checked against what is shaded
(`test/coach.test.ts`: a hint that says "ringed" must ring something). Hints alone must finish
every example puzzle. And when the printed numbers alone do not settle a puzzle (a photo can
take a printed number for a written one), the coach tries every number on the grid together
before it gives up.

`node scripts/audit-hints.mjs 2000 1` makes 2,000 puzzles of its own (seed 1) and solves each
by hints alone. Result on 2026-12-06, at the commit that added the script: 330,999 hints and
106,887 numbers placed; every puzzle finished, no wrong number, no hint naming a highlight
that was not drawn, no error. The puzzles needed every trick the coach has, from 65,591
hidden singles down to 2 jellyfish. This checks that hints are consistent and correct, not
that their wording is easy to follow: nobody from the intended audience has tried them yet.

After the engine changes, run `npm run sync:engine`; it also rewrites `public/licenses.txt`,
which must ship with the `.wasm` files (BSD-2-Clause and MIT notices of the code they contain).

The site itself is not open source: `LICENSE` in this folder reserves all rights. The solver
it ships is, under the MIT licence at the repository root.

Photographs: Bozhin Karaivanov (`public/photos/paper.jpg`) and Richard Bell
(`public/photos/pencil.jpg`), from Unsplash under the Unsplash License.
