// Archi-X - Modelos de datos centrales
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use chrono::{DateTime, Local};
use blake3::Hash;
use std::collections::HashSet;

/// Tema de media para clasificacion automatica
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MediaTheme {
    // Imagenes
    CapturasPantalla,
    FotosPersonales,
    Wallpapers,
    IAGenerada,
    Diagramas,
    IconosLogos,
    Juegos,
    OtrasImagenes,
    // Audio
    Musica,
    Grabaciones,
    WhatsAppAudio,
    Podcasts,
    EfectosSonido,
    OtroAudio,
    // Video
    CapturasVideo,
    Personales,
    Tutoriales,
    PeliculasSeries,
    OtroVideo,
    // Vectores
    SVG_INICADE,
    EPS_AI,
    // Documentos
    CV,
    Legales,
    Manuales,
    Notas,
    Planes,
    Convocatorias,
    PDFs,
    HojasCalculo,
    Presentaciones,
    OtrosDocumentos,
    // Codigo/Scripts
    ScriptsBatch,
    ScriptsPowerShell,
    ScriptsBash,
    ScriptsPython,
    Configuracion,
    SQL,
    Backups,
    Instaladores,
    ArchivoFuente,
    OtroComprimido,
    // ISOs
    ISOsWindows,
    ISOsLinux,
    ISOsOtras,
    // Imagenes disco
    IMGsDisco,
    // Fuentes
    FuentesTTF,
    FuentesOTF,
    FuentesWeb,
    // Especiales
    Corruptos,
    Vacios,
    SinClasificar,
}

