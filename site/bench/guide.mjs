// The guidance task: what a model is asked when it, and not the site's coach, gives the hint.
export const GUIDE_PROMPT = `You are coaching someone who is solving a Sudoku on paper.
The grid is given as nine rows of nine characters, row 1 at the top, column 1 on the left; "." is an empty square.
Find one number that can be written in now and that a person can check by simple logic, and say why.
Give the row and column (1 to 9), the number, the kind of reason, and an explanation of at most three short sentences for a beginner.
Kinds of reason:
- "only_number_for_square": every other number already appears in that square's row, column or box.
- "only_square_for_number_in_row", "..._in_column", "..._in_box": in that row, column or box, the number can go in no other empty square.
- "other": anything else.`;

export const GUIDE_SCHEMA = {
  type: 'object',
  properties: {
    row: { type: 'integer' },
    column: { type: 'integer' },
    number: { type: 'integer' },
    reason: {
      type: 'string',
      enum: ['only_number_for_square', 'only_square_for_number_in_row', 'only_square_for_number_in_column', 'only_square_for_number_in_box', 'other'],
    },
    explanation: { type: 'string' },
  },
  required: ['row', 'column', 'number', 'reason', 'explanation'],
  additionalProperties: false,
};
