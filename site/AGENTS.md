# Working on this site

Read `README.md` for what the site is and how it is put together. This file is the short
list of things to keep true.

## Commands

- `npm run check`: type-check and unit tests. Run it before every commit.
- `npm run build && npm run preview`, then `node test/e2e.mjs [folder]`: the built site in a
  real browser under the production security headers; a folder argument saves screenshots.
- `npm run sync:engine`: copy the WebAssembly solver from `../engine/npm`.

## Rules that are easy to break

- **Nothing is kept by us.** No database, cookies, analytics or logging of photos, replies
  or addresses. State lives in the page address after `#`, with one copy in the device's
  `localStorage` (the key `puzzle`) so that a returning visitor finds their puzzle. Store
  nothing else there, and never send either to the server.
- **One function.** `api/read.ts` is the only server code and imports nothing from `src/`.
  Its request and response shapes are documented at its top; `src/read.ts` is the client.
- **Help starts small.** Check never shows the right number. A hint is a nudge, then where
  to look, then the answer. Tests in `test/coach.test.ts` hold this.
- **The coach's words name its highlights**: "shaded blue" (`.unit`), "ringed" (`.why`),
  "shaded orange" (`.spot`), "outlined in orange" (`.target`), "marked in orange" (`.bad`),
  pencil notes "in grey" (`.notes.ghost`). Change text and CSS together; a test checks every
  hint's words against what is shaded.
- **Trick pages are generated.** Edit `src/lessons.ts` (content) or `scripts/lesson-pages.ts`
  (layout), never `learn.html` or `learn/`. Header and footer live in `partials/`.
- **No inline styles or scripts** in HTML or in strings: the Content-Security-Policy in
  `vercel.json` forbids them. Build elements and set `textContent`.
- **Tone:** a kind neighbour. Short sentences, British English, never "Wrong!".

## Design rules

- Colour: the five stops of "Kyoto dusk" (`#0A1633`, `#1E3D6E`, `#8294A8`, `#EBAE7E`,
  `#E66C27`) and tints of them. Navy is ink, blue is the coach and the person's own pen,
  orange marks slips and the squares a hint points at. No red.
- Type: one family (Inter). Five sizes, set as variables in `src/style.css`; body text is
  18px. Weight 400 for text, 500 for headings and controls. No italics in headings. The
  larger the type, the tighter its tracking and line height. Headings wrap balanced.
- Card titles are smaller than section headings. Sections are far apart.
- No decorative labels, badges or taglines. No helper text: if a screen needs explaining,
  change the layout (the coach's follow-up is a button inside its message, for example).
  Explanations live in one place, the help overlay (`#help` in `index.html`).
- Three big buttons do the work: take a photo, give me a hint, check my work. Do not add a
  fourth without removing one.
- Photographs are real ones, credited in `README.md` and `public/licenses.txt`.
