# Auditoría previa a la 3.2 (2026-12-21)

Hecha sobre la 3.1.1 con la aplicación real en Windows 11 (WebView2 159), datos ficticios y una carpeta temporal (`MIAGENDA_DATA_DIR`). Cada fallo de la tabla 1 se reprodujo o se leyó en el código; se indica cuál. Rama: `auditoria-3.2`.

## 1. Fallos encontrados y corregidos

| ID | Fallo | Comprobación | Arreglo |
|----|-------|--------------|---------|
| U-1 | «Hoy» se ensancha con un título largo: 925 px de contenido en 540, con barra horizontal y botones fuera de la ventana | Reproducido a 1100×720 | Columnas `minmax(0, 1fr)`; 0 px de desborde en las 8 vistas a 1100×720 y 720×480 |
| U-2 | Seleccionar texto en un diálogo y soltar fuera lo cierra y se pierde lo escrito | Reproducido | Solo cierra si la pulsación empezó en el fondo |
| U-3 | `Ctrl+N` no hace nada en Hoy, Próximas, Eventos, Hábitos ni Resumen | Reproducido | Crea lo mismo que el botón «nuevo» de la sección |
| U-4 | Borrar una tarea fuera de Tareas o Calendario no ofrece «Deshacer», ni se ven sus errores | Código | El aviso sale en todas las secciones |
| U-5 | Avisos de distintas vistas en la misma posición: uno tapa a otro | Código | Pila única de avisos; los errores usan `role="alert"` |
| U-6 | Las tareas de «Hoy» no tienen menú contextual | Reproducido | Tienen el de cualquier tarea |
| U-7 | «Añadir aviso…» desde el menú, fuera de la lista, abre un panel que no se ve | Código | Decide por sección y no por modo |
| U-8 | Al restaurar una copia, eventos, hábitos, enfoque y ajustes siguen mostrando lo anterior | Código | Se recargan |
| U-9 | «Tareas» dice «2 pendientes» con 9 abiertas | Reproducido | Cuenta también las que tienen fecha |
| U-10 | El periodo del calendario se corta («21/12/2026…») con el tamaño por defecto | Reproducido | Se lee entero; «Hoy ‹ ›» pasa a su lado |
| U-11 | `lang="en"` y título de la plantilla de Tauri: un lector de pantalla lee el español como inglés | Reproducido | `lang="es"`, «Agendo» |
| B-1 | Se pueden abrir dos instancias sobre la misma base: avisos repetidos y dos planificadores | Reproducido (dos procesos) | Instancia única (D-104) |
| B-2 | Con la base dañada la aplicación muere sin ventana, mensaje ni registro | Reproducido | Diálogo con motivo y carpeta, y línea en `agendo.log` |
| B-3 | Un pánico en una vuelta del planificador apaga los avisos hasta reiniciar | Código | Sigue con espera creciente; con test |
| B-4 | Los fallos al limpiar adjuntos o recuperar el enfoque se ignoran | Código | Se registran |
| S-1 | 5 avisos de seguridad en dependencias de Rust; uno desborda la pila de `serde_json` con datos ajenos, y la app importa archivos | `cargo audit` | Actualizadas: 0 vulnerabilidades |

> **Después de la auditoría** se hicieron la bandeja (D-105), la copia semanal (D-106), el orden de Tareas (D-107), los chips estrechos del calendario, la licencia y la página de `site/`. Las propuestas de abajo se conservan como se escribieron.

## 2. Renovación de la interfaz

El sistema visual (D-101) es coherente y no conviene rehacerlo. Lo que falla es la jerarquía de la información.

**Hecho:** sección «Vencidas» en Hoy (cinco, con acceso al resto), día de la semana junto a cada fecha en Tareas (la fecha sigue en `DD/MM/YYYY`), cabecera del calendario reagrupada, sin hueco vacío en Resumen y título de Notas alineado.

**Propuesto, pendiente de tu decisión:**
1. **Orden de la agenda.** Tareas pone arriba lo más lejano (F-04) y hoy queda debajo del pliegue. Propuesta: hoy primero, luego lo siguiente, lo pasado plegado. Cambia la especificación.
2. **Ocho secciones que se solapan.** Próximas, Tareas y Eventos son tres listas de lo mismo. Propuesta: Eventos como filtro de Próximas.
3. **Bloques del calendario.** En columnas estrechas el chip de etiqueta sale cortado; ocultarlo por debajo de cierto alto y ancho.
4. **Bandeja plegada** por debajo de unos 1200 px: hoy deja 65 px por día en Semana.

## 3. Backend

