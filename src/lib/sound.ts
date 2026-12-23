let played = false;

/** Campanada suave de dos notas. Generada aquí para no depender de un archivo. */
export async function chime() {
  if (played) return; // Una sola vez por ventana, aunque React monte dos veces en desarrollo.
  played = true;
  const ctx = new AudioContext();
  if (ctx.state === "suspended") await ctx.resume();
  [659.25, 880].forEach((frequency, i) => {
    const start = ctx.currentTime + i * 0.22;
    const osc = ctx.createOscillator();
    const gain = ctx.createGain();
    osc.type = "sine";
    osc.frequency.value = frequency;
    gain.gain.setValueAtTime(0.0001, start);
    gain.gain.exponentialRampToValueAtTime(0.18, start + 0.03);
    gain.gain.exponentialRampToValueAtTime(0.0001, start + 1.3);
    osc.connect(gain).connect(ctx.destination);
    osc.start(start);
    osc.stop(start + 1.4);
  });
}
