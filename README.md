<div align="center">

# Archi-X

### Organizador de archivos inteligente para Windows y Linux

**Un gestor de biblioteca personal nativo, rapido y privado. Sin nube. Sin telemetria.**

[![Rust](https://img.shields.io/badge/Rust-1.70%2B-orange?logo=rust)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Platform](https://img.shields.io/badge/Platform-Windows%20%7C%20Linux-lightgrey)](#)
[![Release](https://img.shields.io/badge/Release-v1.0.0-green)](https://github.com/elalc/archi-x/releases)

[Descargar](#-descarga) · [Documentacion](#-documentacion) · [Capturas](#-capturas) · [Contribuir](#-contribuir)

</div>

---

## Que es Archi-X?

**Archi-X** es un **organizador de archivos** de escritorio, nativo y de codigo abierto,
escrito en **Rust**. Piensa en el como una **biblioteca digital** para tu computadora:
escanea tus carpetas, entiende que contiene cada archivo y lo ordena por temas
(imagenes, audio, video, documentos, proyectos de codigo, etc.) para que encuentres
todo en segundos.

Esta disenado para ser un **organizador de escritorio** profesional: ligero, rapido,
con una interfaz oscura tipo estacion de trabajo Linux, y que funciona hasta en
hardware antiguo (procesadores Intel Atom).

### Por que Archi-X?

| Problema | Solucion de Archi-X |
|----------|---------------------|
| Escritorio lleno de archivos sin orden | Organiza automaticamente por tema |
| No encuentras ese archivo | Busqueda instantanea por nombre, tipo y contenido |
| Fotos repetidas ocupando espacio | Detecta duplicados reales por hash (no por nombre) |
| Miles de archivos revueltos | Crea carpetas equilibradas (max 500-1000 por carpeta) |
| Miedo a perder archivos al mover | Mueve (no copia) con reintento y registro de errores |
| Apps que envian tus datos a la nube | 100% local, sin cuenta, sin internet |

---

## Palabras clave (para quien busca algo similar)

organizador de archivos, organizador de escritorio, gestor de archivos, file organizer,
file manager, clasificador de archivos, biblioteca digital, deduplicador, detectar duplicados,
ordenar descargas, organizar fotos, Rust, egui, open source, privacidad, offline.

---

## Caracteristicas principales

- **Escaneo inteligente incremental** - Solo revisa lo nuevo o cambiado. No consume recursos en reposo.
- **Terminal de progreso en vivo** - Ves exactamente que hace el escaneo, con log copiable.
- **Clasificacion automatica** - Imagenes, audio, video, documentos, codigo, instaladores y mas.
- **Doble motor de deteccion**:
  1. Reglas por nombre/extension (instantaneo, 0 MB).
  2. **IA complementaria opcional** (ONNX, ultra ligera) para lo que las reglas no aciertan.
- **Deteccion de proyectos** - Reconoce package.json, Cargo.toml, .git y no toca sus archivos internos.
- **Duplicados reales** - Verificacion por hash Blake3/SHA256, nunca por nombre.
- **Papelera inteligente** - Lo borrado se marca como eliminado pero sigue visible hasta que cierras.
- **Archivos corruptos** - Se agrupan aparte, resaltados, sin romper el proceso.
- **Carpetas protegidas** - Sistema, Program Files y OpenCode jamas se tocan.
- **Multiplataforma** - Compila para Windows (incluso Atom) y Linux (Debian/Parrot).

---

## Descarga

Ve a la seccion **[Releases](https://github.com/elalc/archi-x/releases)** y baja el ejecutable directo (alias estable, no cambia de nombre):

- **Windows**: [`archi-x-latest.exe`](https://github.com/elalc/archi-x/releases/latest/download/archi-x-latest.exe) (portable, no requiere instalacion).
- **Zip versionada**: `archi-x-<version>-win64.zip` (se sube a cada release).

> CoinFlip: los binarios son portable s. Solo descomprime y ejecuta.

---

## Capturas

> Las capturas se agregan en cada release. La interfaz usa un tema oscuro profesional,
> tipo escritorio Linux, sin emojis ni brillos de neón.

```
+--------------------------------------------------------------+
| Archi-X   [Escanear] [Organizar] [Duplicados] [Config] [ ? ] |
+--------------------------------------------------------------+
|  Buscar...                                  1240 archivos    |
|-------------------------------------------------------------- |
|  [img] [img] [img] [img]   <- vista de iconos grandes        |
|  [aud] [vid] [doc] [cod]                                     |
|-------------------------------------------------------------- |
|  Escaneo: ##########..... 62%   log> ...                     |
+--------------------------------------------------------------+
```

---

## Compilar desde el codigo

 Requisitos: [Rust](https://rustup.rs) 1.70+ .

```bash
# Clonar
git clone https://github.com/elalc/archi-x.git
cd archi-x

# Compilar release optimizado
cargo build --release

# Ejecutar
cargo run --release
```

El binario queda en `target/release/archi-x`.

---

## Documentacion

- [Integracion de IA (complementaria)](scripts/AI_INTEGRATION.md) - Modelos ONNX ultra ligeros.
- [Modelos de datos](src/core/models.rs) - Categorias, temas y tipos soportados.

---

## Privacidad

Archi-X:

- **No envia nada a internet.** Todo el escaneo y la IA corren en tu maquina.
- **No requiere cuenta ni licencia.**
- **No lee carpetas del sistema** salvo que tu lo indiques explicitamente.

---

## Contribuir

1. Haz fork del repo.
2. Crea una rama: `git checkout -b feature/mi-mejora`.
3. Commit: `git commit -m "feat: ..."`.
4. Push y abre un Pull Request.

Reporta bugs en [Issues](https://github.com/elalc/archi-x/issues).

---

## Licencia

MIT. Ver [LICENSE](LICENSE).

---

<div align="center">

**Archi-X** - Organizador de archivos · biblioteca personal · Rust nativo

Hecho por [elalc](https://github.com/elalc)

</div>