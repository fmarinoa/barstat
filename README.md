# barstat

Monitor mínimo para la barra de menú de macOS. Alternativa liviana a [Stats](https://github.com/exelban/stats): solo texto, sin gráficos ni ventanas.

```
CPU  5% 44°  RAM 62%  GPU  5%
```

| Métrica | Qué es |
|---|---|
| `CPU` | Uso global de CPU, todos los cores |
| `°` | Temperatura máxima de los sensores `tdie` del chip (SoC completo, no solo CPU) |
| `RAM` | "Memoria usada" igual que el Monitor de Actividad (app + wired + compressed) |
| `GPU` | `Device Utilization %` de IOKit (mismo dato que `ioreg`) |

Refresca cada 2 s. Sin ícono en el Dock. Sin `sudo`.

## Consumo

Medido en MacBook Air M5, 60 s, ambas apps corriendo a la vez:

| | barstat | Stats |
|---|---|---|
| Memoria (`footprint`) | 16 MB | 64 MB |
| CPU promedio | 0.45 % | 1.51 % |
| Binario | 316 KB | — |

## Requisitos

- macOS en Apple Silicon (probado en M5, macOS 26). Intel: no probado, la temperatura saldría `--`.
- Rust: `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`

## Build e instalación

```sh
./bundle.sh                              # compila release y arma target/Barstat.app
cp -R target/Barstat.app ~/Applications/ # cargo clean borra target/
open ~/Applications/Barstat.app
```

Iniciar con la sesión: **Ajustes del Sistema → General → Ítems de inicio** → agregar `Barstat.app`.

Salir: click en el ítem → **Salir** (o ⌘Q con el menú abierto).

## Si no aparece

La MacBook con notch esconde ítems que no caben en la barra, sin aviso. Cierra otros ítems (por ejemplo Stats) y vuelve a mirar.

## Docs

- [ARCHITECTURE.md](ARCHITECTURE.md): cómo funciona y por qué.
- [AGENTS.md](AGENTS.md): guía para agentes de código.

## Contribuir

Forks y PRs bienvenidos. Antes de abrir un PR, leer [AGENTS.md](AGENTS.md): las reglas para no volver pesada la app aplican también a humanos. Incluir en el PR el consumo medido antes y después si el cambio toca el tick.

## Licencia

Bajo cualquiera de estas, a tu elección:

- MIT ([LICENSE-MIT](LICENSE-MIT))
- Apache-2.0 ([LICENSE-APACHE](LICENSE-APACHE))

Salvo que indiques lo contrario, toda contribución enviada para inclusión en este proyecto, según la definición de la licencia Apache-2.0, queda bajo la misma doble licencia, sin términos adicionales.