**Bien:** SQL parametrizado, migraciones transaccionales, lectores separados, copias atómicas y validadas, importaciones acotadas, permisos mínimos, CSP estricta y sin red. 581 tests de biblioteca.

**Medido por primera vez (release, 5 arranques, `npm run measure`):**

| | Límite | Resultado |
|---|---|---|
| N-01 ventana visible | 200 ms | mediana 28 ms, peor 125 ms |
| N-02 proceso principal | 40 MB | 36,1 MB |
| Total con WebView2 | — | 440 MB (suma de procesos; cuenta varias veces la memoria compartida) |

N-01 mide la ventana, no el primer contenido pintado.

**Pendiente:**
- La copia automática viene desactivada. Con los datos solo en este equipo, debería venir activada.
- Con la ventana cerrada no hay avisos: no hay icono de bandeja (B-06 de `BLOCKERS.md`).
- `chrono` figura como no mantenida (RUSTSEC-2026-0543). Sin urgencia: su uso está casi todo en `domain/dates.rs`.
- Las alertas de npm que quedan son de herramientas de desarrollo (WebdriverIO, ESLint); `npm audit --omit=dev` da 0.

## 4. Repositorio y CI

No había CI: la batería dependía de ejecutarla a mano. `.github/workflows/ci.yml` la ejecuta en cada push a `main` y en cada PR: interfaz en Linux y Rust en Windows, que es donde se compila el código nativo. **No se ha ejecutado en GitHub todavía.** No publica versiones: eso sigue en CLAUDE.md §10.

GitHub no reconoce la licencia («Other») porque `LICENSE.md` es una traducción. Propuesta: `LICENSE` con el texto MIT original y la traducción aparte.

## 5. Plan de la página en GitHub Pages

- **Dirección:** `https://cluqdom1304.github.io/Agendo/`.
- **Tecnología:** HTML y CSS a mano en `site/`, sin framework, analítica, cookies ni fuentes externas. La página tiene que cumplir lo que la aplicación promete.
- **Mensaje:** «Tu agenda y tus apuntes, solo en tu equipo.»
- **Contenido:** 1) titular, captura y botón de descarga; 2) tres pruebas: sin cuenta, sin red, código abierto; 3) recorrido con capturas: Hoy, Calendario, Notas, lenguaje natural; 4) privacidad: dónde están los datos y cómo llevárselos; 5) requisitos, preguntas y enlace al código.
- **Pasos:**
  1. Texto y maqueta para tu visto bueno.
  2. `site/` con tema claro y oscuro, imagen para redes y capturas con datos ficticios (ya hay tres en `site/img/`).
  3. Workflow de Pages, solo con cambios en `site/`.
  4. Activar Pages (origen: GitHub Actions) y poner la dirección, la descripción y los temas del repositorio.
  5. Difusión: ficha en `winget`.
- **Antes de promocionar:** los instaladores no están firmados y SmartScreen avisará. O se firma, o la página lo explica y publica el SHA-256.
- **Decisiones tuyas:** idioma (español, o también inglés, aunque la aplicación solo está en español) y firma.

## 6. ¿Migrar todo a Rust?

**Recomendación: no.** El backend ya es Rust (32 000 líneas con tests). Quedaría por reescribir la interfaz: 33 000 líneas de Svelte y TypeScript, más 13 800 de tests.

| Opción | Gana | Pierde |
|---|---|---|
| A. Leptos o Dioxus sobre WebView | Un solo lenguaje, tipos sin contrato IPC duplicado | Reescritura completa; sigue WebView2 y su memoria; TipTap seguiría siendo JS |
| B. Interfaz nativa (Slint, egui, Iced, GPUI) | Se va WebView2, que es casi toda la memoria | Todo lo anterior, más editor, accesibilidad, IME y CSS |
| C. Seguir con Tauri y Svelte | Nada que reescribir | Los 440 MB |

**Lo que decide es el editor de notas:** 8 000 líneas sobre TipTap/ProseMirror (tablas, casillas, imágenes, enlaces, historial). En Rust hay un port del modelo de ProseMirror (`prosemirror`) y un editor joven para Leptos (`taino-edit` 0.2); no se han probado y no hay constancia de que cubran eso.

**Cuándo reconsiderarlo:** si la memoria se vuelve el problema principal **y** existe un editor nativo maduro. El primer paso sería un prototipo solo del editor; si falla, no hay migración.

**Lo que sí compensa:** generar `types.ts` desde Rust (hoy se mantiene a mano, vigilado por tests) y seguir llevando lógica duplicada al backend (D-80).