impl MediaTheme {
    pub fn label(&self) -> &'static str {
        match self {
            MediaTheme::CapturasPantalla => "Capturas de pantalla",
            MediaTheme::FotosPersonales => "Fotos personales",
            MediaTheme::Wallpapers => "Fondos de pantalla",
            MediaTheme::IAGenerada => "Imagenes IA",
            MediaTheme::Diagramas => "Diagramas",
            MediaTheme::IconosLogos => "Iconos y logos",
            MediaTheme::Juegos => "Juegos",
            MediaTheme::OtrasImagenes => "Otras imagenes",
            MediaTheme::Musica => "Musica",
            MediaTheme::Grabaciones => "Grabaciones",
            MediaTheme::WhatsAppAudio => "WhatsApp audio",
            MediaTheme::Podcasts => "Podcasts",
            MediaTheme::EfectosSonido => "Efectos de sonido",
            MediaTheme::OtroAudio => "Otro audio",
            MediaTheme::CapturasVideo => "Capturas de video",
            MediaTheme::Personales => "Personales",
            MediaTheme::Tutoriales => "Tutoriales",
            MediaTheme::PeliculasSeries => "Peliculas y series",
            MediaTheme::OtroVideo => "Otro video",
            MediaTheme::SVG_INICADE => "Vectores SVG",
            MediaTheme::EPS_AI => "Vectores EPS/AI",
            MediaTheme::CV => "CV",
            MediaTheme::Legales => "Legales",
            MediaTheme::Manuales => "Manuales",
            MediaTheme::Notas => "Notas",
            MediaTheme::Planes => "Planes",
            MediaTheme::Convocatorias => "Convocatorias",
            MediaTheme::PDFs => "PDFs",
            MediaTheme::HojasCalculo => "Hojas de calculo",
            MediaTheme::Presentaciones => "Presentaciones",
            MediaTheme::OtrosDocumentos => "Otros documentos",
            MediaTheme::ScriptsBatch => "Scripts .bat",
            MediaTheme::ScriptsPowerShell => "Scripts .ps1",
            MediaTheme::ScriptsBash => "Scripts .sh",
            MediaTheme::ScriptsPython => "Scripts .py",
            MediaTheme::Configuracion => "Configuracion",
            MediaTheme::SQL => "SQL",
            MediaTheme::Backups => "Backups",
            MediaTheme::Instaladores => "Instaladores",
            MediaTheme::ArchivoFuente => "Codigo fuente",
            MediaTheme::OtroComprimido => "Otros comprimidos",
            MediaTheme::ISOsWindows => "ISOs Windows",
            MediaTheme::ISOsLinux => "ISOs Linux",
            MediaTheme::ISOsOtras => "ISOs otras",
            MediaTheme::IMGsDisco => "Imagenes de disco",
            MediaTheme::FuentesTTF => "Fuentes TTF",
            MediaTheme::FuentesOTF => "Fuentes OTF",
            MediaTheme::FuentesWeb => "Fuentes web",
            MediaTheme::Corruptos => "Corruptos",
            MediaTheme::Vacios => "Vacios",
            MediaTheme::SinClasificar => "Sin clasificar",
        }
    }

    pub fn icon(&self) -> &'static str {
        match self {
            MediaTheme::CapturasPantalla => "S",
            MediaTheme::FotosPersonales => "P",
            MediaTheme::Wallpapers => "W",
            MediaTheme::IAGenerada => "I",
            MediaTheme::Diagramas => "D",
            MediaTheme::IconosLogos => "L",
            MediaTheme::Juegos => "G",
            MediaTheme::OtrasImagenes => "M",
            MediaTheme::Musica => "A",
            MediaTheme::Grabaciones => "R",
            MediaTheme::WhatsAppAudio => "W",
            MediaTheme::Podcasts => "C",
            MediaTheme::EfectosSonido => "E",
            MediaTheme::OtroAudio => "O",
            MediaTheme::CapturasVideo => "V",
            MediaTheme::Personales => "Y",
            MediaTheme::Tutoriales => "T",
            MediaTheme::PeliculasSeries => "F",
            MediaTheme::OtroVideo => "X",
            MediaTheme::SVG_INICADE => "S",
            MediaTheme::EPS_AI => "V",
            MediaTheme::CV => "C",
            MediaTheme::Legales => "G",
            MediaTheme::Manuales => "M",
            MediaTheme::Notas => "N",
            MediaTheme::Planes => "P",
            MediaTheme::Convocatorias => "B",
            MediaTheme::PDFs => "P",
            MediaTheme::HojasCalculo => "H",
            MediaTheme::Presentaciones => "Z",
            MediaTheme::OtrosDocumentos => "J",
            MediaTheme::ScriptsBatch => "B",
            MediaTheme::ScriptsPowerShell => "1",
            MediaTheme::ScriptsBash => "2",
            MediaTheme::ScriptsPython => "3",
            MediaTheme::Configuracion => "K",
            MediaTheme::SQL => "Q",
            MediaTheme::Backups => "U",
            MediaTheme::Instaladores => "6",
            MediaTheme::ArchivoFuente => "7",
            MediaTheme::OtroComprimido => "8",
            MediaTheme::ISOsWindows => "9",
            MediaTheme::ISOsLinux => "0",
            MediaTheme::ISOsOtras => "4",
            MediaTheme::IMGsDisco => "5",
            MediaTheme::FuentesTTF => "F",
            MediaTheme::FuentesOTF => "F",
            MediaTheme::FuentesWeb => "F",
            MediaTheme::Corruptos => "!",
            MediaTheme::Vacios => "_",
            MediaTheme::SinClasificar => "-",
        }
    }
}

