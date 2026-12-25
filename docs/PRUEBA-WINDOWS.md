# Pruebas manuales de PopSticky 0.2.0 en Windows 11

Los resultados esperados salen de leer el código y la documentación del repo. **No se han ejecutado en Windows.** Lo que depende de Windows, del instalador o de GitHub y no se puede comprobar en el código va marcado como **(por confirmar)**.

Marca cada casilla solo si el resultado coincide. Si falla, anota debajo qué viste.

| Dato | Valor |
| --- | --- |
| Quién prueba | |
| Fecha | |
| Versión de Windows 11 | |
| Commit o ejecución de Actions | |
| Monitores y escala | |

## Antes de empezar

- La app instalada usa tus notas reales, en `%APPDATA%\com.popsticky.desktop`. `POPSTICKY_DATA_DIR` solo funciona en desarrollo.
- Si ya tienes notas, sal de la app y copia `popsticky.json` a otro sitio antes de probar.
- La app revisa los avisos cada 30 segundos: un aviso puede tardar hasta ese tiempo.
- Un recordatorio nuevo o editado no dispara horas que ya pasaron. Usa siempre horas **unos 3 minutos en el futuro**.
- No hace falta cambiar el reloj del equipo.
- Después de cada prueba de recordatorios, completa o borra la nota y restaura los ajustes que hayas cambiado.

## 1. Instalación

- [ ] **1.1 Descargar el instalador**
  - Pasos: en GitHub, abre **Actions** > **Compilar para Windows**, elige una ejecución correcta (o lánzala a mano) y descarga el artefacto.
  - Esperado: obtienes un instalador NSIS `.exe` de la versión 0.2.0. El nombre del artefacto y del archivo está **por confirmar**.

- [ ] **1.2 Aviso de SmartScreen**
  - Pasos: ejecuta el instalador.
  - Esperado: SmartScreen avisa la primera vez porque no está firmado. Los botones para continuar ("Más información" > "Ejecutar de todas formas") están **por confirmar**.

- [ ] **1.3 Instalar**
  - Pasos: completa el asistente.
  - Esperado: se instala solo para el usuario actual, en español o inglés. Que no pida permisos de administrador y que se muestre un selector de idioma está **por confirmar**.

- [ ] **1.4 Primer arranque**
  - Pasos: abre PopSticky.
  - Esperado: aparece el panel y un icono en la bandeja. Sin notas previas, el panel dice "No tienes notas activas. Crea una con «Nueva nota»." El acceso directo en el menú Inicio y que el icono quede visible o en los iconos ocultos están **por confirmar**.

## 2. Funciones principales

### Bandeja y ventana

- [ ] **2.1 Cerrar con la X**
  - Pasos: cierra el panel con la X.
  - Esperado: la ventana se oculta y el icono sigue en la bandeja.

- [ ] **2.2 Clic en la bandeja**
  - Pasos: clic izquierdo en el icono.
  - Esperado: se abre el panel.

- [ ] **2.3 Menú de la bandeja**
  - Pasos: clic derecho en el icono.
  - Esperado: "Nueva Nota Rápida", "Abrir Panel / Configuración" y "Salir por completo".

- [ ] **2.4 Nota rápida**
  - Pasos: elige "Nueva Nota Rápida".
  - Esperado: se abre una nota flotante vacía. Si la cierras sin escribir, se descarta.

- [ ] **2.5 Instancia única**
  - Pasos: con la app en la bandeja, ábrela otra vez desde Windows.
  - Esperado: se muestra el panel existente y no aparece un segundo icono.

- [ ] **2.6 Salir**
  - Pasos: elige "Salir por completo".
  - Esperado: desaparecen el icono y todas las ventanas.

### Notas

- [ ] **2.7 Crear y editar**
  - Pasos: pulsa "Nueva nota", escribe título y contenido y cierra el editor.
  - Esperado: la tarjeta muestra ambos textos. No hay botón de guardar.

