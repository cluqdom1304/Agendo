# BLOCKERS.md — Bloqueos y decisiones pendientes

El agente registra aquí cualquier bloqueo, ambigüedad de producto o test que no puede pasar por causa externa. Cada entrada incluye causa, intentos realizados y opciones. Un humano cierra la entrada escribiendo la resolución y la fecha.

**Formato de entrada:**

```markdown
## B-XX — Título corto
- **Fecha:** AAAA-MM-DD
- **Tarea afectada:** F?-??
- **Tipo:** BLOQUEO_TECNICO | DECISION_PRODUCTO | ENTORNO | TEST_EXTERNO
- **Causa:**
- **Intentos:**
- **Opciones:** 1) … 2) …
- **Recomendación del agente:**
- **Estado:** ABIERTO | RESUELTO
- **Resolución humana:**
```

---

## Abiertos

## B-01 — Acción "Marcar como hecha" en notificaciones
- **Fecha:** 2026-10-31
- **Tarea afectada:** F4-05
- **Tipo:** DECISION_PRODUCTO
- **Causa:** la especificación la menciona como deseable, pero depende de la compatibilidad de `tauri-plugin-notification` con acciones en Windows 11, que solo puede confirmarse en una máquina real.
- **Opciones:**
  1. Incluirla en v1 si la versión del plugin la soporta; si no, abrir la app en la tarea.
  2. Posponerla a v2 y en v1 solo abrir la app en la tarea.
- **Recomendación del agente:** opción 2. Reduce riesgo en el worker de notificaciones, que es la parte más crítica de la fase 4.
- **Estado:** RESUELTO
- **Resolución humana:** añadir para la v2, por ahora no se hace en v1.

## B-02 — Formato de exportación además de `.sqlite`
- **Fecha:** 2026-10-31
- **Tarea afectada:** F6-04
- **Tipo:** DECISION_PRODUCTO
- **Causa:** la especificación solo exige copia `.sqlite`. No está claro si el usuario necesita un formato legible.
- **Opciones:**
  1. Solo `.sqlite` (copia completa y restaurable).
  2. `.sqlite` más exportación JSON (legible y portable, sin restauración directa en v1).
- **Recomendación del agente:** opción 1 para v1. Añadir JSON en v2 si se pide.
- **Estado:** RESUELTO
- **Resolución humana:** Por ahora, solo .sqlite, permitir importación en la app de este tipo de archivos para v1.

## B-03 — Tareas completadas dentro de POR HACER
- **Fecha:** 2026-10-31
- **Tarea afectada:** F1-05 (implementada con la opción 1), F2-03, F2-05
- **Tipo:** DECISION_PRODUCTO
- **Causa:** D-05 y F-05 definen la subsección "Completadas" al final del bloque de cada **día** de AGENDA, pero no dicen qué ocurre con una tarea completada que no tiene fecha (sección POR HACER, que solo se ordena por `position`).
- **Opciones:**
  1. POR HACER también termina con una subsección "Completadas", ordenada por `completed_at` ascendente, igual que un día.
  2. Las completadas sin fecha conservan su `position` entre las pendientes.
- **Recomendación del agente:** opción 1 (misma regla en todos los bloques; evita que una tarea hecha siga mezclada con las pendientes). Es la que implementa `domain::ordering::sort_todo`; cambiarla solo toca esa función y su test de tabla. El trabajo continúa con la opción 1 hasta que un humano decida.
- **Estado:** RESUELTO
- **Resolución humana:** Cuando una tarea sin fecha se complete, ajustar la fecha (y hora si procede) al momento que se ha marcado como completada, añadiendola como completada en el día correspondiente.

## B-04 — Hora de fin al crear arrastrando un tramo
- **Fecha:** 2026-11-09
- **Tarea afectada:** F5-03 (implementada con la opción 1)
- **Tipo:** DECISION_PRODUCTO
- **Causa:** F-11 habla de arrastrar un «tramo horario», pero el esquema (SPEC §5.2) solo tiene `due_time`; no hay hora de fin ni duración.
- **Opciones:**
  1. Guardar solo la hora de inicio del tramo; el arrastre sirve para elegirla y los bloques ocupan 30 min visuales.
  2. Migración nueva (`due_end_time` o duración) y bloques con su altura real; afecta a validación, DTO, ordenación y recordatorios.
- **Recomendación del agente:** opción 1 en v1 (no toca el modelo de datos); pasar a la 2 si se necesitan eventos con duración.
- **Estado:** RESUELTO
- **Resolución humana:** 2026-11-09, a petición del usuario: opción 2 (duración, ver D-33).

## B-05 — Tareas recurrentes: qué ocurre al completar y qué reglas se admiten
- **Fecha:** 2026-11-16
- **Tarea afectada:** F13-05
- **Tipo:** DECISION_PRODUCTO
- **Causa:** D-07 solo reserva la columna `tasks.rrule`; no define el comportamiento. La recurrencia afecta a completar, a la ordenación, a los avisos (D-32 ya repite avisos sueltos) y a la papelera, y el resultado cambia lo que ve el usuario.
- **Intentos:** revisado el esquema (`rrule TEXT NULL` desde la 001), D-07 y D-32 (avisos periódicos). No hay ninguna regla escrita sobre completar una tarea repetida.
- **Opciones:**
  1. **Siguiente ocurrencia (recomendada):** al completar una tarea repetida, esa tarea queda hecha (historial) y se crea otra igual con la fecha siguiente. Reglas: cada N días/semanas/meses/años (con días de la semana opcionales para semanal), `rrule` guardado como un subconjunto de RFC 5545 (`FREQ`, `INTERVAL`, `BYDAY`, `COUNT`, `UNTIL`). Avisos relativos a la fecha se recalculan en la nueva; los de hora fija no se copian.
  2. **Misma tarea que avanza:** al completar, la tarea no se marca hecha: su fecha salta a la siguiente ocurrencia. Más simple de modelar (una fila), pero no deja historial de lo hecho y «Completadas» no refleja nada.