impl TryFrom<u8> for MediaTheme {
    type Error = ();
    fn try_from(v: u8) -> Result<Self, Self::Error> {
        match v {
            0 => Ok(MediaTheme::CapturasPantalla),
            1 => Ok(MediaTheme::FotosPersonales),
            2 => Ok(MediaTheme::Wallpapers),
            3 => Ok(MediaTheme::IAGenerada),
            4 => Ok(MediaTheme::Diagramas),
            5 => Ok(MediaTheme::IconosLogos),
            6 => Ok(MediaTheme::Juegos),
            7 => Ok(MediaTheme::OtrasImagenes),
            8 => Ok(MediaTheme::Musica),
            9 => Ok(MediaTheme::Grabaciones),
            10 => Ok(MediaTheme::WhatsAppAudio),
            11 => Ok(MediaTheme::Podcasts),
            12 => Ok(MediaTheme::EfectosSonido),
            13 => Ok(MediaTheme::OtroAudio),
            14 => Ok(MediaTheme::CapturasVideo),
            15 => Ok(MediaTheme::Personales),
            16 => Ok(MediaTheme::Tutoriales),
            17 => Ok(MediaTheme::PeliculasSeries),
            18 => Ok(MediaTheme::OtroVideo),
            19 => Ok(MediaTheme::SVG_INICADE),
            20 => Ok(MediaTheme::EPS_AI),
            21 => Ok(MediaTheme::CV),
            22 => Ok(MediaTheme::Legales),
            23 => Ok(MediaTheme::Manuales),
            24 => Ok(MediaTheme::Notas),
            25 => Ok(MediaTheme::Planes),
            26 => Ok(MediaTheme::Convocatorias),
            27 => Ok(MediaTheme::PDFs),
            28 => Ok(MediaTheme::HojasCalculo),
            29 => Ok(MediaTheme::Presentaciones),
            30 => Ok(MediaTheme::OtrosDocumentos),
            31 => Ok(MediaTheme::ScriptsBatch),
            32 => Ok(MediaTheme::ScriptsPowerShell),
            33 => Ok(MediaTheme::ScriptsBash),
            34 => Ok(MediaTheme::ScriptsPython),
            35 => Ok(MediaTheme::Configuracion),
            36 => Ok(MediaTheme::SQL),
            37 => Ok(MediaTheme::Backups),
            38 => Ok(MediaTheme::Instaladores),
            39 => Ok(MediaTheme::ArchivoFuente),
            40 => Ok(MediaTheme::OtroComprimido),
            41 => Ok(MediaTheme::ISOsWindows),
            42 => Ok(MediaTheme::ISOsLinux),
            43 => Ok(MediaTheme::ISOsOtras),
            44 => Ok(MediaTheme::IMGsDisco),
            45 => Ok(MediaTheme::FuentesTTF),
            46 => Ok(MediaTheme::FuentesOTF),
            47 => Ok(MediaTheme::FuentesWeb),
            48 => Ok(MediaTheme::Corruptos),
            49 => Ok(MediaTheme::Vacios),
            _ => Ok(MediaTheme::SinClasificar),
        }
    }
}

/// Tipo de proyecto detectado
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ProjectType {
    NodeJs,
    Rust,
    Python,
    Go,
    JavaMaven,
    JavaGradle,
    Dotnet,
    Docker,
    Generic,
    Unknown,
}

impl ProjectType {
    pub fn from_markers(markers: &HashSet<String>) -> Self {
        if markers.iter().any(|m| m == "package.json") {
            return ProjectType::NodeJs;
        }
        if markers.iter().any(|m| m == "Cargo.toml") {
            return ProjectType::Rust;
        }
        if markers.iter().any(|m| m == "pyproject.toml" || m == "requirements.txt") {
            return ProjectType::Python;
        }
        if markers.iter().any(|m| m == "go.mod") {
            return ProjectType::Go;
        }
        if markers.iter().any(|m| m == "pom.xml") {
            return ProjectType::JavaMaven;
        }
        if markers.iter().any(|m| m == "build.gradle") {
            return ProjectType::JavaGradle;
        }
        if markers.iter().any(|m| m.ends_with(".sln") || m.ends_with(".csproj")) {
            return ProjectType::Dotnet;
        }
        if markers.iter().any(|m| m == "Dockerfile") {
            return ProjectType::Docker;
        }
        ProjectType::Generic
    }

    pub fn label(&self) -> &'static str {
        match self {
            ProjectType::NodeJs => "Node.js",
            ProjectType::Rust => "Rust",
            ProjectType::Python => "Python",
            ProjectType::Go => "Go",
            ProjectType::JavaMaven => "Java/Maven",
            ProjectType::JavaGradle => "Java/Gradle",
            ProjectType::Dotnet => ".NET",
            ProjectType::Docker => "Docker",
            ProjectType::Generic => "Generico",
            ProjectType::Unknown => "Desconocido",
        }
    }
}

