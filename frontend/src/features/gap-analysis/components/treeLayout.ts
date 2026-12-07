// Pure geometry for drawing the API's column/row grid. Decides nothing about skills.

export const HEADER_H = 36;
export const ROW_H = 54;
export const NODE_H = 40;
const PAD_TOP = 10;

/** Node box as percentages of the width and pixels from the top. */
export function nodeBox(column: number, columns: number, row: number) {
  const colWidth = 100 / columns;
  return {
    leftPct: column * colWidth + colWidth * 0.1,
    widthPct: colWidth * 0.72,
    top: HEADER_H + row * ROW_H + PAD_TOP,
  };
}

export function treeHeight(rows: number): number {
  return HEADER_H + rows * ROW_H + PAD_TOP;
}
