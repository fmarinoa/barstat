# AGENTS.md

Guía para agentes de código que trabajen en este repo. Leer [ARCHITECTURE.md](ARCHITECTURE.md) primero.

## Objetivo del proyecto

Ser **más liviano que Stats**. Cualquier cambio que suba la memoria o la CPU de forma notable va en contra del proyecto. Ante la duda, no agregar.

## Comandos

```sh
. "$HOME/.cargo/env"     # si cargo no está en el PATH
cargo build --release    # binario en target/release/barstat
./bundle.sh              # arma y firma target/Barstat.app
open target/Barstat.app
pkill -x barstat         # cerrar (no tiene ícono en el Dock)
# release: subir version en Cargo.toml (+ Cargo.lock) y push a main → .github/workflows/release.yml
gh workflow run release.yml  # primer release o reintento
```

## Reglas

- **Un archivo**: todo en `src/main.rs` hasta que pase de ~300 líneas.
- **Nada de procesos externos** (`ioreg`, `top`, `powermetrics`) en el tick.
- **No refrescar procesos en sysinfo** (`refresh_all`, `refresh_processes`). Eso es lo que vuelve pesados a los monitores. Solo `refresh_cpu_usage`, `refresh_memory` y `Component::refresh`.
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

## Verificar un cambio

No hay tests: casi todo es FFI a APIs del sistema. Verificar así:

1. **Valores**: agregar temporalmente `eprintln!("{title}");` en el tick, correr `target/release/barstat` unos 10 s, revisar que CPU se mueva, la temperatura esté entre 35 y 100 °C y la GPU no sea `--`. **Quitar el `eprintln!` después.**
2. **Sensores**, si la temperatura sale `--`, volcar los labels:
   ```rust
   for c in &Components::new_with_refreshed_list().unwrap() { println!("{} {:?}", c.label(), c.temperature()); }
   ```
3. **Consumo**: correr unos 60 s y comparar con la tabla del README:
   ```sh
   footprint -p $(pgrep -x barstat) | grep phys_footprint
   ps -o time= -p $(pgrep -x barstat)   # medir dos veces con 60 s de diferencia
   ```
4. **UI**: la terminal no puede ver la barra (sin permisos de Screen Recording y Accessibility). Pedirle al usuario que confirme que el ítem aparece, que el ancho no salta y que "Salir" funciona.

## Agregar una métrica

1. ¿Sale de `sysinfo` sin refrescar procesos? Usarlo (`Networks` y `Disks` necesitan las features `network` y `disk`).
2. Si no, FFI mínimo a IOKit/CF como `gpu_usage()`. Liberar todo lo que venga de `Create`/`Copy` con `CFRelease`.
3. Muestrear en el tick, agregar al `format!` con `pad()`.
4. Medir consumo antes y después (paso 3 de arriba).