/// Marcadores de proyecto (archivos que indican RAIZ de proyecto)
pub const PROJECT_MARKERS: &[&str] = &[
    "package.json", "pnpm-lock.yaml", "yarn.lock", "package-lock.json",
    "Cargo.toml", "Cargo.lock", "rust-toolchain.toml",
    "pyproject.toml", "setup.py", "requirements.txt", "Pipfile", "poetry.lock", "uv.lock",
    "go.mod", "go.sum", "go.work",
    "pom.xml", "build.gradle", "build.gradle.kts", "settings.gradle", "gradle-wrapper.jar",
    "*.sln", "*.csproj", "*.fsproj", "*.vbproj", "global.json", "NuGet.config",
    "CMakeLists.txt", "Makefile", "meson.build", "conanfile.txt", "vcpkg.json",
    ".csproj", "Dockerfile", "docker-compose.yml", ".dockerignore",
    ".git",
];

/// Hash Blake3 para deduplicacion
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Blake3Hash(pub Hash);

impl Serialize for Blake3Hash {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0.to_hex())
    }
}

impl<'de> Deserialize<'de> for Blake3Hash {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        let bytes = hex_to_bytes(&s).map_err(|_| serde::de::Error::custom("hash hex invalido"))?;
        let arr: [u8; 32] = bytes.as_slice().try_into().map_err(|_| serde::de::Error::custom("blake3 hash length"))?;
        Ok(Blake3Hash(Hash::from_bytes(arr)))
    }
}

fn hex_to_bytes(s: &str) -> Result<Vec<u8>, ()> {
    if s.len() % 2 != 0 { return Err(()); }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).map_err(|_| ()))
        .collect()
}

/// Categoria principal
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Category {
    Proyectos,
    Assets,
    Media,
    Docs,
    Builds,
    Temp,
    Meta,
    Programas,
    Externos,
    Unknown,
}

impl Category {
    pub fn label(&self) -> &'static str {
        match self {
            Category::Proyectos => "Proyectos",
            Category::Assets => "Recursos",
            Category::Media => "Multimedia",
            Category::Docs => "Documentos",
            Category::Builds => "Compilados",
            Category::Temp => "Temporales",
            Category::Meta => "Metadatos",
            Category::Programas => "Programas",
            Category::Externos => "Externos",
            Category::Unknown => "Sin categoria",
        }
    }

    pub fn icon(&self) -> &'static str {
        match self {
            Category::Proyectos => "C",
            Category::Assets => "R",
            Category::Media => "M",
            Category::Docs => "D",
            Category::Builds => "B",
            Category::Temp => "T",
            Category::Meta => "M",
            Category::Programas => "P",
            Category::Externos => "E",
            Category::Unknown => "?",
        }
    }

    pub fn all() -> Vec<Category> {
        vec![
            Category::Proyectos,
            Category::Assets,
            Category::Media,
            Category::Docs,
            Category::Builds,
            Category::Temp,
            Category::Meta,
            Category::Programas,
            Category::Externos,
        ]
    }

    pub fn from_path(path: &Path, root: &Path) -> Self {
        let rel = path.strip_prefix(root).unwrap_or(path);
        let first = rel.components().next()
            .and_then(|c| c.as_os_str().to_str())
            .unwrap_or("")
            .to_lowercase();

        match first.as_str() {
            "00_proyectos" => Category::Proyectos,
            "01_assets" => Category::Assets,
            "02_media" => Category::Media,
            "03_docs" => Category::Docs,
            "04_builds" => Category::Builds,
            "05_temp" => Category::Temp,
            "06_meta" => Category::Temp,
            _ => Category::Unknown,
        }
    }
}

impl TryFrom<u8> for Category {
    type Error = ();
    fn try_from(v: u8) -> Result<Self, Self::Error> {
        match v {
            0 => Ok(Category::Proyectos),
            1 => Ok(Category::Assets),
            2 => Ok(Category::Media),
            3 => Ok(Category::Docs),
            4 => Ok(Category::Builds),
            5 => Ok(Category::Temp),
            6 => Ok(Category::Meta),
            7 => Ok(Category::Programas),
            8 => Ok(Category::Externos),
            _ => Ok(Category::Unknown),
        }
    }
}

/// Tipo de archivo
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FileKind {
    Image,
    Video,
    Audio,
    Document,
    Archive,
    Code,
    Executable,
    Font,
    Data,
    Other,
    Vector,
    Pdf,
    Folder,
}

impl FileKind {
    pub fn from_path(path: &Path) -> Self {
        if path.is_dir() {
            return FileKind::Folder;
        }
        let ext = path.extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_lowercase())
            .unwrap_or_default();