- [ ] **2.8 Formas de cerrar el editor**
  - Pasos: edita una nota y ciérrala con la X, con `Esc` y con un clic fuera, una vez cada forma.
  - Esperado: las tres cierran el editor y conservan lo escrito.

- [ ] **2.9 Nota vacía**
  - Pasos: crea una nota y ciérrala sin escribir ni agregar recordatorios.
  - Esperado: la nota se descarta.

- [ ] **2.10 Colores**
  - Pasos: en el editor, prueba los seis colores (Amarillo, Verde menta, Azul cielo, Rosa, Lavanda, Gris oscuro).
  - Esperado: editor y tarjeta cambian de color. Que el texto se lea bien en todos está **por confirmar**.

- [ ] **2.11 Fijar**
  - Pasos: con dos o más notas sin fijar, pulsa la chincheta de una que no sea la primera.
  - Esperado: pasa al principio del tablero.

- [ ] **2.12 Completar y reactivar**
  - Pasos: completa una nota, abre "Completadas" y reactívala.
  - Esperado: pasa a "Completadas" y vuelve a "Activas". Los contadores se actualizan.

- [ ] **2.13 Borrar**
  - Pasos: pulsa la papelera y espera 5 segundos. Púlsala de nuevo y confirma con "¿Eliminar?".
  - Esperado: la primera confirmación caduca sola a los 4 segundos. La segunda borra la nota.

- [ ] **2.14 Buscar**
  - Pasos: busca una palabra del título, una del contenido (escrita en mayúsculas) y un texto inexistente.
  - Esperado: las dos primeras encuentran la nota. La tercera muestra `Ninguna nota contiene "…".`

### Notas flotantes

- [ ] **2.15 Abrir, mover y redimensionar**
  - Pasos: pulsa "Abrir como nota flotante", arrástrala por la barra superior y cambia su tamaño.
  - Esperado: se abre sin barra de título de Windows ni botón en la barra de tareas y se puede mover. Que se pueda redimensionar desde los bordes está **por confirmar**.

- [ ] **2.16 Mantener encima**
  - Pasos: activa "Mantener encima" y haz clic en otra aplicación. Desactívalo y repite.
  - Esperado: activado, la nota queda por delante. Desactivado, la otra ventana la tapa.

- [ ] **2.17 Sincronización**
  - Pasos: edita texto y color en la nota flotante, con el panel abierto.
  - Esperado: la tarjeta del panel se actualiza.

- [ ] **2.18 Cerrar y Alt+F4**
  - Pasos: escribe en la nota flotante y ciérrala enseguida con su X. Ábrela otra vez y repite con `Alt+F4`.
  - Esperado: la nota sigue en el tablero con todo el texto.

## 3. Recordatorios

Valores por defecto: avisar 3 días antes, 1 día antes y el mismo día, a las 09:00 y 16:00, más la hora exacta. Sonido y posponer activados.

"El mismo día" se aplica literalmente: si una nota de fecha sigue activa, las horas restantes de ese día también avisan.

### Tipos de recordatorio

- [ ] **3.1 Fecha concreta**
  - Pasos: agrega "Fecha" con la hora actual + 3 minutos y espera.
  - Esperado: el editor muestra "Próximo aviso: …" y a esa hora aparece la alerta.

- [ ] **3.2 Semanal**
  - Pasos: agrega "Cada semana", deja marcado solo el día de hoy y pon la hora + 3 minutos. Intenta desmarcar ese día.
  - Esperado: el último día no se puede desmarcar. La alerta aparece con "Cada <día>" y no ofrece "Completar".

- [ ] **3.3 Mensual**
  - Pasos: agrega "Cada mes" con el día de hoy y la hora + 3 minutos.
  - Esperado: la alerta aparece con "El día N de cada mes".

- [ ] **3.4 Mes corto**
  - Pasos: agrega "Cada mes" con el día 31.
  - Esperado: aparece "En meses más cortos, el último día." Si el mes actual tiene menos de 31 días y aún no ha llegado su último aviso, "Próximo aviso" señala el último día del mes.

