export const NOTE_COLORS = ["yellow", "mint", "sky", "pink", "lavender", "graphite"] as const;
export type NoteColor = (typeof NOTE_COLORS)[number];

export const COLOR_NAMES: Record<NoteColor, string> = {
  yellow: "Amarillo",
  mint: "Verde menta",
  sky: "Azul cielo",
  pink: "Rosa",
  lavender: "Lavanda",
  graphite: "Gris oscuro",
};

/** Las fechas llegan como hora local sin zona: "2026-12-25T09:00". */
export interface Note {
  id: string;
  title: string;
  body: string;
  color: NoteColor;
  targetAt: string | null;
  status: "active" | "completed";
  pinned: boolean;
  floating: boolean;
  createdAt: string;
  updatedAt: string;
  nextReminderAt: string | null;
}

/** Un campo ausente no se toca; `targetAt: null` quita la fecha. */
export type NotePatch = Partial<
  Pick<Note, "title" | "body" | "color" | "targetAt" | "status" | "pinned">
>;

export interface Settings {
  daysBefore: number[];
  scheduleMode: "fixed" | "interval";
  times: string[];
  intervalHours: number;
  windowStart: string;
  windowEnd: string;
  notifyAtTarget: boolean;
  sound: boolean;
  snoozeEnabled: boolean;
  autostart: boolean;
}