        match ext.as_str() {
            "svg" | "ai" | "eps" => FileKind::Vector,
            "pdf" => FileKind::Pdf,
            "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp" | "tiff" | "ico" | "heic" | "avif" => FileKind::Image,
            "mp3" | "wav" | "flac" | "ogg" | "opus" | "m4a" | "aac" | "wma" => FileKind::Audio,
            "mp4" | "mkv" | "webm" | "avi" | "mov" | "flv" | "wmv" | "m4v" => FileKind::Video,
            "pdf" | "docx" | "doc" | "odt" | "rtf" | "txt" | "md" | "xlsx" | "xls" | "ods" | "csv" | "tsv" | "pptx" | "ppt" | "odp" => FileKind::Document,
            "zip" | "rar" | "7z" | "tar" | "gz" | "bz2" | "xz" | "tgz" => FileKind::Archive,
            "rs" | "py" | "js" | "ts" | "jsx" | "tsx" | "html" | "css" | "json" | "toml" | "yaml" | "yml" | "bat" | "cmd" | "ps1" | "sh" | "sql" | "c" | "cpp" | "h" | "hpp" | "java" | "go" | "rb" | "php" | "xml" => FileKind::Code,
            "exe" | "msi" | "apk" | "deb" | "rpm" | "appimage" => FileKind::Executable,
            "ttf" | "otf" | "woff" | "woff2" => FileKind::Font,
            "db" | "sqlite" | "sqlite3" => FileKind::Data,
            _ => FileKind::Other,
        }
    }

    pub fn icon(&self) -> &'static str {
        match self {
            FileKind::Folder => "[]",
            FileKind::Image => "IM",
            FileKind::Audio => "AU",
            FileKind::Video => "VI",
            FileKind::Document => "DO",
            FileKind::Archive => "AR",
            FileKind::Code => "CO",
            FileKind::Executable => "EX",
            FileKind::Font => "FU",
            FileKind::Data => "DB",
            FileKind::Other => "??",
            FileKind::Vector => "VG",
            FileKind::Pdf => "PD",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            FileKind::Folder => "Carpeta",
            FileKind::Image => "Imagen",
            FileKind::Audio => "Audio",
            FileKind::Video => "Video",
            FileKind::Document => "Documento",
            FileKind::Archive => "Comprimido",
            FileKind::Code => "Codigo",
            FileKind::Executable => "Ejecutable",
            FileKind::Font => "Fuente",
            FileKind::Data => "Base de datos",
            FileKind::Other => "Otro",
            FileKind::Vector => "Vector",
            FileKind::Pdf => "PDF",
        }
    }

    pub fn sidebar_kinds() -> Vec<FileKind> {
        vec![
            FileKind::Image,
            FileKind::Video,
            FileKind::Audio,
            FileKind::Document,
            FileKind::Archive,
            FileKind::Code,
            FileKind::Executable,
            FileKind::Font,
            FileKind::Data,
            FileKind::Vector,
            FileKind::Pdf,
            FileKind::Other,
        ]
    }
}

impl TryFrom<u8> for FileKind {
    type Error = ();
    fn try_from(v: u8) -> Result<Self, Self::Error> {
        match v {
            0 => Ok(FileKind::Image),
            1 => Ok(FileKind::Video),
            2 => Ok(FileKind::Audio),
            3 => Ok(FileKind::Document),
            4 => Ok(FileKind::Archive),
            5 => Ok(FileKind::Code),
            6 => Ok(FileKind::Executable),
            7 => Ok(FileKind::Font),
            8 => Ok(FileKind::Data),
            9 => Ok(FileKind::Other),
            10 => Ok(FileKind::Vector),
            11 => Ok(FileKind::Pdf),
            12 => Ok(FileKind::Folder),
            _ => Ok(FileKind::Other),
        }
    }
}

