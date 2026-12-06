// One page per trick the coach teaches, at /learn/<slug>. scripts/lesson-pages.ts turns this
// list into the pages; the "how to spot it" steps on each page are the coach's own, taken
// from the example. test/lessons.test.ts checks that a fresh coach's first hint on every
// example really is that page's trick.
//
// To add a trick: add an entry, with an example position where the trick is the first thing
// a fresh coach would teach (the state after # in the puzzle page's address).

export interface Lesson {
  slug: string;
  /** What puzzle fans call it, as people search for it. */
  name: string;
  /** The heading: what it is, in plain words. */
  title: string;
  intro: string[];
  /** 0: for every puzzle, 1: with pencil notes, 2: for hard puzzles. */
  group: 0 | 1 | 2;
  /** The coach's step types (Step.ev.type in coach/engine.js) this page explains. */
  types: string[];
  /** A part-solved puzzle where this trick comes next. */
  example: string;
}

export const GROUPS = ['For every puzzle', 'With pencil notes', 'For hard puzzles'] as const;

export const LESSONS: readonly Lesson[] = [
  {
    slug: 'full-house',
    name: 'full house',
    title: 'The last gap in a row',
    intro: [
      'When a row, a column or a box has eight of its nine numbers, the ninth can only be the one that is missing.',
      'It is the easiest move in Sudoku, and the best one to look for first.',
    ],
    group: 0,
    types: ['full house'],
    example:
      'g=000007021205000060400109000008000900009603100004000300000904005040000203350700000&e=093560400010348709000020530030000000000000000000090000000030000900000000000002000',
  },
  {
    slug: 'naked-single',
    name: 'naked single',
    title: 'A square with one number left',
    intro: [
      'Every square shares a row, a column and a box with other squares. When eight different numbers are already taken around it, only one number is left for that square.',
    ],
    group: 0,
    types: ['naked single'],
    example:
      'g=005003069060080000703050008020007006000000000600500040800010905000020070130900800&e=080040000000000000000000000000000000007060000008000000072000030000308601006075024',
  },
  {
    slug: 'hidden-single',
    name: 'hidden single',
    title: 'A number with one place left',
    intro: [
      'Each row, column and box needs every number from 1 to 9. When a number has only one square it can go in, it goes there, even if that square looks open to other numbers.',
      'This one move finishes most newspaper puzzles.',
    ],
    group: 0,
    types: ['hidden single'],
    example:
      'g=004510030000000008500008127002080001009607800800020900236100004400000000070064200&e=080002000020006000000000000000000000000000002000001000000000080008200000000800000',
  },
  {
    slug: 'pointing',
    name: 'pointing',
    title: 'A number lined up inside a box',
    intro: [
      'Sometimes you cannot place a number in a box yet, but every square it could go in sits in the same row or column.',
      'That is enough to rule the number out of the rest of that line.',
    ],
    group: 1,
    types: ['pointing'],
    example:
      'g=807000000210460003040128000003000006000842000400000500000285070500034018000000305&e=000000000000007000300000000000000000050000030000000000030000000000000000000000000',
  },
  {
    slug: 'box-line-reduction',
    name: 'box-line reduction',
    title: 'A number kept inside one box',
    intro: [
      'This is pointing the other way round. If a number can only go in one part of a row or column, and that part lies inside a single box, the number cannot go anywhere else in that box.',
    ],
    group: 1,
    types: ['box-line'],
    example:
      'g=003600080080207500007080001010000840800504003024000060400050600002401050050006300&e=000010000000040036000000000005060000006000100000108005000000000000000008000000004',
  },
  {
    slug: 'naked-pair',
    name: 'naked pair',
    title: 'Two squares that share two numbers',
    intro: [
      'When two squares in the same row, column or box can each hold only the same two numbers, those numbers are spoken for. No other square there can use them.',
      'The same idea works with three squares and three numbers, which is called a naked triple.',
    ],
    group: 1,
    types: ['naked pair', 'naked triple', 'naked quad'],
    example:
      'g=000060070450700000009401060008207000010030090500009800070300200000000000002085031&e=000000000006000000700000000000000000000000000000000000000000000000072000040000700',
  },
  {
    slug: 'hidden-pair',
    name: 'hidden pair',
    title: 'Two numbers with only two homes',
    intro: [
      'When two numbers can each go in only the same two squares of a row, column or box, those two squares belong to them. Any other pencil note in those squares can be rubbed out.',
      'With three numbers and three squares it is called a hidden triple.',
    ],
    group: 1,
    types: ['hidden pair', 'hidden triple', 'hidden quad'],
    example:
      'g=500000003000036200003080040000002189032104750961800000070040500004620000600000002&e=006000000000000000000000600000360000800090006000000324208903061300000000000008430',
  },
  {
    slug: 'x-wing',
    name: 'X-Wing',
    title: 'Two lines that lock two others',
    intro: [
      'Follow one number. If it has only two possible squares in each of two rows, and those squares line up in the same two columns, the number is used up in those columns. It works the same way with rows and columns swapped.',
      'With three rows and three columns it is called a swordfish.',
    ],
    group: 2,
    types: ['X-Wing', 'Swordfish', 'Jellyfish'],
    example:
      'g=400700900006100007070020008020000009003506800600000040700030050800001200002004003&e=008063020200000430300400000500007000900000072087000000000000106035670094160950780',
  },
  {
    slug: 'xy-wing',
    name: 'XY-Wing',
    title: 'Three squares that agree on one number',
    intro: [
      'Three squares with two possible numbers each can be linked so that, whichever way the middle one turns out, one of the other two holds the same number.',
      'Any square that shares a row, column or box with both of them cannot be that number.',
    ],
    group: 2,
    types: ['XY-Wing'],
    example:
      'g=000001000410000700080007005047003900090502040005900870700400090008000026000300000&e=570090204000035009009040100600180052800070600000064000000006308000709400964028517',
  },
  {
    slug: 'xyz-wing',
    name: 'XYZ-Wing',
    title: 'Three squares that must hold a number',
    intro: [
      'This is a close cousin of the XY-Wing, but the middle square has three possible numbers.',
      'One of the three squares is sure to hold the number they share, so a square that shares a row, column or box with all three cannot.',
    ],
    group: 2,
    types: ['XYZ-Wing'],
    example:
      'g=000064009005008060100000300009043500800000002007920600001000004050400900900710000&e=070000000400000007000000040000800071013000490540001000000000700700000010004000000',
  },
  {
    slug: 'simple-colouring',
    name: 'simple colouring',
    title: 'A chain of one number',
    intro: [
      'Follow one number through the places where it has only two possible squares. Along such a chain the squares take turns: if one holds the number, the next does not.',
      'That often shows that some squares cannot hold the number at all.',
    ],
    group: 2,
    types: ['Chain'],
    example:
      'g=023900608000000000000000401060009300008320005000070060015408090800102000090007080&e=000000000000000000000003000500800000000006000030500800000030000000090500300650100',
  },
  {
    slug: 'xy-chain',
    name: 'XY-Chain',
    title: 'A chain of two-number squares',
    intro: [
      'Squares with only two possible numbers can be linked one after another, each one settling the next.',
      'If the chain starts and ends with the same number, one end or the other must hold it.',
    ],
    group: 2,
    types: ['XY-Chain'],
    example:
      'g=100000000000030720009600000001500000630090058500004002000270009060000170900046080&e=003000006006000001700010000000000007000000400000000010000000000000000000000000200',
  },
  {
    slug: 'forcing-chain',
    name: 'forcing chain',
    title: 'Asking what if',
    intro: [
      'When nothing else works, pencil one possible number into a square and follow what it forces.',
      'If that leads to a clash, the number was wrong and can be crossed off.',
    ],
    group: 2,
    types: ['What if'],
    example:
      'g=003001700070860000000004208407000005001000600500000301904700000000048070005200400&e=840020000000000004050070000000000000000000007008097000000000000000000000700000000',
  },
  {
    slug: 'unique-rectangle',
    name: 'unique rectangle',
    title: 'Four squares that would spoil the puzzle',
    intro: [
      'A proper Sudoku has only one answer. If four squares at the corners of a rectangle could all hold just the same two numbers, those numbers could swap round and the puzzle would have two answers.',
      'So at least one of the four must be something else.',
    ],
    group: 2,
    types: ['Unique rectangle'],
    example:
      'g=930000100150000040008040009080703600000000000007605090500070900020000035009000028&e=004000000000000000000100350005090010090010500010000000043000061801060700000001400',
  },
];

/** The page that explains a step of the given type, if there is one. */
export function lessonFor(type: string): Lesson | undefined {
  const t = /^Chain of \d+s$/.test(type) ? 'Chain' : type;
  return LESSONS.find((l) => l.types.includes(t));
}
