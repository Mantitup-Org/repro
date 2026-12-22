export interface Photo {
  id: string;
  title: string;
  takenAt: string;
  tags: string[];
}

export const photos: Photo[] = [
  { id: "p1", title: "Harbor at dawn", takenAt: "2026-03-02", tags: ["sea", "morning"] },
  { id: "p2", title: "Old bridge", takenAt: "2026-04-18", tags: ["city"] },
  { id: "p3", title: "Snowy pass", takenAt: "2026-01-09", tags: ["mountain", "winter"] },
];