- [ ] **3.5 Varios en una nota**
  - Pasos: agrega dos recordatorios de fecha, a + 3 y + 8 minutos. Responde al primero con "Entendido".
  - Esperado: la tarjeta indica "2 avisos" y el segundo sale a su hora. La alerta no ofrece "Completar".

- [ ] **3.6 Quitar**
  - Pasos: quita con la X un recordatorio antes de su hora.
  - Esperado: ese aviso no sale.

- [ ] **3.7 Fecha pasada**
  - Pasos: en una nota nueva, agrega una fecha de ayer.
  - Esperado: no salta ninguna alerta y el editor dice "No quedan avisos: todas las fechas ya pasaron."

### Configuración

- [ ] **3.8 Días de anticipación**
  - Pasos: en Configuración, deja solo "1 día antes" y cambia una de las horas a + 3 minutos. Crea una nota con fecha de mañana.
  - Esperado: la alerta sale hoy a esa hora, con la fecha de mañana.

- [ ] **3.9 Cada cierto tiempo**
  - Pasos: deja solo "El mismo día" (agrega "0" días antes si falta). Elige "Cada cierto tiempo", "Cada 1 hora", "Desde" = hora actual + 3 minutos y "Hasta" posterior. Crea una nota con fecha de hoy, varias horas más tarde.
  - Esperado: sale una alerta a la hora de "Desde".

- [ ] **3.10 Reglas sin avisos**
  - Pasos: quita todos los días y desactiva "Avisar también a la hora exacta de la nota". Crea una nota con fecha a + 3 minutos.
  - Esperado: Configuración muestra "Con estas reglas no saldrá ningún aviso…" y no salta ninguna alerta.

- [ ] **3.11 Franja no válida**
  - Pasos: en "Cada cierto tiempo", pon "Hasta" antes que "Desde" y sal del campo.
  - Esperado: "No se guardó: La franja debe terminar después de empezar" y vuelve el valor anterior.

- [ ] **3.12 Cambiar ajustes no dispara horas pasadas**
  - Pasos: con una nota activa de fecha de hoy, más tarde, cambia una hora de aviso a una que ya pasó.
  - Esperado: no salta ninguna alerta por esa hora.

### La alerta

- [ ] **3.13 Posición y foco**
  - Pasos: provoca una alerta mientras escribes en otra aplicación, idealmente con dos monitores.
  - Esperado: sale centrada en el monitor principal y encima de todo. Que reciba el foco, o que Windows solo haga parpadear la barra de tareas, está **por confirmar**.

- [ ] **3.14 No se cierra sin responder**
  - Pasos: pulsa `Alt+F4`. Después `Win+D` y espera 30 segundos.
  - Esperado: `Alt+F4` no la cierra. Tras `Win+D` vuelve a aparecer (comportamiento en Windows **por confirmar**).

- [ ] **3.15 Enter no responde solo**
  - Pasos: al salir la alerta, pulsa `Enter` sin hacer clic antes.
  - Esperado: la alerta sigue abierta.

- [ ] **3.16 Sonido**
  - Pasos: provoca una alerta con el sonido activado y otra desactivado.
  - Esperado: campanada de dos notas solo con el sonido activado. Que Windows permita reproducirla sin haber hecho clic está **por confirmar**.

- [ ] **3.17 Entendido**
  - Pasos: pulsa "Entendido".
  - Esperado: se cierra y ese aviso no vuelve. La nota sigue activa.

- [ ] **3.18 Posponer 15 min**
  - Pasos: pulsa "Posponer 15 min" y espera.
  - Esperado: la alerta vuelve unos 15 minutos después.

- [ ] **3.19 Posponer 1 hora**
  - Pasos: pulsa "Posponer 1 hora" y mira "Próximo aviso" en el editor.
  - Esperado: es como máximo una hora después (antes si hay otro aviso previsto).

- [ ] **3.20 Desactivar posponer**
  - Pasos: desactiva "Permitir posponer 15 min o 1 hora" y provoca una alerta.
  - Esperado: no aparecen los botones de posponer.