/// Entrada de archivo indexada
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileEntry {
    pub id: i64,
    pub path: PathBuf,
    pub name: String,
    pub name_lower: String,
    pub size: u64,
    pub modified: DateTime<Local>,
    pub created: DateTime<Local>,
    pub hash: Option<Blake3Hash>,
    pub category: Category,
    pub kind: FileKind,
    pub mime: String,
    pub tags: Vec<String>,
    pub is_hidden: bool,
    pub is_symlink: bool,
    pub parent_id: Option<i64>,
    pub depth: u8,
    pub thumbnail: Option<PathBuf>,
    pub theme: MediaTheme,
    pub is_backup: bool,
    pub is_deleted: bool,
}

impl FileEntry {
    pub fn new(path: &Path, root: &Path, hash: Option<Blake3Hash>) -> anyhow::Result<Self> {
        let meta = std::fs::metadata(path)?;
        let name = path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();
        let rel = path.strip_prefix(root).unwrap_or(path);
        let depth = rel.components().count() as u8;
        let is_dir = meta.is_dir();
        let kind = if is_dir { FileKind::Folder } else { FileKind::from_path(path) };
        let theme = MediaTheme::SinClasificar;

        Ok(FileEntry {
            id: 0,
            path: path.to_path_buf(),
            name: name.clone(),
            name_lower: name.to_lowercase(),
            size: if is_dir { 0 } else { meta.len() },
            modified: DateTime::from(meta.modified()?),
            created: DateTime::from(meta.created().unwrap_or_else(|_| meta.modified().unwrap_or(std::time::SystemTime::UNIX_EPOCH))),
            hash,
            category: Category::from_path(path, root),
            kind,
            mime: mime_guess::from_path(path).first_or_octet_stream().to_string(),
            tags: Vec::new(),
            is_hidden: false,
            is_symlink: meta.file_type().is_symlink(),
            parent_id: None,
            depth,
            thumbnail: None,
            theme,
            is_backup: false,
            is_deleted: false,
        })
    }

    pub fn size_human(&self) -> String {
        const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];
        let mut size = self.size as f64;
        let mut unit = 0;
        while size >= 1024.0 && unit < UNITS.len() - 1 {
            size /= 1024.0;
            unit += 1;
        }
        format!("{:.1} {}", size, UNITS[unit])
    }

    pub fn modified_human(&self) -> String {
        self.modified.format("%d/%m/%Y %H:%M").to_string()
    }

    pub fn is_dir(&self) -> bool {
        self.kind == FileKind::Folder
    }

    pub fn is_valid(&self) -> bool {
        if self.size == 0 { return false; }
        std::fs::metadata(&self.path).is_ok()
    }
}

/// Grupo de duplicados (mismo hash)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DuplicateGroup {
    pub hash: Blake3Hash,
    pub size: u64,
    pub count: usize,
    pub files: Vec<FileEntry>,
    pub keeper_index: Option<usize>,
}

/// Filtros de busqueda
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SearchFilter {
    pub query: String,
    pub categories: Vec<Category>,
    pub kinds: Vec<FileKind>,
    pub min_size: Option<u64>,
    pub max_size: Option<u64>,
    pub date_from: Option<DateTime<Local>>,
    pub date_to: Option<DateTime<Local>>,
    pub tags: Vec<String>,
    pub has_duplicates: bool,
    pub only_duplicates: bool,
}

/// Configuracion de la app
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub root_path: PathBuf,
    pub thumb_size: u32,
    pub thumb_quality: u8,
    pub auto_scan: bool,
    pub scan_interval_secs: u64,
    pub show_hidden: bool,
    pub theme: Theme,
    pub window_state: Option<WindowState>,
    pub sounds_enabled: bool,
    pub ai_enabled: bool,
    pub sync_enabled: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        let root_path = directories::UserDirs::new()
            .and_then(|d| d.document_dir().map(|p| p.to_path_buf()))
            .unwrap_or_else(|| PathBuf::from("."))
            .join("Archi-X");

        Self {
            root_path,
            thumb_size: 128,
            thumb_quality: 80,
            auto_scan: false,
            scan_interval_secs: 300,
            show_hidden: false,
            theme: Theme::Dark,
            window_state: None,
            sounds_enabled: true,
            ai_enabled: false,
            sync_enabled: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Theme {
    Dark,
    Light,
    System,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindowState {
    pub width: f32,
    pub height: f32,
    pub x: Option<f32>,
    pub y: Option<f32>,
    pub maximized: bool,
}