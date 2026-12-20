## Qué cambia

<!-- Una o dos líneas. Si cierra un issue: Closes #N -->

## Checklist

- [ ] `cargo fmt`, `cargo clippy --release -- -D warnings` y `cargo test` sin errores
- [ ] `./bundle.sh` arma el `.app`
- [ ] Probado en la barra: valores plausibles, ancho estable, "Salir" funciona
- [ ] No agrega procesos externos, threads, UI fuera del título y el menú ni deps de UI ([CONTRIBUTING](../CONTRIBUTING.md#qué-no-se-acepta))

## Consumo

<!-- Obligatorio si toca el tick, el menú o agrega una dependencia: salida de ./scripts/measure.sh. Borrar si no aplica. -->

| | Antes | Después |
|---|---|---|
| `footprint` (phys_footprint) | | |
| CPU promedio 60 s | | |

## Probado en

<!-- Chip y versión de macOS, ej: Apple M5, macOS 26.7 -->