- [ ] **3.21 Completar desde la alerta**
  - Pasos: en una nota con un solo recordatorio de fecha, pulsa "Completar".
  - Esperado: la alerta se cierra y la nota pasa a "Completadas", sin más avisos.

- [ ] **3.22 Una alerta a la vez**
  - Pasos: crea dos notas con la misma hora.
  - Esperado: sale una alerta y, al responderla, la otra.

- [ ] **3.23 Aviso pendiente al salir**
  - Pasos: con una alerta abierta, elige "Salir por completo" y abre la app de nuevo.
  - Esperado: la alerta vuelve. Que el menú de la bandeja se pueda usar con la alerta delante está **por confirmar**.

- [ ] **3.24 Avisos perdidos**
  - Pasos: deja solo "El mismo día", pon dos horas de aviso a + 3 y + 5 minutos y crea una nota de fecha de hoy, varias horas más tarde. Sal de la app, espera a que pasen ambas y ábrela.
  - Esperado: sale una sola alerta, no dos.

- [ ] **3.25 Tras suspender el equipo**
  - Pasos: programa un aviso, suspende Windows hasta pasada la hora y reanuda.
  - Esperado: la alerta sale poco después de reanudar (**por confirmar**).

## 4. Persistencia e inicio

- [ ] **4.1 Salir y volver a abrir**
  - Pasos: crea notas con distintos colores, chincheta y recordatorios, y completa una. Cambia algún ajuste. Sal y abre de nuevo.
  - Esperado: todo se conserva.

- [ ] **4.2 Notas flotantes**
  - Pasos: deja dos flotantes movidas y redimensionadas. Sal y abre de nuevo.
  - Esperado: reaparecen en la misma posición y tamaño.

- [ ] **4.3 Monitor desconectado**
  - Pasos: deja una flotante en el segundo monitor, sal, desconéctalo y abre la app.
  - Esperado: la nota aparece en un monitor conectado. El lugar exacto está **por confirmar**.

- [ ] **4.4 Posponer sobrevive al reinicio**
  - Pasos: pospón 15 minutos, sal y abre de nuevo.
  - Esperado: la alerta vuelve a la hora pospuesta, o al abrir si ya pasó.

- [ ] **4.5 Reiniciar Windows**
  - Pasos: con notas guardadas, reinicia el equipo y abre PopSticky.
  - Esperado: notas y ajustes intactos.

- [ ] **4.6 Inicio automático**
  - Pasos: deja una nota flotante abierta, activa "Abrir PopSticky al iniciar sesión" y reinicia.
  - Esperado: la app arranca en la bandeja sin mostrar el panel y la flotante reaparece.

- [ ] **4.7 Desactivar el inicio desde Windows**
  - Pasos: con la opción activada, desactívala en el Administrador de tareas y vuelve a abrir Configuración.
  - Esperado: la casilla aparece desmarcada (**por confirmar**).

- [ ] **4.8 Archivo dañado**
  - Pasos: sal de la app, guarda una copia de `popsticky.json`, sustituye su contenido por `esto no es json` y ábrela.
  - Esperado: el panel abre sin notas, avisa "No se pudieron leer tus notas guardadas…" y el archivo anterior queda como `popsticky.dañado-<fecha>-<hora>.json`. Sal y restaura tu copia al terminar.

## 5. Actualizar desde 0.1.0

La etiqueta `v0.1.0` existe en el repo. Que su instalador siga disponible para descargar está **por confirmar**.

- [ ] **5.1 Conversión de notas**
  - Pasos: guarda aparte tu carpeta de datos y empieza sin ella. Instala la 0.1.0 y crea dos notas, una con fecha futura y otra sin fecha. Sal e instala la 0.2.0 encima.
  - Esperado: ambas notas siguen ahí, la primera con un recordatorio "Fecha" igual a la original. En la carpeta de datos aparece `popsticky.v1.json`. Que el instalador actualice sin desinstalar antes está **por confirmar**.
