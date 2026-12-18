<p align="center">
  <img src="../assets/brand/vidpilot-mark.svg" alt="VidPilot" width="100" />
</p>

<h1 align="center">VidPilot</h1>

<h3 align="center">El estudio automatizado para Shorts y vídeo largo.</h3>

<p align="center">VidPilot convierte el material en vídeo terminado y listo para publicar, por sí solo: analiza, elige los momentos, corta, subtitula, estiliza y exporta — con el título, la descripción y las palabras clave con las que publicarlo. Un motor en Rust, dos apps: <b>Windows</b> y <b>Android</b>.</p>

<p align="center">
  <a href="https://github.com/saraturned-boop/Concat/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/saraturned-boop/Concat/ci.yml?style=flat&logo=githubactions&logoColor=F8F8F8&label=Compilaci%C3%B3n&labelColor=000000" alt="Estado de compilación" /></a>
  <a href="../LICENSE"><img src="https://img.shields.io/badge/Licencia-AGPL%20v3-0568FD?style=flat&logo=gnu&logoColor=F8F8F8&labelColor=212123" alt="Licencia: AGPL-3.0-or-later" /></a>
  <img src="https://img.shields.io/badge/Plataformas-Windows%20%C2%B7%20Android-0568FD?style=flat&labelColor=212123" alt="Plataformas: Windows y Android" />
</p>

> **Otros idiomas:** la lista de los 27 idiomas está en [la versión en inglés](../README.md).

## Para qué es VidPilot

- **Shorts, Reels, TikTok — hechos a partir de tu material largo.** El motor mira el material por sí mismo: transcribe lo que se dijo, encuentra los momentos más fuertes, mantiene cada rostro en cuadro con reencuadre automático, corta las pausas y las muletillas, y puede montar la edición al ritmo de una canción.
- **Vídeo largo, terminado automáticamente.** El mismo flujo produce un vídeo completo: corte, subtítulos, estilos, exportación — hasta 4K 60.
- **Un paquete listo para publicar con cada vídeo.** Un título, una descripción y palabras clave generados que salen junto al archivo terminado.

> [!NOTE]
> **En qué punto está el proyecto:** el motor y la tubería de análisis debajo de todo esto ya están en su sitio (ver *Estado*); la orquestación de un clic y los metadatos de publicación generados automáticamente están en desarrollo activo — esa es la hoja de ruta de este proyecto, y la dirección a la que sirve cada cambio aquí.

## Lo más destacado

- 🚫 **Sin marcas de agua. Sin cuenta. Sin subidas.** Tu material nunca sale de tu disco: todo funciona en tu máquina, sin conexión, IA incluida.
- 🤖 **Un motor que monta solo.** Momentos encontrados, personas seguidas y encuadradas, pausas y muletillas eliminadas, beats seguidos — un clic lo encadena en el vídeo terminado (en desarrollo en ambas apps).
- 💬 **Subtítulos automáticos** en el idioma que hablas, con estilo y en la línea de tiempo, con resaltado palabra por palabra.
- 🗣️ **Texto a voz y clonación de voz** en local, o una voz extraída de su ruido con aislamiento y limpieza de voz.
- 🧍 **Quitar fondo, croma, máscaras** — personas y objetos recortados por ti, en el dispositivo.
- ✨ **Más de 100 efectos, filtros y transiciones, 25 efectos de sonido**, fotogramas clave con editor de curvas, rampas y curvas de velocidad.
- ✂️ **Corte exacto al fotograma:** multipista, varias líneas de tiempo, ripple, línea de tiempo magnética, deshacer en cada edición.
- 📤 **Exportación:** H.264, HEVC, AV1 con los codificadores de tu propia máquina, hasta 4K 60 de 10 bits.
- 🤝 **Scriptable de principio a fin:** un servidor MCP integrado (`concat --mcp`, [docs/MCP.md](MCP.md)) permite a Claude y otros agentes de IA editar proyectos directamente, además de una API JSON-RPC y un CLI.

## Estado

| Hecho | En curso |
| --- | --- |
| Un motor Rust, dos apps publicadas (Windows, Android) — editor completo + la tubería de análisis automatizado (transcripción, momentos, personas/reencuadre, beats, pausas, muletillas) | El flujo de producción de un clic en ambas interfaces |
| Las superficies de automatización: servidor MCP, API JSON-RPC, CLI, plantillas de proyecto | Título, descripción y palabras clave generados automáticamente |
| 27 idiomas, primero en local, modelos de IA sin conexión | El paquete de publicación / ayuda con la subida |

## Compilar desde el código fuente

Necesitas Rust 1.95 o más nuevo (ver `rust-version` en `src/Cargo.toml`), las bibliotecas de desarrollo de FFmpeg 7+, cmake y un compilador de C++.

```sh
cd src
cargo run -p concat          # la ventana de la app
cargo test                    # la suite de pruebas
```

Para Android: el motor se compila en cruz con `scripts/ffmpeg-mobile.sh`, `scripts/sherpa-mobile.sh` y `scripts/android-libs.sh`, luego `android-native/build-rust.sh` y `./gradlew assembleRelease` — ver `android-native/README.md`.

Si cambias texto que muestra la interfaz, ejecuta `python3 scripts/locales.py` desde la raíz del repositorio. Todos los detalles: [CONTRIBUTING.md](../CONTRIBUTING.md).

## Para agentes de IA y scripts

VidPilot está hecho para ser manejado por agentes: un servidor MCP integrado (`concat --mcp` — una línea para configurarlo, [docs/MCP.md](MCP.md)), la misma API servida como JSON-RPC, y `concat-cli` maneja el motor sin interfaz. `AGENTS.md` en la raíz del repositorio es el contexto vinculante para cualquier agente que trabaje en este repositorio.

## Créditos y licencia

- VidPilot es software libre bajo **[AGPL-3.0-or-later](../LICENSE)**.
- Se construye sobre **[Concat](https://github.com/jub0t/Concat)**, el editor de vídeo libre y de código abierto de [jub0t](https://github.com/jub0t) — VidPilot es un fork suyo, distribuido con nombre y marca propios (ver [TRADEMARK.md](../TRADEMARK.md)). El nombre Concat y su logo pertenecen al proyecto Concat.
- El nombre y la marca de VidPilot son propios de este proyecto: un triángulo de reproducción que vuela sobre un chevrón de piloto, en `assets/brand/vidpilot-mark.svg`.
