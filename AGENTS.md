# AGENTS.md

Guía para agentes de código que trabajen en este repo. Leer [ARCHITECTURE.md](ARCHITECTURE.md) primero.

## Objetivo del proyecto

Ser **más liviano que Stats**. Cualquier cambio que suba la memoria o la CPU de forma notable va en contra del proyecto. Ante la duda, no agregar.

## Comandos

```sh
. "$HOME/.cargo/env"     # si cargo no está en el PATH
cargo build --release    # binario en target/release/barstat
cargo test               # tests/ (lógica pura)
BARSTAT_TRACE=1 target/release/barstat   # título y filas del menú a stderr
./scripts/measure.sh     # consumo HEAD vs working tree, 60 s
./bundle.sh              # arma y firma target/Barstat.app
open target/Barstat.app
pkill -x barstat         # cerrar (no tiene ícono en el Dock)
```

## Reglas

- **Capas** (ver ARCHITECTURE.md): datos en `src/sources/` (sin AppKit), presentación en `src/ui/` (sin sysinfo ni FFI), `main.rs` solo cablea. Un archivo por fuente de datos; si uno pasa de ~150 líneas, partirlo.
- **Nada de procesos externos** (`ioreg`, `top`, `powermetrics`) en el tick.
- **No refrescar procesos en sysinfo en el tick** (`refresh_all`, `refresh_processes`). Eso es lo que vuelve pesados a los monitores. En el tick solo `refresh_cpu_usage`, `refresh_memory` y `Component::refresh`. Única excepción: `sources::Processes`, que corre solo con el menú abierto y usa su propio `System` (se libera al cerrar).
- **Nada de threads**: el tick corre en el main thread vía `NSTimer`.
- **Deps nuevas**: solo si ahorran bastante más código que el que agregan. Nunca `tray-icon`, `tao`, `winit` ni frameworks de UI. Si entra una, agregar su copyright a `THIRD_PARTY_LICENSES`.
- **Features de `objc2-*`**: mantener `default-features = false` y agregar solo la feature de la clase que se usa.
- **Sin `sudo`** ni entitlements especiales.
- **Formato del título**: corto (notch) y con `pad()` para que el ancho no salte.

## Errores conocidos

| Síntoma | Causa | Arreglo |
|---|---|---|
| `cannot find type NSXxx in objc2_app_kit` o un método no existe | Falta la feature de esa clase (y a veces `objc2-core-foundation` por `CGFloat`) | Agregar la feature en `Cargo.toml`. Buscar el `#[cfg(feature = ...)]` en `~/.cargo/registry/src/*/objc2-app-kit-*/src/generated/NSXxx.rs` |
| `no method ... found for enum Result` en sysinfo | sysinfo 0.40: `System::new()` y `Components::new_with_refreshed_list()` devuelven `Result` | `.expect(...)` u `.ok()` |
| `&Components` no itera | `Components` deref a `[Component]` | `.iter()` / `.iter_mut()` |
| `extern` sin `unsafe` falla | Edition 2024 | `unsafe extern "C" { ... }` |
| Título o spinner congelados con el menú abierto | Timer en modo default (`scheduledTimer…`): no dispara en event-tracking | `ui::every` (common modes). `BARSTAT_TRACE` no lo detecta: abre el menú sin tracking real |

## Verificar un cambio

`cargo test` cubre solo lógica pura (parseo, cálculos, formato). Lo demás es FFI y AppKit: se verifica corriendo.

0. **Tests**: `cargo test`. Lógica nueva sin FFI (un parseo, un cálculo, un formato) → función `pub` pura + test en `tests/<capa>.rs`.
1. **Valores**: `BARSTAT_TRACE=1 target/release/barstat` unos 10 s. Imprime el título cada 2 s y abre el menú 5 s (`menu: open`, filas cada 1 s, `menu: closed`). Revisar que CPU se mueva, la temperatura esté entre 35 y 100 °C, la GPU no sea `--` y que no salgan filas después de `menu: closed`.
2. **Sensores**, si la temperatura sale `--`, volcar los labels:
   ```rust
   for c in &Components::new_with_refreshed_list().unwrap() { println!("{} {:?}", c.label(), c.temperature()); }
   ```
3. **Consumo**: `./scripts/measure.sh` (sin builds en paralelo). Corre HEAD y el working tree a la vez 60 s; `tree` y `tree+menu` deben quedar como `head`. Los números van al commit.
4. **UI**: la terminal no puede ver la barra (sin permisos de Screen Recording y Accessibility). Pedirle al usuario que confirme que el ítem aparece, que el ancho no salta, que el título sigue cambiando con el menú abierto y que "Salir" funciona.

## Agregar una métrica

1. ¿Sale de `sysinfo` sin refrescar procesos? Usarlo (`Networks` y `Disks` necesitan las features `network` y `disk`).
2. Si no, FFI mínimo a IOKit/CF como `Gpu::usage()` (bindings en `sources/ffi.rs`). Liberar todo lo que venga de `Create`/`Copy` con `release()`.
3. Nuevo archivo en `src/sources/` con `new()` + `sample()`, re-exportarlo en `sources/mod.rs`.
4. Muestrear en el tick de `ui/status.rs`, agregar al `format!` con `pad()`.
5. Medir consumo antes y después (paso 3 de arriba).
