# Sudoku Nudge: the site

A patient helper for paper Sudoku. Photograph the puzzle you are stuck on; the site reads your
printed numbers, your own entries and your pencil notes, checks them kindly, and nudges you to
the next step. Static pages, one stateless function, no database, no account.

![Desktop](docs/desktop.jpg)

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

`npm run check` type-checks and runs the unit tests (19 tests). Photo reading needs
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
   headers, clean addresses (`/privacy`) and the function's 60-second limit.

Not verified here: this has been built and tested locally, not deployed to Vercel, and the
function has not been run against the live Claude API (this environment has no key). The first
deploy should be followed by one real photo.

## Settings

| variable | where | meaning |
|---|---|---|
| `ANTHROPIC_API_KEY` | server | required for photo reading |
| `CLAUDE_MODEL` | server | model that reads photos; default `claude-opus-5-5` |
| `READS_PER_DAY` | server | free photo reads per visitor per day; default 5 |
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
  the server, survives a refresh, and makes a puzzle shareable as a link.
- **By others:** Vercel keeps short-lived request logs. Anthropic deletes API inputs and
  outputs within 30 days by its published policy. `privacy.html` says both; have the wording
  checked before launch.

## Cost of a photo read

One read is one Claude call with one image of about 1,260 pixels square. An estimate, not a
measurement: about 2,000 input tokens and under 1,000 output tokens. At the list prices of
2026-12 that is up to about 3 US cents with `claude-opus-5-5` ($4 / $20 per million tokens),
about 1.5 cents with `claude-sonnet-5-5` ($2 / $10) and under 0.1 cent with `claude-haiku-5-5`
($0.10 / $0.50). Measure cost and accuracy on real photos before choosing; the model is one
environment variable.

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
| `index.html`, `privacy.html` | the two pages, plain HTML |
| `src/main.ts` | draws the grid, takes numbers and photos, shows what the coach says |
| `src/game.ts` | the grid's state, and its form in the page address |
| `src/coach/coach.ts` | what the coach says and shades: check and hint, each in small steps |
| `src/coach/engine.js` | the coach's own solver and the hint texts (ported from the prototype) |
| `src/solver.ts`, `src/engine/` | the fast WebAssembly solver (`apex`), copied from `../engine/npm` |
| `src/photo.ts` | on the device: find the grid in a photo, straighten it, strip metadata |
| `src/read.ts`, `api/read.ts` | the photo reader: client, and the stateless function that calls Claude |
| `src/ads.ts` | the single advertisement slot |
| `src/style.css` | all styling; the design rules are at its top and in `AGENTS.md` |
| `test/` | unit tests (`npm test`) and the browser check (`test/e2e.mjs`) |

After the engine changes, run `npm run sync:engine`; it also rewrites `public/licenses.txt`,
which must ship with the `.wasm` files (BSD-2-Clause and MIT notices of the code they contain).

Photographs: Bozhin Karaivanov (`public/photos/paper.jpg`) and Richard Bell
(`public/photos/pencil.jpg`), from Unsplash under the Unsplash License.
