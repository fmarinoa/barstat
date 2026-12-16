# barstat

Monitor mínimo para la barra de menú de macOS. Alternativa liviana a [Stats](https://github.com/exelban/stats): solo texto, sin gráficos ni ventanas.

```
CPU  5% 44°C  RAM 62%  GPU  5%
```

| Métrica | Qué es |
|---|---|
| `CPU` | Uso global de CPU, todos los cores |
| `°C` | Temperatura máxima de los sensores `tdie` del chip (SoC completo, no solo CPU) |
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

- macOS en Apple Silicon (probado en M5, macOS 26). El zip del release es solo arm64: en Intel habría que compilar desde el código (no probado, la temperatura saldría `--`).

## Instalar

```sh
curl -fsSL https://github.com/fmarinoa/barstat/releases/latest/download/Barstat.zip -o /tmp/Barstat.zip
rm -rf ~/Applications/Barstat.app && ditto -x -k /tmp/Barstat.zip ~/Applications && open ~/Applications/Barstat.app
```

La app está firmada ad-hoc, sin notarizar. Lo que baja `curl` no lleva el atributo de quarantine, así que Gatekeeper no pregunta. Si bajas el zip con el navegador, macOS la bloquea: **Ajustes del Sistema → Privacidad y seguridad → Abrir igualmente**.

Actualizar: **Salir** y repetir los dos comandos (el `rm -rf` evita mezclar archivos de la versión anterior, que rompen la firma).

## Build desde el código

Requiere Rust: `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`

```sh
./bundle.sh                              # compila release y arma target/Barstat.app
cp -R target/Barstat.app ~/Applications/ # cargo clean borra target/
open ~/Applications/Barstat.app
```

## Uso

Iniciar con la sesión: **Ajustes del Sistema → General → Ítems de inicio** → agregar `Barstat.app`.

Salir: click en el ítem → **Salir** (o ⌘Q con el menú abierto).

## Si no aparece

La MacBook con notch esconde ítems que no caben en la barra, sin aviso. Cierra otros ítems (por ejemplo Stats) y vuelve a mirar.

## Docs

- [ARCHITECTURE.md](ARCHITECTURE.md): cómo funciona y por qué.
- [AGENTS.md](AGENTS.md): guía para agentes de código.

## Contribuir

Forks y PRs bienvenidos. Ver [CONTRIBUTING.md](CONTRIBUTING.md).

## Licencia

Bajo cualquiera de estas, a tu elección:

- MIT ([LICENSE-MIT](LICENSE-MIT))
- Apache-2.0 ([LICENSE-APACHE](LICENSE-APACHE))

Salvo que indiques lo contrario, toda contribución enviada para inclusión en este proyecto, según la definición de la licencia Apache-2.0, queda bajo la misma doble licencia, sin términos adicionales.
