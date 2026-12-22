import { nanoid } from "nanoid";
import { allTags } from "./tags";
import type { Photo } from "./photos";

export function filterBar(photos: Photo[]): string {
  const id = nanoid(6);
  const options = allTags(photos.map((p) => p.tags))
    .map((tag) => `<option value="${tag}">${tag}</option>`)
    .join("");
  return `<label for="${id}">Tag</label><select id="${id}"><option value="">All</option>${options}</select>`;
}