- **Recomendación del agente:** opción 1, con migración nueva para la regla (usa `rrule`, sin tocar datos) y el cálculo de la siguiente ocurrencia en `domain/` con tests de calendario (fin de mes, años bisiestos, cambio horario).
- **Estado:** RESUELTO
- **Resolución humana:** Implementar opción 1. (2026-11-16; implementada en F13-05 sin `COUNT` ni `BYDAY`.)

---

## Resueltos

## B-09 — Un solo nombre para las tareas sin fecha
- **Fecha:** 2027-01-01
- **Tarea afectada:** ninguna (propuesta del análisis UI/UX, UI-6)
- **Tipo:** DECISION_PRODUCTO
- **Causa:** lo mismo se llama «Por hacer» en Tareas, «Sin fecha» en el filtro y «Bandeja de entrada» en el panel; Notas tiene además otra «Bandeja de entrada» distinta.
- **Opciones:**
  1. Llamarlo «Sin fecha» en todas partes y dejar «Bandeja de entrada» solo para Notas.
  2. Dejar los nombres actuales.
- **Recomendación del agente:** opción 1.
- **Estado:** RESUELTO
- **Resolución humana:** «haz los cambios que creas convenientes» (2027-01-01): opción 1. Ver D-112.

## B-10 — Formulario de tarea más corto
- **Fecha:** 2027-01-01
- **Tarea afectada:** ninguna (propuesta del análisis UI/UX, UI-6)
- **Tipo:** DECISION_PRODUCTO
- **Causa:** «Nueva tarea» muestra todos los campos a la vez y hay que desplazarse para verlos.
- **Opciones:**
  1. Mostrar título, fecha, hora y etiqueta; el resto en «Más opciones», abierto si ya tiene datos.
  2. Dejarlo completo.
- **Recomendación del agente:** opción 1.
- **Estado:** RESUELTO
- **Resolución humana:** «haz los cambios que creas convenientes» (2027-01-01): opción 1. Ver D-112.

## B-11 — Menos secciones en la barra lateral
- **Fecha:** 2027-01-01
- **Tarea afectada:** ninguna (propuesta del análisis UI/UX, UI-6)
- **Tipo:** DECISION_PRODUCTO
- **Causa:** hay ocho, y Eventos repite lo que ya muestran Calendario y Próximas.
- **Opciones:**
  1. Quitar Eventos de la barra y dejarlo accesible desde Calendario y la paleta.
  2. Mantener las ocho.
- **Recomendación del agente:** opción 1, después de B-09 y B-10.
- **Estado:** RESUELTO
- **Resolución humana:** «haz los cambios que creas convenientes» (2027-01-01): opción 1. Ver D-112.

## B-08 — Nombre propio en el identificador y en lo ya publicado
- **Fecha:** 2026-12-21
- **Tarea afectada:** publicación de la 3.2
- **Tipo:** DECISION_PRODUCTO
- **Causa:** el identificador de la aplicación (`tauri.conf.json`) contiene un nombre de pila y da nombre a la carpeta de datos. El historial, las etiquetas y los instaladores ya publicados contienen además nombre, correo y rutas.
- **Opciones:**
  1. Identificador: cambiarlo con una migración que copie los datos a la carpeta nueva y conserve la antigua. Publicado: retirar los instaladores antiguos y reescribir el historial (exige `push --force` y mover etiquetas, hoy prohibidos).
  2. Dejar ambos como están.
- **Recomendación del agente:** cambiar el identificador antes de la 3.2 y retirar los instaladores antiguos; reescribir el historial solo si el correo preocupa.
- **Estado:** RESUELTO
- **Resolución humana:** 2026-12-21: cambiar el identificador (D-109); retirar los instaladores anteriores cuando la 3.2.0 esté publicada; no reescribir el historial.

## B-06 — Avisos con la ventana cerrada
- **Fecha:** 2026-12-21
- **Tarea afectada:** auditoría 3.2
- **Tipo:** DECISION_PRODUCTO
- **Causa:** el planificador vive en el proceso: al cerrar la ventana no suena nada hasta volver a abrir (se recuperan los de las últimas 24 h).
- **Opciones:**
  1. Cerrar deja la aplicación en la bandeja del sistema, con «Salir» en su menú y un ajuste para desactivarlo.
  2. Dejarlo como está y avisarlo en Ajustes.
- **Recomendación del agente:** opción 1.
- **Estado:** RESUELTO
- **Resolución humana:** 2026-12-21: opción 1, el usuario delegó la decisión. Hecho en D-105.

## B-07 — Orden de la agenda y copia automática por defecto
- **Fecha:** 2026-12-21
- **Tarea afectada:** auditoría 3.2
- **Tipo:** DECISION_PRODUCTO
- **Causa:** F-04 ordena los días de más lejano a más antiguo, así que hoy queda por debajo; y la copia automática (D-61) viene desactivada.
- **Opciones:**
  1. Hoy primero, luego lo siguiente y lo pasado plegado; copia semanal activada por defecto.
  2. Dejar ambas como están.
- **Recomendación del agente:** opción 1.
- **Estado:** RESUELTO
- **Resolución humana:** 2026-12-21: opción 1, el usuario delegó la decisión. Hecho en D-106 y D-107.

(ninguno)
