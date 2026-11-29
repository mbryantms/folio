import { describe, expect, it } from "vitest";

import { packIntoRows } from "@/components/markers/MarkersList";

const width = (row: { items: { width: number }[] }, gap: number) =>
  row.items.reduce((s, it) => s + it.width, 0) + (row.items.length - 1) * gap;

describe("packIntoRows", () => {
  // 350px is the content column on the iPhone Duo's cover screen (382px
  // wide): a wide panel highlight made a tile 383px wide and the whole
  // Bookmarks page scrolled sideways.
  it("never lays a row out wider than the container", () => {
    const items = [
      { id: "a", aspect: 4.2 },
      { id: "b", aspect: 0.7 },
      { id: "c", aspect: 3.1 },
      { id: "d", aspect: 2.6 },
    ];
    for (const container of [350, 300, 434, 600]) {
      for (const row of packIntoRows(items, container, 180, 8)) {
        expect(width(row, 8)).toBeLessThanOrEqual(container + 0.01);
      }
    }
  });

  it("keeps a short trailing row at the target height", () => {
    const rows = packIntoRows([{ id: "a", aspect: 0.7 }], 350, 180, 8);
    expect(rows).toHaveLength(1);
    expect(rows[0]!.rowHeight).toBe(180);
  });
});
