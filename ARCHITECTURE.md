# Arquitectura

Un solo binario, un solo hilo, dos capas.

## Capas

```
src/
 ├─ main.rs           cableado: NSApplication, NSStatusItem, menú. Sin lógica.
 ├─ lib.rs            expone `sources` y `ui` solo para que `tests/` llegue a las funciones puras
 ├─ sources/          datos. Sin AppKit.
 │   ├─ cpu_ram.rs    CpuRam: CPU global y RAM usada (sysinfo, sin procesos)
 │   ├─ temp.rs       Temp: máximo de sensores `tdie`
 │   ├─ gpu.rs        Gpu: uso global y ns acumulados por proceso (IOKit)
 │   ├─ processes.rs  Processes: top CPU/RAM/GPU. Único lugar que refresca procesos
 │   └─ ffi.rs        bindings IOKit/CoreFoundation + helpers (cf_str, cf_i64, release)
 └─ ui/               presentación. Solo AppKit; lee datos vía `sources`.
     ├─ mod.rs        FRAMES (spinner), figure() (padding con FIGURE SPACE), TRACE (BARSTAT_TRACE)
     ├─ status.rs     título de la barra: spinner de carga + tick de 2 s
     └─ menu.rs       menú, MenuDelegate, timer de top procesos
tests/                cargo test: solo funciones puras (sin FFI ni AppKit), fuera del binario
scripts/measure.sh    consumo HEAD vs working tree
```

Regla: `sources` no importa AppKit; `ui` no importa sysinfo ni FFI. `main.rs` solo une.

## Flujo

```
main()
 ├─ NSApplication (activation policy Accessory: sin Dock)
 ├─ ui::status::start: NSStatusItem (fuente monospacedDigit 12pt)
 │   └─ NSTimer cada 2 s → CpuRam, Temp, Gpu::usage → button.setTitle(...)
 ├─ ui::menu::build: top 5/5/3 CPU/RAM/GPU (⌥-click: 10) + "Salir" → terminate: (responder chain)
 │   └─ MenuDelegate (define_class!): menuWillOpen arranca el timer de Processes, menuDidClose lo invalida
 └─ app.run()  (nunca retorna)
```

Sin threads ni channels: muestrear cuesta microsegundos, todo corre en el main thread, que es donde AppKit exige tocar la UI.

## Fuentes de datos

| Métrica | Fuente | API |
|---|---|---|
| CPU | `sysinfo::System::global_cpu_usage` | mach `host_processor_info` (delta entre dos muestras) |
| RAM | `sysinfo::System::used_memory` | mach `host_statistics64(HOST_VM_INFO64)`: internal − purgeable + wired + compressed |
| Temperatura | `sysinfo::Components`, filtro `label.contains("tdie")`, máximo | `IOHIDEventSystemClient` (API privada, la envuelve sysinfo) |
| GPU | FFI propio a IOKit/CoreFoundation | `IOServiceMatching("IOAccelerator")` → propiedad `PerformanceStatistics` → `Device Utilization %` |
| Top CPU/RAM (menú) | `sysinfo` `refresh_processes_specifics` (solo cpu + memory) | `proc_pidinfo`; CPU % es delta entre refrescos de 1 s, dividido por núcleos (`cpus().len()`) para que sume como la barra |
| Top GPU (menú) | FFI IOKit: hijos de `IOAccelerator` | `IOUserClientCreator` ("pid N, nombre") + suma de `AppUsage[].accumulatedGPUTime` (ns), delta / tiempo real |

## Decisiones

| Decisión | Por qué |
|---|---|
| `objc2` + `objc2-app-kit` directo, sin `tray-icon`/`tao`/`winit` | Un `NSStatusItem` con texto no necesita event loop extra. Menos deps, binario más chico. |
| Features de `objc2-*` mínimas (`default-features = false`) | El default activa ~300 features y linkea frameworks que no se usan (CoreData, CloudKit…). |
| `sysinfo` para CPU, RAM y temperatura | Ya implementa el FFI privado de `IOHIDEventSystem` en Apple Silicon. Evita mantener ese código. |
| FFI propio para GPU | sysinfo no da GPU. Son ~13 funciones de IOKit/CF (`sources/ffi.rs`), no justifican otra dependencia. |
| No ejecutar `ioreg` ni otros procesos | Lanzar un proceso cada 2 s anula el objetivo de ser liviano. |
| Solo sensores `tdie` | En M5, `tdev1` marca −22 °C (basura) y `tcal` es una constante de calibración. |
| Padding con U+2007 (FIGURE SPACE) + fuente monospacedDigit | El espacio normal es más angosto que un dígito; sin esto el ítem cambia de ancho y mueve los íconos vecinos. |
| Procesos solo con el menú abierto, en un `System` aparte | Refrescar procesos es lo caro. El tick no los toca; al cerrar el menú el timer se invalida y suelta ese `System`. |
| Un solo timer de menú a 0.1 s (procesos cada 10 ticks) | Anima el spinner el primer segundo sin un segundo timer que limpiar al cerrar. |
| Timers en `NSRunLoopCommonModes` (`ui::every`) | Un menú abierto corre el run loop en modo event-tracking; un timer en modo default no dispara ahí (título y spinner se congelan mientras el menú está abierto). |
| `refresh_cpu_usage()` antes del timer | El uso de CPU es un delta; la primera muestra sola daría 0 %. Con el baseline, el primer tick (2 s después) ya es real. |
| `.app` armado con `bundle.sh` + `codesign -s -` | `LSUIElement=true` en `Info.plist` evita el Dock. Firma ad-hoc basta para uso local. Sin `cargo-bundle`. |
| Release: `opt-level="s"`, LTO, `strip`, `panic="abort"` | 366 KB de binario. |

## Límites conocidos

- **Temperatura en Intel**: no hay sensores `tdie`, se muestra `--`. Agregar las keys SMC de Intel si alguna vez importa.
- **Nombres de sensores**: los labels `PMU tdie*` pueden cambiar en otro chip o versión de macOS. Si la temperatura sale `--`, volcar los labels (ver AGENTS.md) y ajustar el filtro.
- **GPU**: toma el primer `IOAccelerator`. En Macs con varias GPU (Intel + dedicada) solo mide una.
- **Notch**: título de ~30 caracteres; con muchos ítems, macOS lo esconde.
- **Sin configuración**: intervalo, formato y métricas están fijos en el código, a propósito.
