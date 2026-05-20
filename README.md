# BO2 | BO3 Audio Tools

Herramienta de edición de audio para modding de *Call of Duty: Black Ops II* y *Black Ops III*. Permite visualizar, reproducir, reemplazar y exportar (tanto de manera individual como por lotes) los archivos de audio binarios (`.sabs` / `.sabl`) directamente desde una interfaz de escritorio, sin necesidad de conocimientos técnicos avanzados.

---

## ¿Qué es?

BO2 y BO3 almacenan sus efectos de sonido, música y voces en archivos de banco de audio propietarios (`.sabs` y `.sabl`). Este programa actúa como un editor visual para esos archivos, replicando y extendiendo la funcionalidad de [Black Ops II Sound Studio](https://github.com/master131/Black-Ops-II-Sound-Studio.git) con mejoras de rendimiento, internacionalización y exportación por lotes.

**Juegos compatibles:**
- Call of Duty: Black Ops II (T6 | formato `sabs` y `sabl`)
- Call of Duty: Black Ops III (T7 | formato `sabs` y `sabl`)

**Formatos de audio soportados:** FLAC, PCM S16, MP3 (lectura); FLAC, WAV, MP3 (escritura/reemplazo).

> [!WARNING]
> Call of Duty: Infinite Warfare (T8 | formato `sabs` y `sabl`) no se hizo pruebas por lo que no se asegura su compatibilidad, pero deberia serlo ya que usa el mismo motor que el BO3.

---

> [!TIP]
> Se recomienda hacer una copia de seguridad del archivo original (`.sabs` o `.sabl`) antes de realizar cualquier reemplazo.

## Guía de Usuario

### 1. Abrir un archivo de banco de audio

Haz clic en el botón **ABRIR** en sección de bienvenida o en la barra superior y selecciona un archivo `.sabs` o `.sabl` desde tu instalación del juego o tu proyecto de modding.

![Paso 1: Abrir archivo de banco de audio](./public/img/welcome.png)

### 2. Explorar y reproducir entradas

La tabla central muestra todas las entradas de audio del banco. Haz clic en una entrada para seleccionarla. Pulsa **espacio** o haz clic derecho → **Reproducir** para preescuchar el audio directamente en la app.

![Paso 2: Tabla de entradas y reproductor](./public/img/options.png)

### 3. Reemplazar un audio individual

Haz clic derecho sobre la entrada que deseas reemplazar y selecciona **Reemplazar audio**. Elige el archivo de reemplazo (`.flac`, `.wav`, `.mp3`, etc.) y la aplicación lo convertirá automáticamente al formato original de la entrada.

![Paso 3: Reemplazo individual](./public/img/replace-1.png)

> **Requisito:** FFmpeg debe estar disponible y el modo de guardado en Recalculate. Ver sección de Configuración.

> **Descarga FFmpeg:** [https://ffmpeg.org/releases/ffmpeg-8.1.1.tar.xz] y en ajustes selecciona la ruta donde guardaste ffmpeg.exe.

### 3.1 Exportar un audio individual

Haz clic derecho sobre la entrada que deseas exportar y selecciona **Exportar audio**. Elige la carpeta de destino y la aplicación lo exportará automáticamente al formato original de la entrada.

![Paso 3.1: Exportar audio](./public/img/export-1.png)

### 4. Reemplazo y exportación por lotes

Selecciona múltiples entradas (clic + arrastre, o clic + Shift/Ctrl) y utiliza los botones que aparecen en la barra superior:

- **⚡REEMPLAZO LOTE** — Reemplaza varias entradas a la vez.
- **⬇ EXPORTAR** — Exporta los audios seleccionados a una carpeta de tu elección.

Los archivos exportados usan su nombre interno del juego si está disponible en el diccionario de nombres, o `Sound #N.ext` como fallback.

![Paso 4: Reemplazo y exportación por lotes](./public/img/batch.png)

### 5. Guardar el archivo modificado

- **GUARDAR** — Sobreescribe el archivo original.
- **GUARDAR COMO** — Guarda una copia en una nueva ubicación (recomendado para mantener el original intacto).

### 6. Configuración (FFmpeg e idioma)

Abre el panel de configuración con el botón **⚙** en la barra superior.

- **FFmpeg:** Descarga el ffmpeg y selecciona `ffmpeg.exe` en la ruta donde lo guardaste (no debes ejecutar ffmpeg.exe, solo descargarlo y seleccionar la ruta). El indicador verde confirma que fue detectado correctamente.
- **Modo de guardado:** Elige entre *Recalculate* (recomendado) o *In-Place* (experimental).
- **Música de fondo:** Puedes pausar/reanudar y ajustar el volumen del audio de fondo.
- **Idioma:** Cambia entre Español e Inglés sin reiniciar la aplicación.

![Paso 5: Panel de configuración con selector de idioma](./public/img/settings.png)

---

---
## Para Desarrolladores

### Stack Tecnológico

| Capa | Tecnología |
|---|---|
| Frontend | React 19 + TypeScript + Vite |
| Estilos | TailwindCSS v4 |
| Backend | Rust (lógica de formato binario) |
| Bridge | Tauri v2 |
| Conversión | FFmpeg (proceso externo) |
| i18n | react-i18next + i18next |

### Estructura del Proyecto

```
bo2-sound-studio/
├── src/                     # Frontend React/TypeScript
│   ├── components/          # Componentes de UI
│   ├── hooks/               # useTauriCommands (bridge React↔Tauri)
│   ├── locales/             # Traducciones (es.json, en.json)
│   └── i18n.ts              # Configuración i18next
├── src-tauri/
│   ├── src/
│   │   ├── commands.rs      # Comandos Tauri (#[tauri::command])
│   │   ├── format/          # Lector/escritor binario (.sabs/.sabl)
│   │   ├── replacement/     # Lógica de reemplazo (single/batch)
│   │   └── converter/       # Bridge FFmpeg
│   └── binaries/            # FFmpeg bundleado (no se incluye en el proyecto)
└── tauri.conf.json
```

### Configuración de FFmpeg Bundleado

Para distribuir la app con FFmpeg incluido (zero-setup para el usuario final):

1. Obtén el target triple de tu sistema:
   ```bash
   rustc -Vv | grep host
   # Ejemplo: host: x86_64-pc-windows-msvc
   ```
2. Descarga `ffmpeg.exe` y renómbralo con el target triple:
   ```
   ffmpeg-x86_64-pc-windows-msvc.exe
   ```
3. Colócalo en `src-tauri/binaries/`.
4. El archivo `tauri.conf.json` ya está configurado con `externalBin: ["binaries/ffmpeg"]`.

En producción, el ejecutable se instala junto a la app y el backend lo detecta automáticamente en `bin/ffmpeg.exe` o directamente en el directorio del ejecutable (el peso de la app final será mayor debido a ffmpeg y por eso no se incluye en el proyecto).

### Compilar y Ejecutar

```bash
# Clonar el repositorio
git clone https://github.com/adcode101/bo2-bo3-audio-tools.git
cd bo2-bo3-audio-tools

# Instalar dependencias de Node
pnpm install

# Modo desarrollo (hot-reload)
pnpm tauri dev

# Build de producción (genera instalador en src-tauri/target/release/bundle/)
# pnpm tauri build
```

**Dependencias del sistema:**
- [Rust](https://rustup.rs/) (stable, 1.77+)
- [Node.js](https://nodejs.org/) (18+) + pnpm
- [FFmpeg](https://ffmpeg.org/) (para reemplazo de audio)

---

## Créditos

Este proyecto no hubiera sido posible sin el trabajo previo de la comunidad:

- Al equipo de **master131** — [Black Ops II Sound Studio](https://github.com/master131/Black-Ops-II-Sound-Studio.git) original en C#. Su análisis del formato binario `.sabs`/`.sabl` es la base de toda la lógica de lectura/escritura de este proyecto.
- **Comunidad de modding de Black Ops II y III** — Por documentar el formato de los bancos de audio, los diccionarios de nombres y los comportamientos del motor T6/T7 a lo largo de los años.
- **Contribuidores de FFmpeg** — Por proporcionar la herramienta de conversión de audio libre y gratuita en la que se basa el motor de reemplazo.
- **Música:**
    - **Música de fondo:** - Creado por el equipo de sonido y música del custom map [FARM SURVIVAL](https://steamcommunity.com/sharedfiles/filedetails/?id=3626955596&searchtext=farm)
    - **Composición original:** - Propiedad de Activision / Treyarch
- **Imágen:**
    - **Imágen de fondo:** - Creado por el usuario de reddit [r/CODZombies](https://www.reddit.com/r/CODZombies/), ver en: (https://i.imgur.com/4louWCy.jpeg)
    - **Ilustración de referencia** - Propiedad de Activision / Treyarch

---

## Aviso Legal

Este proyecto es de código abierto, sin fines de lucro, desarrollado con propósitos educativos y para facilitar la creación de mods para juegos de *Call of Duty*.

**BO2 | BO3 Audio Tools** no está afiliado, respaldado ni aprobado por Activision Publishing, Inc. ni por Treyarch. Todos los nombres de juegos, logos, personajes, nombres de audio y demás activos de *Call of Duty: Black Ops II* y *Call of Duty: Black Ops III* son marcas registradas y propiedad intelectual de sus respectivos dueños (Activision / Treyarch). Este software no distribuye, extrae ni reproduce ningún activo protegido por derechos de autor; únicamente proporciona una interfaz técnica para que los usuarios gestionen archivos que ya poseen legalmente.

El uso de este software es responsabilidad exclusiva del usuario final. Los autores no se hacen responsables de ningún uso indebido del programa.
