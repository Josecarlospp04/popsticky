const MINUTE = 60_000;
const HOUR = 60 * MINUTE;

const plural = (n: number, one: string, many: string) => `${n} ${n === 1 ? one : many}`;

function calendarDays(from: Date, to: Date) {
  // Se redondea porque un día con cambio de horario dura 23 o 25 horas.
  const start = (d: Date) => new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime();
  return Math.round((start(to) - start(from)) / (24 * HOUR));
}

function duration(ms: number, days: number): { text: string; singular: boolean } {
  if (days >= 1 && ms >= 12 * HOUR) return { text: plural(days, "día", "días"), singular: days === 1 };
  const minutes = Math.max(1, Math.round(ms / MINUTE));
  if (minutes < 60) return { text: plural(minutes, "minuto", "minutos"), singular: minutes === 1 };
  const h = Math.floor(minutes / 60);
  const m = minutes % 60;
  return { text: m ? `${h} h ${m} min` : plural(h, "hora", "horas"), singular: h === 1 && !m };
}

/** "Falta 1 día", "Faltan 2 h 15 min", "Es ahora", "Venció hace 3 días". */
export function countdown(target: string, now: Date): string {
  const at = new Date(target);
  const diff = at.getTime() - now.getTime();
  if (Math.abs(diff) < MINUTE) return "Es ahora";
  if (diff > 0) {
    const { text, singular } = duration(diff, calendarDays(now, at));
    return `${singular ? "Falta" : "Faltan"} ${text}`;
  }
  return `Venció hace ${duration(-diff, calendarDays(at, now)).text}`;
}

const sameYear = new Intl.DateTimeFormat("es", {
  weekday: "short", day: "numeric", month: "short", hour: "2-digit", minute: "2-digit",
});
const otherYear = new Intl.DateTimeFormat("es", {
  day: "numeric", month: "short", year: "numeric", hour: "2-digit", minute: "2-digit",
});

export function formatDate(value: string, now: Date): string {
  const d = new Date(value);
  return (d.getFullYear() === now.getFullYear() ? sameYear : otherYear).format(d);
}

/** Formato de `<input type="datetime-local">`, en hora local. */
export function toInputValue(d: Date): string {
  const p = (n: number) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}T${p(d.getHours())}:${p(d.getMinutes())}`;
}

export function inDays(days: number, hour: number, now: Date): string {
  return toInputValue(new Date(now.getFullYear(), now.getMonth(), now.getDate() + days, hour));
}
