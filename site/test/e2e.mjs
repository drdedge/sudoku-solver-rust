// End-to-end check in a real browser, against `npm run preview` (http://localhost:4173).
// Photo reading is answered by a stand-in for /api/read, so no key is needed.
//   npm run build && npm run preview &   then   node test/e2e.mjs [folder for screenshots]
// Needs Playwright with Chromium installed; it is not a dependency of this package.
import assert from 'node:assert/strict';
import { createRequire } from 'node:module';
import { mkdirSync } from 'node:fs';

const { chromium } = createRequire(import.meta.url)('playwright');
const base = process.env.BASE_URL || 'http://localhost:4173';
const shots = process.argv[2];
if (shots) mkdirSync(shots, { recursive: true });

const puzzle = '.5..83.17...1..4..3.4..56.8....3...9.9.8245....6....7...9....5...729..861.36.72.4';
const rows = Array.from({ length: 9 }, (_, r) =>
  Array.from({ length: 9 }, (_, c) => (puzzle[r * 9 + c] === '.' ? '.' : 'G' + puzzle[r * 9 + c])),
);
rows[0][0] = 'H6'; // the solver's own (correct) entry
rows[0][2] = 'P29'; // pencil notes

const browser = await chromium.launch();
const errors = [];

async function open(viewport, colorScheme) {
  const context = await browser.newContext({ viewport, colorScheme, deviceScaleFactor: shots ? 2 : 1 });
  const page = await context.newPage();
  page.on('console', (m) => m.type() === 'error' && errors.push(m.text()));
  page.on('pageerror', (e) => errors.push(String(e)));
  await page.route('**/api/read', (route) =>
    route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify({ rows, unsure: [[2, 2]] }) }),
  );
  await page.goto(base + '/');
  await page.waitForSelector('.cell');
  return page;
}
const shot = async (page, name, fullPage = false) => shots && page.screenshot({ path: `${shots}/${name}.png`, fullPage });
const coach = (page) => page.locator('#coach');

