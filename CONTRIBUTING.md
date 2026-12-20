# Contribuir a barstat

Gracias por el interés. barstat tiene un solo objetivo: **ser más liviano que Stats**. Toda contribución se evalúa contra eso.

## Antes de empezar

- **Bugs y arreglos chicos**: abre el PR directo.
- **Métricas nuevas o cambios de comportamiento**: abre primero un issue. Muchas ideas razonables (gráficos, ventana de preferencias, más métricas por defecto) chocan con el objetivo; mejor hablarlo antes de que escribas código.

## Qué no se acepta

- Gráficos, ventanas, preferencias o cualquier UI fuera del título y el menú del ítem.
- Lanzar procesos externos (`ioreg`, `top`, `powermetrics`) en el tick.
- Threads, `refresh_all`/`refresh_processes` de sysinfo en el tick (excepción: `sources::Processes`, solo con el menú abierto).
- Dependencias de UI (`tray-icon`, `tao`, `winit`, etc.).
- Cualquier cosa que requiera `sudo` o entitlements especiales.
- Cambiar `version` en `Cargo.toml`: un bump en `main` publica un release, y eso lo hacen los mantenedores.

El detalle y el porqué de cada regla están en [AGENTS.md](AGENTS.md) y [ARCHITECTURE.md](ARCHITECTURE.md).

## Setup

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh   # si no tienes Rust
git clone https://github.com/fmarinoa/barstat && cd barstat
./bundle.sh && open target/Barstat.app
```

## Flujo

1. Fork y rama desde `main`: `feat/...`, `fix/...`, `docs/...`.
2. Commits con [Conventional Commits](https://www.conventionalcommits.org/): `feat:`, `fix:`, `docs:`, `refactor:`, `chore:`.
3. Antes de pushear:
   ```sh
   cargo fmt
   cargo clippy --release -- -D warnings
   cargo test
   ./bundle.sh
   ```
4. Verifica a mano según [AGENTS.md → Verificar un cambio](AGENTS.md#verificar-un-cambio): valores plausibles en la barra, ancho estable, "Salir" funciona.
5. Si tocas el tick, el menú o agregas una dependencia, **mide el consumo** con `./scripts/measure.sh` (HEAD vs tus cambios, 60 s) y ponlo en el PR.
6. Abre el PR contra `main` y completa el template. CI (`.github/workflows/ci.yml`) corre fmt, clippy y test en macOS; tiene que pasar para mergear.

## Probado en

Solo hay un Mac de prueba (Apple Silicon M5, macOS 26). Si pruebas en otro chip o en Intel, indícalo en el PR. Esa información es valiosa aunque el PR sea chico.

## Licencia

Al contribuir aceptas que tu aporte quede bajo la doble licencia del proyecto, MIT OR Apache-2.0 (ver [README](README.md#licencia)).
