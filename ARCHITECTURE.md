# Arquitectura

Un solo binario, un solo archivo (`src/main.rs`), un solo hilo.

## Flujo

```
main()
 ├─ NSApplication (activation policy Accessory: sin Dock)
 ├─ NSStatusItem  (título de texto, fuente monospacedDigit 12pt)
 │   └─ NSMenu: "Salir" → terminate: (responder chain, sin clase propia)
 ├─ estado inicial: System (sysinfo), Components (sensores), servicio IOAccelerator
 ├─ NSTimer cada 2 s en el main run loop → bloque `tick`
 │   ├─ muestrea CPU, RAM, temperatura, GPU
 │   ├─ formatea el título
 │   └─ button.setTitle(...)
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

## Decisiones

| Decisión | Por qué |
|---|---|
| `objc2` + `objc2-app-kit` directo, sin `tray-icon`/`tao`/`winit` | Un `NSStatusItem` con texto no necesita event loop extra. Menos deps, binario más chico. |
| Features de `objc2-*` mínimas (`default-features = false`) | El default activa ~300 features y linkea frameworks que no se usan (CoreData, CloudKit…). |
| `sysinfo` para CPU, RAM y temperatura | Ya implementa el FFI privado de `IOHIDEventSystem` en Apple Silicon. Evita mantener ese código. |
| FFI propio para GPU | sysinfo no da GPU. Son 4 funciones de IOKit/CF, no justifican otra dependencia. |
| No ejecutar `ioreg` ni otros procesos | Lanzar un proceso cada 2 s anula el objetivo de ser liviano. |
| Solo sensores `tdie` | En M5, `tdev1` marca −22 °C (basura) y `tcal` es una constante de calibración. |
| Padding con U+2007 (FIGURE SPACE) + fuente monospacedDigit | El espacio normal es más angosto que un dígito; sin esto el ítem cambia de ancho y mueve los íconos vecinos. |
| `refresh_cpu_usage()` antes del timer | El uso de CPU es un delta; la primera muestra sola daría 0 %. Con el baseline, el primer tick (2 s después) ya es real. |
| `.app` armado con `bundle.sh` + `codesign -s -` | `LSUIElement=true` en `Info.plist` evita el Dock. Firma ad-hoc basta para uso local. Sin `cargo-bundle`. |
| Release: `opt-level="s"`, LTO, `strip`, `panic="abort"` | 316 KB de binario. |

## Límites conocidos

- **Temperatura en Intel**: no hay sensores `tdie`, se muestra `--`. Agregar las keys SMC de Intel si alguna vez importa.
- **Nombres de sensores**: los labels `PMU tdie*` pueden cambiar en otro chip o versión de macOS. Si la temperatura sale `--`, volcar los labels (ver AGENTS.md) y ajustar el filtro.
- **GPU**: toma el primer `IOAccelerator`. En Macs con varias GPU (Intel + dedicada) solo mide una.
- **Notch**: título de ~30 caracteres; con muchos ítems, macOS lo esconde.
- **Sin configuración**: intervalo, formato y métricas están fijos en el código, a propósito.
