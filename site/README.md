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

`npm run check` type-checks and runs the unit tests (31 tests). Photo reading needs
`OPENAI_API_KEY` in `.env.local` (see `.env.example`); everything else works without it.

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
2. Add the environment variable `OPENAI_API_KEY` (Production and Preview), from a key made
   for this site in a project of its own at platform.openai.com.
3. Set a **monthly budget** on that project. That budget is the hard cap on cost; the limits
   in the function are best-effort.
4. Deploy. `api/read.ts` becomes the function `/api/read`; `vercel.json` sets the security
   headers, clean addresses (`/privacy`, `/learn/x-wing`) and the function's 60-second limit.
5. For search engines: the build writes `sitemap.xml` and names it in `robots.txt` when it
   knows the site's address. On Vercel it takes the production address by itself; set
   `SITE_URL` (for example `https://example.org`) to use your own domain.

Not verified here: this has been built and tested locally, not deployed to Vercel. The
function itself has been run against the live OpenAI API on 150 test pictures in three
rounds ([`bench/README.md`](bench/README.md)), but not from a browser on a deployed site. The
first deploy should be followed by one real photo.

## Settings

| variable | where | meaning |
|---|---|---|
| `OPENAI_API_KEY` | server | required for photo reading |
| `READ_MODELS` | server | the readers in order, each as model:effort; default `gpt-6.1-terra:none,gpt-6.2-sol:low`. A read by any but the last is kept only if it flags no square and its printed numbers have exactly one answer; one entry means one call |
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
- **By others:** Vercel keeps short-lived request logs. The function asks OpenAI not to store
  the photo or the reply (`store: false`); OpenAI's published policy is that it keeps
  abuse-monitoring logs of API use for up to 30 days and does not train on API data by
  default. `privacy.html` says both; have the wording checked before launch.

## Cost of a photo read

Measured on 2026-12-06 with the site's own function on 150 test pictures in three rounds, at
OpenAI's list prices ([`bench/README.md`](bench/README.md)):

- **A whole photo:** 0.21 cent and a median of 2.2 seconds; 90% within 3.0 seconds. All 216
  reads had every square right. `gpt-6.1-terra` reads first; 8 of the 216 were read again by
  `gpt-6.2-sol`, because a square was flagged, the printed numbers did not have exactly one
  answer, or the first reader took the photo for cut off.
- **A cut-off or blurred photo:** 0.32 to 0.42 cent and 1.9 seconds, sent back every time
  (132 of 132). Both readers look at these.
- **A picture without a 9x9 Sudoku:** 0.11 to 0.19 cent and about 1 second, refused every
  time (102 of 102).
- **Instructions planted in a photo** changed none of 81 reads.
- 523 of the input tokens of a read are the prompt and the answer format; the rest is the
  photo, at 1.2 tokens for every 32 x 32 pixels. The device shrinks a photo to 1,280 pixels,
  the size of the largest photos measured, which is 1,440 tokens. Most of the test photos
  are smaller; by token counts, a photo from a current phone costs about 0.29 cent.

The photo is sent as taken. Straightening it on the device first made every model read
worse (42 of 45 photos instead of 45 for `gpt-6.2-sol`), so that step now lives in
`bench/straightening.ts`, for the measurements only.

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
| `src/photo.ts` | on the device: make the photo smaller and strip its metadata |
| `src/read.ts`, `api/read.ts` | the photo reader: client, and the stateless function that calls OpenAI, a cheaper model first and a stronger one when the read does not check out |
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
