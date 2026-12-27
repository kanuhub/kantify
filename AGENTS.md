# Instrucciones para las IAs que trabajen en Kantify

Kantify es una versión propia de Mystify, un cliente de Spotify escrito en Rust.
Lee este archivo y `CLAUDE.md` antes de cambiar algo.

## Cómo trabajar
- Responde al dueño en español y en palabras sencillas.
- Haz solo lo que te pidió. Si algo no está claro, pregunta.
- Trabaja en una rama propia (`ia/<nombre-ia>-<tema>`). No escribas en `main` sin permiso del dueño.
- No borres `LICENSE` ni los archivos `NOTICE.md`.
- No subas contraseñas, tokens ni datos personales.

## Antes de entregar
- Ejecuta `cargo test --locked -p mystify` y `cargo build --locked --release -p mystify`.
  Si no puedes ejecutarlos, dilo.
- Di qué archivos cambiaste y qué falta probar a mano.

## Cambios y releases
- Anota cada adición, cambio o corrección en `CAMBIOS.md`, en la versión más nueva si aún
  no se ha publicado; si ya se publicó, crea arriba un encabezado nuevo (`## v1.1.0`).
- Al unir a `main`, `compilar.yml` publica el release si esa versión no existe. Une a `main`
  solo cuando el dueño lo pida. Esta regla reemplaza la sección "Releases" de `CLAUDE.md`.
- La versión de `Cargo.toml` debe coincidir con la primera de `CAMBIOS.md`, y la primera línea de
  `RELEASE_NOTES.md` debe ser `# Kantify <versión>`. El actualizador de la app depende de esto.
