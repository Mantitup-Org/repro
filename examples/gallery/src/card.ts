import { formatDate } from "./dates";
import type { Photo } from "./photos";
import { tagList } from "./tags";

export function card(photo: Photo): string {
  return `
    <article class="card" id="${photo.id}">
      <h2>${photo.title}</h2>
      <time datetime="${photo.takenAt}">${formatDate(photo.takenAt)}</time>
      <p>${tagList(photo.tags)}</p>
    </article>`;
}