// 1. Empty start: printed-number mode, type a number, it lands in the address.
let page = await open({ width: 1280, height: 900 }, 'light');
assert.equal(await page.locator('#mode [aria-pressed=true]').textContent(), 'Printed number');
await shot(page, 'desktop-empty');
await page.locator('.cell').nth(0).click();
await page.keyboard.press('5');
assert.match(await page.locator('.cell').nth(0).getAttribute('class'), /\bg\b/);
assert.match(page.url(), /#g=5/);

// 2. Photo: the grid appears for confirmation, unsure squares are shaded.
await page.setInputFiles('#photo', 'public/photos/paper.jpg');
await coach(page).getByText('Here is your puzzle').waitFor();
assert.equal(await page.locator('.cell.g').count(), puzzle.replace(/\./g, '').length);
assert.equal(await page.locator('.cell.h').count(), 1);
assert.equal(await page.locator('.cell .notes').count(), 1);
assert.equal(await page.locator('.cell.unit').count(), 1);
assert.equal(await page.locator('#mode [aria-pressed=true]').textContent(), 'Pen');
await shot(page, 'desktop-after-photo');

// 3. Hint: nudge, where to look, answer, lesson.
await page.click('#hint');
await coach(page).getByText('A gentle nudge').waitFor();
await shot(page, 'desktop-nudge');
await coach(page).getByRole('button', { name: 'Where should I look?' }).click();
await coach(page).getByText('Where to look').waitFor();
assert.ok((await page.locator('.cell.unit').count()) >= 9);
await shot(page, 'desktop-where');
const before = await page.locator('.cell.h').count();
await coach(page).getByRole('button', { name: 'Show me the answer' }).click();
assert.equal(await page.locator('.cell.h').count(), before + 1);
await shot(page, 'desktop-answer');
await coach(page).getByRole('button', { name: 'How to spot it next time' }).click();
await coach(page).getByText('How to spot it next time').waitFor();
assert.match(await coach(page).getByRole('link', { name: 'More about this trick' }).getAttribute('href'), /^\/learn\/[a-z-]+$/);

// 4. Check: a wrong number is found in three steps, and the state survives a reload.
const empty = page.locator('.cell:not(.g):not(.h)').first();
await empty.click();
const index = Number(await empty.getAttribute('data-i'));
const solution = '652483917978162435314975628825736149791824563436519872269348751547291386183657294';
await page.keyboard.press(String((Number(solution[index]) % 9) + 1));
await page.click('#check');
await coach(page).getByText('Worth a second look').waitFor();
await coach(page).getByRole('button', { name: 'Which row?' }).click();
await coach(page).getByRole('button', { name: 'Which square?' }).click();
assert.equal(await page.locator('.cell.bad').count(), 1);
await shot(page, 'desktop-check');
const url = page.url();
await page.reload();
await page.waitForSelector('.cell.g');
assert.equal(page.url(), url);
assert.equal(await page.locator('.cell.h').count(), before + 2);
await page.click('#undo'); // history is not kept across a reload: nothing happens
await page.click('#answer');
await coach(page).getByText("Let's check").or(coach(page).getByText('Here is the full answer')).waitFor();
await shot(page, 'desktop-full', true);
// 4b. Help: from the header link, from an empty grid, and straight from an address.
const withPuzzle = page.url();
await page.getByRole('banner').getByRole('link', { name: 'Help' }).click();
await page.getByRole('dialog').getByRole('heading', { name: 'How it works' }).waitFor();
assert.equal(page.url(), withPuzzle, 'opening help keeps the puzzle in the address');
await shot(page, 'desktop-help');
await page.getByRole('dialog').getByRole('button', { name: 'Start' }).click();
assert.equal(await page.locator('dialog[open]').count(), 0);
assert.equal(await page.locator('.cell.g').count(), puzzle.replace(/\./g, '').length);

// Coming back to the bare address finds the same puzzle; clearing the grid forgets it.
const back = await page.context().newPage();
await back.goto(base + '/');
await back.waitForSelector('.cell.g');
assert.equal(await back.locator('.cell.g').count(), puzzle.replace(/\./g, '').length, 'the puzzle is still there on return');
await page.click('#clear');
await back.goto(base + '/learn');
await back.goto(base + '/');
await back.waitForSelector('.cell');
assert.equal(await back.locator('.cell.g').count(), 0, 'a cleared puzzle is not brought back');
await back.close();
await page.click('#hint');
await coach(page).getByRole('button', { name: 'How it works' }).click();
await page.getByRole('dialog').waitFor();
await page.keyboard.press('Escape');
assert.equal(await page.locator('dialog[open]').count(), 0);
await page.goto(base + '/privacy');
await page.getByRole('banner').getByRole('link', { name: 'Help' }).click();
await page.getByRole('dialog').waitFor();
assert.equal(new URL(page.url()).hash, '');

// 4c. Tricks: the list, then every page's example stepped through with the real coach.
await page.goto(base + '/learn');
await page.getByRole('heading', { name: 'Sudoku tricks', level: 1 }).waitFor();
await shot(page, 'desktop-tricks', true);
const tricks = await page.locator('a.card').evaluateAll((as) => as.map((a) => a.getAttribute('href')));
assert.ok(tricks.length >= 14);
for (const href of tricks) {
  await page.goto(base + href);
  await page.waitForSelector('.cell.g');
  assert.ok((await page.locator('.steps li').count()) > 1, href);
  await page.click('#hint');
  await coach(page).getByText('A gentle nudge').waitFor();
  await coach(page).getByRole('button', { name: 'Where should I look?' }).click();
  await coach(page).getByText('Where to look').waitFor();
  assert.ok((await page.locator('.cell.unit, .cell.spot, .cell.target').count()) > 0, href);
  if (href.endsWith('/naked-pair')) await shot(page, 'desktop-trick-where');
  await coach(page).getByRole('button', { name: 'Show me the answer' }).click();
  await coach(page).getByRole('button', { name: 'How to spot it next time' }).waitFor();
  assert.ok((await page.locator('.cell.target').count()) > 0, href);
  if (href.endsWith('/naked-pair')) await shot(page, 'desktop-trick', true);
  if (href.endsWith('/x-wing')) await shot(page, 'desktop-trick-xwing');
  await coach(page).getByRole('button', { name: 'How to spot it next time' }).click();
  assert.equal(await coach(page).getByRole('link').count(), 0, 'no link from a trick page to itself');
}

await page.goto(base + '/privacy');
await page.getByRole('heading', { name: 'Privacy', level: 1 }).waitFor();
await shot(page, 'desktop-privacy', true);
await page.context().close();

// 5. Phone, light and dark.
for (const scheme of ['light', 'dark']) {
  page = await open({ width: 390, height: 844 }, scheme);
  await page.click('#example');
  await page.waitForSelector('.cell.g');
  await page.click('#hint');
  await coach(page).getByRole('button', { name: 'Where should I look?' }).click();
  await coach(page).getByText('Where to look').waitFor();
  const overflow = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
  assert.equal(overflow, 0, 'the page must not scroll sideways');
  await shot(page, `phone-${scheme}`, true);
  await page.getByRole('banner').getByRole('link', { name: 'Help' }).click();
  await page.getByRole('dialog').waitFor();
  await shot(page, `phone-help-${scheme}`);
  await page.goto(base + '/learn/x-wing');
  await page.click('#hint');
  await coach(page).getByRole('button', { name: 'Where should I look?' }).click();
  await coach(page).getByRole('button', { name: 'Show me the answer' }).click();
  await coach(page).getByRole('button', { name: 'How to spot it next time' }).waitFor();
  assert.equal(await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth), 0);
  await shot(page, `phone-trick-${scheme}`, true);
  await page.context().close();
}

await browser.close();
assert.deepEqual(errors, []);
console.log('e2e ok');
