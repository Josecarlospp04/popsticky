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

/** Los días de la semana van de 1 (lunes) a 7 (domingo). */
export type Rule =
  | { kind: "once"; at: string }
  | { kind: "weekly"; weekdays: number[]; time: string }
  | { kind: "monthly"; day: number; time: string };

export type Reminder = Rule & { id: string };

/** Aviso sin responder. `target` es la fecha de la que avisa. */
export interface Due {
  at: string;
  target: string;
  reminder: Reminder;
}

/** Las fechas llegan como hora local sin zona: "2026-12-25T09:00". */
export interface Note {
  id: string;
  title: string;
  body: string;
  color: NoteColor;
  reminders: Reminder[];
  status: "active" | "completed";
  pinned: boolean;
  floating: boolean;
  createdAt: string;
  updatedAt: string;
  nextReminderAt: string | null;
  /** La próxima fecha o, si todas pasaron, la última. */
  nextTargetAt: string | null;
  due: Due | null;
}

/** Un campo ausente no se toca; `reminders` reemplaza la lista completa. */
export type NotePatch = Partial<
  Pick<Note, "title" | "body" | "color" | "reminders" | "status" | "pinned">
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
