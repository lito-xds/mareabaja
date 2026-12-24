# Marea Baja (Tauri)

Aplicación de escritorio de Marea Baja (versión v46 del juego dentro de `dist/index.html`). Incluye Discord Rich Presence.

## Lo más rápido: obtener el .exe sin instalar nada

1. Crea un repositorio en GitHub y sube esta carpeta (en la web: "uploading an existing file", arrastra todo el contenido).
2. En GitHub: Settings > Actions > General > Workflow permissions > "Read and write permissions".
3. Pestaña Actions > "Release" > Run workflow. En unos 10-15 min aparecen los instaladores de Windows, macOS y Linux en la sección Releases (o como archivos del workflow).

Para las actualizaciones automáticas (opcional, después) sigue la sección "Actualizaciones automáticas" de abajo y pon `"createUpdaterArtifacts": true` en `src-tauri/tauri.conf.json`.

---
## Actualizaciones automáticas (opcional)
El juego está en `dist/index.html`. Para actualizar el juego, reemplaza ese archivo.

## Preparación (una sola vez)

1. Crea un repositorio **público** en GitHub y sube esta carpeta (`git init`, `git add -A`, `git commit`, `git push`).
   Debe ser público para que el juego pueda consultar las actualizaciones sin iniciar sesión.
2. Instala Node.js. En una terminal, dentro de esta carpeta: `npm install`
3. Genera la clave de firma de actualizaciones: `npx tauri signer generate -w marea.key`
   - Guarda `marea.key` y la contraseña. Nunca los subas a GitHub (ya está en `.gitignore`).
   - Copia la **clave pública** que muestra el comando en `src-tauri/tauri.conf.json`, en `pubkey`.
   - En ese mismo archivo cambia `TU_USUARIO/TU_REPO` por los de tu repositorio.
4. En GitHub: Settings > Secrets and variables > Actions > New repository secret:
   - `TAURI_SIGNING_PRIVATE_KEY`: el contenido del archivo `marea.key`
   - `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`: la contraseña que elegiste
5. En GitHub: Settings > Actions > General > Workflow permissions > "Read and write permissions".

## Publicar una versión (cada vez que actualices el juego)

1. Reemplaza `dist/index.html` por la nueva versión del juego.
2. Ejecuta: `npm run release 1.0.0` (usa un número mayor en cada versión: 1.0.1, 1.1.0, ...).
3. GitHub compila para Windows, macOS y Linux (unos 10-15 min) y crea la página de descargas en la sección "Releases".
4. Quien ya tenga el juego verá "NUEVA VERSIÓN" en el menú principal. Pulsa U o haz clic en el aviso y se actualiza solo.

## Discord

La ID de aplicación ya está en `src-tauri/src/lib.rs`. Para que salga el logo, en discord.com/developers > tu aplicación > Rich Presence > Art Assets, sube una imagen llamada `logo`.
El estado se actualiza solo mientras Discord está abierto.

## Probar en tu PC sin publicar

Necesitas Rust (rustup.rs) y, en Windows, las "Build Tools de Visual Studio" con C++. Luego: `npm run dev`
