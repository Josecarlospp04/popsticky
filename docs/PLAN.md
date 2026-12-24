# PopSticky: plan y decisiones

## Porciones (en orden)
1. Base Tauri v2 + React + TypeScript + Tailwind 4.
2. Motor de recordatorios puro (`reminders.rs`) con pruebas unitarias.
3. Persistencia JSON atómica y comandos.
4. Ventanas (panel, nota flotante, alerta), bandeja y worker de 30 s.
5. Interfaz: tablero, editor, nota flotante, alerta y configuración.
6. Workflow de Windows.

## Decisiones
- **Fechas en hora local sin zona.** "El viernes a las 9:00" es la hora del reloj del equipo, aunque cambie el horario.
- **Una nota tiene una lista de recordatorios**, sin límite: fechas concretas, semanales (uno o más días) y mensuales (en meses más cortos, el último día).
- **Los días de anticipación solo aplican a fechas concretas.** Los que se repiten avisan en su día y hora.
- **Las notas de la 0.1 se convierten al abrir** y el archivo anterior queda como `popsticky.v1.json`.
- **Registro de avisos: `acknowledgedUntil` por recordatorio.** Todo aviso anterior a esa marca está visto. Si el equipo estuvo apagado y un recordatorio perdió varios avisos, sale uno solo al volver. Responder o posponer uno no afecta a los demás de la nota.
- **La alerta no se cierra sin responder.** Solo con Entendido, Posponer o Completar. Si la app se cierra antes, el aviso vuelve al abrirla.
- **Una alerta a la vez**, siempre centrada en el monitor principal. La siguiente aparece al responder la actual.
- **"El mismo día" se respeta literalmente:** si la nota sigue activa después de su hora, los avisos restantes de ese día también salen.
- **Las ventanas se manejan desde Rust.** El frontend solo tiene permiso para leer estado y arrastrar, así que `capabilities/default.json` no necesita permisos de creación, centrado ni always-on-top.
- **`fijar`** pone la nota primero en el tablero y, si está flotando, la mantiene encima de las demás ventanas.
