export interface Box {
  x: number;
  y: number;
  width: number;
  height: number;
}

/**
 * Fill `box` with one tile for each value, so that a tile's area is its share
 * of the total. This is the "squarified" layout, which keeps tiles close to
 * square. The tiles come back in the order of `values`.
 */
export function treemap(values: readonly number[], box: Box): Box[] {
  const total = values.reduce((sum, value) => sum + value, 0);
  const scale = (box.width * box.height) / total;
  const queue = values
    .map((value, index) => ({ index, area: value * scale }))
    .sort((a, b) => b.area - a.area);
  const tiles: Box[] = [];
  let { x, y, width, height } = box;

  while (queue.length > 0) {
    const side = Math.min(width, height);
    const row = [queue.shift()!];
    let sum = row[0].area;
    // The row is sorted, so its first and last tiles are the most stretched.
    const worst = (last: number, area: number) =>
      Math.max((side ** 2 * row[0].area) / area ** 2, area ** 2 / (side ** 2 * last));
    while (queue.length > 0 && worst(queue[0].area, sum + queue[0].area) <= worst(row.at(-1)!.area, sum)) {
      row.push(queue.shift()!);
      sum += row.at(-1)!.area;
    }

    const depth = sum / side;
    let offset = 0;
    for (const { index, area } of row) {
      const length = area / depth;
      tiles[index] =
        width >= height
          ? { x, y: y + offset, width: depth, height: length }
          : { x: x + offset, y, width: length, height: depth };
      offset += length;
    }
    if (width >= height) {
      x += depth;
      width -= depth;
    } else {
      y += depth;
      height -= depth;
    }
  }
  return tiles;
}
