// Writes the trick pages from src/lessons.ts: learn.html (the list) and learn/<slug>.html.
// vite.config.ts runs this whenever it loads, so the pages exist for dev, build and tests;
// they are build products and are not committed. Each page's "how to spot it" steps are the
// coach's own words for that page's example, so page and coach cannot drift apart.

import { mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { Coach } from '../src/coach/coach';
import { SudokuEngine } from '../src/coach/engine.js';
import { decode } from '../src/game';
import { GROUPS, LESSONS, type Lesson } from '../src/lessons';

const esc = (s: string) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
const cap = (s: string) => s[0].toUpperCase() + s.slice(1);

/** What a fresh coach teaches first on a lesson's example: the step type and its lesson. */
export function firstLesson(lesson: Lesson): { type: string; steps: string[] } {
  const cells = decode(lesson.example);
  if (!cells) throw new Error(`${lesson.slug}: the example is not a valid position`);
  const coach = new Coach((p) => SudokuEngine.solve(p, { limit: 2 }));
  for (let k = 0; k < 3; k++) coach.hint(cells);
  const why = coach.why();
  const type = (coach as unknown as { lesson: { ev: { type: string } } | null }).lesson?.ev.type;
  if (!why?.steps || !type) throw new Error(`${lesson.slug}: the coach has no hint for the example`);
  return { type, steps: why.steps };
}

const head = (title: string, description: string, script?: string) => `<!doctype html>
<html lang="en-GB">
  <head>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1" />
    <title>${esc(title)} · %VITE_SITE_NAME%</title>
    <meta name="description" content="${esc(description)}" />
    <meta name="theme-color" content="#0A1633" />
    <meta property="og:title" content="${esc(title)}" />
    <meta property="og:description" content="${esc(description)}" />
    <link rel="icon" href="/favicon.svg" type="image/svg+xml" />
    <script type="module" src="/src/${script ?? 'page'}.ts"></script>
  </head>
  <body>
    <!-- @header -->
`;

const foot = `
    <!-- @footer -->
  </body>
</html>
`;

function lessonPage(lesson: Lesson, i: number): string {
  const { steps } = firstLesson(lesson);
  const prev = LESSONS[i - 1];
  const next = LESSONS[i + 1];
  const an = /^[aeiouX]/.test(lesson.name) ? 'an' : 'a';
  const called = lesson.name === 'pointing' || lesson.name === 'simple colouring' ? lesson.name : `${an} ${lesson.name}`;
  return `${head(`${cap(lesson.name)} in Sudoku, explained simply`, lesson.intro[0], 'lesson')}
    <main>
      <section class="tool lesson" aria-labelledby="title">
        <h1 id="title">${esc(lesson.title)}</h1>
        <div class="intro">
          <p>Puzzle fans call this ${esc(called)}.</p>
${lesson.intro.map((p) => `          <p>${esc(p)}</p>`).join('\n')}
        </div>
        <div class="stage">
          <div class="board still" id="board" role="grid" aria-label="An example puzzle" data-state="${esc(lesson.example)}"></div>
        </div>
        <div class="actions">
          <button class="btn primary" id="hint" type="button">Give me a hint</button>
        </div>
        <div class="coach" id="coach" aria-live="polite"></div>
      </section>

      <section class="steps">
        <h2>How to spot it</h2>
        <ol>
${steps.map((s) => `          <li>${esc(s)}</li>`).join('\n')}
        </ol>
        <p><a href="/">Try it on your own puzzle</a></p>
      </section>

      <nav class="pager" aria-label="More tricks">
        ${prev ? `<a href="/learn/${prev.slug}" rel="prev">${esc(prev.title)}</a>` : '<span></span>'}
        ${next ? `<a href="/learn/${next.slug}" rel="next">${esc(next.title)}</a>` : '<span></span>'}
      </nav>
    </main>
${foot}`;
}

function listPage(): string {
  const description =
    'Every Sudoku trick the coach teaches, from the last gap in a row to chains for the hardest puzzles, each with an example you can step through.';
  return `${head('Sudoku tricks, explained simply', description)}
    <main>
      <section class="cards">
        <h1>Sudoku tricks</h1>
${GROUPS.map(
  (group, g) => `        <h2>${esc(group)}</h2>
        <div class="grid">
${LESSONS.filter((l) => l.group === g)
  .map(
    (l) => `          <a class="card" href="/learn/${l.slug}">
            <h3>${esc(l.title)}</h3>
            <p>${esc(cap(l.name))}</p>
          </a>`,
  )
  .join('\n')}
        </div>`,
).join('\n')}
      </section>
    </main>
${foot}`;
}

/** Writes every page under `root` and returns the files, relative to it. */
export function writeLessonPages(root: string): string[] {
  mkdirSync(join(root, 'learn'), { recursive: true });
  const files = ['learn.html', ...LESSONS.map((l) => `learn/${l.slug}.html`)];
  writeFileSync(join(root, 'learn.html'), listPage());
  LESSONS.forEach((l, i) => writeFileSync(join(root, files[i + 1]), lessonPage(l, i)));
  return files;
}
