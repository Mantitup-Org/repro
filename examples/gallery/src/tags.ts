export function tagList(tags: string[]): string {
  return tags.map((tag) => `<span class="tag">#${tag}</span>`).join(" ");
}

export function allTags(groups: string[][]): string[] {
  return [...new Set(groups.flat())].sort();
}
