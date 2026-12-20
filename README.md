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

Click en el ítem: top 5 procesos por CPU y RAM (RSS, no coincide con la columna Memoria del Monitor de Actividad) y top 3 por GPU, con el valor a la derecha y núcleos en uso / total y RAM usada / total en los encabezados; ⌥-click muestra top 10. El % de CPU es del total de la máquina, como la barra (Monitor de Actividad lo da por núcleo: 45 % ahí son 4.5 % con 10 núcleos). Se ocultan los procesos que redondean a 0 (0.1 % en CPU, 1 % en GPU). Actualizado cada 1 s mientras el menú está abierto. CPU y GPU muestran un spinner el primer segundo (son deltas entre dos muestras). Procesos de otros usuarios (root, `_windowserver`) pueden faltar en CPU/RAM: sin `sudo` no se leen.

## Consumo

Medido en MacBook Air M5, 60 s, ambas apps corriendo a la vez:

| | barstat | Stats |
|---|---|---|
| Memoria (`footprint`) | 16 MB | 64 MB |
| CPU promedio | 0.45 % | 1.51 % |
| Binario | 366 KB | — |

Con el menú abierto barstat refresca procesos cada 1 s: ~0.4 % de la máquina, ~4 % de un núcleo (aparece en su propio top de CPU). Al cerrarlo la CPU vuelve a la de la tabla; el `footprint` puede quedar unos MB arriba tras tenerlo abierto mucho rato (malloc no devuelve todas las páginas).

## Requisitos

- macOS 14 o superior en Apple Silicon (probado en M5, macOS 26). El zip del release es solo arm64: en Intel habría que compilar desde el código (no probado, la temperatura saldría `--`).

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
