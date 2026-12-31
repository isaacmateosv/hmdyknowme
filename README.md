# ¿Cuánto me conoces?

Un juego de cartas para amigos que se conocen hace años. Un solo dispositivo pasa de mano en mano: lees tu carta, los demás responden y le das la carta a quien acierte. Funciona sin conexión, en español e inglés.

*A party card game for old friends, in Spanish and English. [English below](#english).*

<p><img src="docs/turno.png" width="260" alt="Pantalla de turno: es el turno de Luis"> <img src="docs/anecdota.png" width="260" alt="Carta ¿Verdad o cuento? con las opciones Contaré la verdad y Voy a inventar"></p>

- 350 cartas en siete mazos, más las que escriba tu grupo.
- **¿Verdad o cuento?** Cuentas una anécdota real o inventada y el grupo vota. Si engañas a todos, la carta es tuya.
- Al final se ve quién conoce más a quién y se elige la anécdota de la noche.
- Sin cuentas, sin anuncios y sin conexiones de red. Todo se guarda en tu dispositivo.

## Plataformas

| Plataforma | Cómo se obtiene |
| --- | --- |
| Windows, macOS, Linux | Flujo **Instaladores** en Actions, o `npx tauri build` |
| Android (arm64) | Flujo **Instaladores** (APK de prueba), o `npx tauri android build` |
| iPhone y iPad | Se compila en una Mac con Xcode, ver abajo |

Los instaladores no llevan firma comercial. Windows y macOS avisarán la primera vez que se abran.

## Desarrollo

Necesitas Rust 1.92 o posterior, Node 22 y los [requisitos de Tauri](https://v2.tauri.app/start/prerequisites/) para tu sistema.

```sh
npm ci
npx tauri dev
```

Para iPhone, en una Mac con Xcode y tu Apple ID agregado en Xcode:

```sh
npx tauri ios init
npx tauri icon src-tauri/icon.svg
npx tauri ios dev --open   # elige tu equipo en Signing y tu iPhone como destino
```

Pruebas:

```sh
cargo test --workspace
cargo build --release -p cuanto-me-conoces --features tauri/custom-protocol
xvfb-run -a node e2e/smoke.mjs   # Linux: juega una partida en la app real
```

## Arquitectura

```
crates/core   Reglas, mazos y puntos en Rust puro. Sin interfaz ni archivos.
src-tauri     Ventana, comandos y guardado atómico en disco.
ui            HTML, CSS y JavaScript sin framework. Solo dibuja lo que envía el núcleo.
```

La interfaz envía una acción (`draw`, `give`, `undo`…), el núcleo valida, cambia el estado y devuelve una vista completa. Las reglas viven en un solo lugar y se prueban sin abrir ventanas.

La ventana trabaja con lo mínimo: política CSP sin código en línea ni hosts externos, y un único permiso del sistema, escribir en el portapapeles.

Para agregar cartas, edita `crates/core/cards/es.json` y `en.json` en el mismo orden. Agrégalas al final de cada mazo, porque las partidas guardadas identifican cada carta por su posición.

## Licencia

[PolyForm Noncommercial 1.0.0](LICENSE.md). Puedes usar, estudiar, modificar y compartir el proyecto con fines no comerciales. **No se permite el uso comercial.**

Por esa restricción el proyecto es de código disponible (*source-available*) y no software libre según la FSF ni open source según la OSI. Las fuentes Fredoka y Lilita One tienen su propia licencia, [SIL OFL](ui/fonts).

## English

A pass-the-phone party game: read your card, hear everyone's answers and give the card to whoever knows you best. It has 350 cards in seven decks, works offline and keeps all data on your device. Switch language with the ES/EN button.

Rules live in a pure Rust crate (`crates/core`), wrapped by Tauri 2 for Windows, macOS, Linux, Android and iOS. Run it with `npm ci && npx tauri dev`.

Licensed under [PolyForm Noncommercial 1.0.0](LICENSE.md): free to use, study, change and share for noncommercial purposes. Commercial use is not allowed, so this is source-available rather than OSI open source.
