use ignore::WalkBuilder;
use blake3::Hasher;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use anyhow::Result;
use crate::core::models::{FileEntry, Blake3Hash, MediaTheme, ProjectType, PROJECT_MARKERS, Category};
use crate::db::database::Database;
use tracing::{error, warn, info};

const BATCH_SIZE: usize = 100;
const HASH_THRESHOLD: u64 = 1024 * 1024; // Hash files > 1MB

/// Estadísticas del escaneo
#[derive(Debug)]
pub struct ScanStats {
    pub scanned: AtomicUsize,
    pub hashed: AtomicUsize,
    pub errors: AtomicUsize,
    pub total_size: AtomicU64,
    pub project_roots_found: AtomicUsize,
    pub orphan_files: AtomicUsize,
}

impl Default for ScanStats {
    fn default() -> Self {
        Self { 
            scanned: AtomicUsize::new(0), 
            hashed: AtomicUsize::new(0), 
            errors: AtomicUsize::new(0), 
            total_size: AtomicU64::new(0),
            project_roots_found: AtomicUsize::new(0),
            orphan_files: AtomicUsize::new(0),
        }
    }
}

impl ScanStats {
    pub fn get(&self) -> (usize, usize, usize, u64, usize, usize) {
        (
            self.scanned.load(Ordering::Relaxed),
            self.hashed.load(Ordering::Relaxed),
            self.errors.load(Ordering::Relaxed),
            self.total_size.load(Ordering::Relaxed),
            self.project_roots_found.load(Ordering::Relaxed),
            self.orphan_files.load(Ordering::Relaxed),
        )
    }
}

/// Escáner inteligente con detección de proyectos y protección
pub struct Scanner {
    root: PathBuf,
    db: Arc<Database>,
    stats: Arc<ScanStats>,
    /// Raíces de proyectos detectadas (rutas absolutas)
    project_roots: Arc<Mutex<std::collections::HashSet<PathBuf>>>,
    /// Folders que NO se deben tocar (sistema, Program Files, etc.)
    protected_system_paths: std::collections::HashSet<PathBuf>,
}

impl Scanner {
    pub fn new(root: PathBuf, db: Arc<Database>) -> Self {
        let protected_system_paths = Scanner::default_protected_paths();
        Self { 
            root, 
            db, 
            stats: Arc::new(ScanStats::default()), 
            project_roots: Arc::new(Mutex::new(std::collections::HashSet::new())),
            protected_system_paths,
        }
    }

    /// Rutas protegidas por defecto que NO deben tocarse
    fn default_protected_paths() -> std::collections::HashSet<PathBuf> {
        let mut set = std::collections::HashSet::new();
        
        // Rutas de sistema
        if let Ok(program_files) = std::env::var("ProgramFiles") {
            set.insert(PathBuf::from(program_files));
        }
        if let Ok(program_files_x86) = std::env::var("ProgramFiles(x86)") {
            set.insert(PathBuf::from(program_files_x86));
        }
        if let Some(programdata) = std::env::var("ProgramData").ok() {
            set.insert(PathBuf::from(programdata));
        }
        
        // Windows y sistema
        if let Ok(windir) = std::env::var("windir") {
            set.insert(PathBuf::from(windir));
        }
        
        // Cargar más rutas protegidas
        for var in &["USERPROFILE", "LOCALAPPDATA", "APPDATA"] {
            if let Ok(path) = std::env::var(var) {
                set.insert(PathBuf::from(path));
            }
        }
        
        set
    }

    /// Verificar si una ruta está dentro de un proyecto protegido
    fn is_in_project_root(&self, path: &Path) -> bool {
        let roots = self.project_roots.lock().unwrap();
        for root in roots.iter() {
            if path.starts_with(root) {
                return true;
            }
        }
        false
    }

    /// Verificar si una ruta está protegida (sistema o archivo)
    fn is_protected_path(&self, path: &Path) -> bool {
        // No tocar rutas de sistema
        for protected in &self.protected_system_paths {
            if path.starts_with(protected) {
                return true;
            }
        }
        
        // Proteger carpetas del sistema que podrían estar dentro de root
        let path_str = path.to_string_lossy().to_lowercase();
        for seg in &["windows", "program files", "programdata", "system32", "$recycle.bin", "recycler"] {
            if path_str.contains(seg) {
                return true;
            }
        }
        
        false
    }

    /// Detectar si una carpeta es raíz de proyecto
    fn is_project_root(path: &Path) -> bool {
        // Necesarios: .git o uno de los marcadores de proyecto
        let git_dir = path.join(".git");
        if git_dir.exists() {
            return true;
        }
        
        // Buscar marcadores de proyecto
        for marker in PROJECT_MARKERS {
            let marker_path = if marker.starts_with('*') {
                // Patrón como *.sln
                let pattern: &str = marker;
                // Buscar archivos que empiecen con cualquier cosa y terminen con el patrón
                // Para simplificar, buscamos directorios con .sln
                if let Ok(entries) = std::fs::read_dir(path) {
                    for entry in entries.flatten() {
                        let name = entry.file_name().to_string_lossy().to_lowercase();
                        let pattern_clean = pattern.trim_start_matches('*').trim_start_matches('.').to_lowercase();
                        if name == marker.to_lowercase() || name.starts_with(&pattern_clean) {
                            return true;
                        }
                    }
                }
                continue;
            } else {
                path.join(marker)
            };
            
            if marker_path.exists() {
                return true;
            }
        }
        
        false
    }

    /// Detectar tipo de proyecto basado en marcadores
    fn detect_project_type(&self, path: &Path) -> Option<ProjectType> {
        let mut markers = std::collections::HashSet::new();
        
        if let Ok(entries) = std::fs::read_dir(path) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_lowercase();
                for marker in PROJECT_MARKERS {
                    if name == marker.to_lowercase() || name.starts_with(&marker.trim_start_matches('*').trim_start_matches('.').to_lowercase()) {
                        markers.insert(marker.to_string());
                    }
                }
            }
        }
        
        if markers.is_empty() {
            return None;
        }
        
        // Detectar .git
        if path.join(".git").exists() {
            markers.insert(".git".to_string());
        }
        
        // Detectar directorios
        let dir_names: std::collections::HashSet<String> = if let Ok(entries) = std::fs::read_dir(path) {
            entries.flatten()
                .filter_map(|e| e.file_name().to_str().map(|s| s.to_lowercase()))
                .collect()
        } else {
            std::collections::HashSet::new()
        };
        
        if dir_names.contains("node_modules") {
            markers.insert("package.json".to_string());
        }
        if dir_names.contains("venv") || dir_names.contains(".venv") {
            markers.insert("requirements.txt".to_string());
        }
        
        Some(ProjectType::from_markers(&markers))
    }

    /// Clasificar tema de archivo huérfano basado en nombre, extensión y contenido
    fn classify_theme(path: &Path) -> MediaTheme {
        let name = path.file_name()
            .and_then(|n| n.to_str())
            .map(|s| s.to_lowercase())
            .unwrap_or_default();
        
        let ext = path.extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_lowercase())
            .unwrap_or_default();
        
        // Imágenes - heurísticas
        let image_exts = ["png", "jpg", "jpeg", "webp", "gif", "bmp", "tiff", "ico", "avif", "heic", "raw"];
        if image_exts.contains(&ext.as_str()) {
            if name.contains("captura") || name.contains("screenshot") || name.contains("snip") || name.contains("printscreen") {
                return MediaTheme::CapturasPantalla;
            }
            if name.contains("whatsapp") || name.contains("wa") || name.contains("img_") || name.contains("dsc_") {
                return MediaTheme::WhatsAppAudio; // También puede ser audio WA
            }
            if name.starts_with("img_") || name.starts_with("dsc_") || !name.contains("font") && !name.contains("icon") {
                // Verificar si es foto personal (heuristica)
                return MediaTheme::FotosPersonales;
            }
            if name.contains("wallpaper") || name.contains("fondo") || name.contains("background") {
                return MediaTheme::Wallpapers;
            }
            if name.contains("midjourney") || name.contains("stable") || name.contains("dall") || name.contains("generat") || name.contains("ai_") || name.contains("copilot") {
                return MediaTheme::IAGenerada;
            }
            if name.contains("logo") || name.contains("icon") || name.contains("favicon") || name.contains("branding") {
                return MediaTheme::IconosLogos;
            }
            if name.contains("game") || name.contains("minecraft") || name.contains("valorant") {
                return MediaTheme::Juegos;
            }
            if ext == "svg" || ext == "svgz" {
                return MediaTheme::SVG_INICADE;
            }
            if ext == "ai" || ext == "eps" {
                return MediaTheme::EPS_AI;
            }
            return MediaTheme::OtrasImagenes;
        }
        
        // PDF
        if ext == "pdf" {
            if name.contains("cv") || name.contains("curriculum") || name.contains("resume") || name.contains("hoja") {
                return MediaTheme::CV;
            }
            if name.contains("contrato") || name.contains("factura") || name.contains("recibo") || name.contains("escritura") || name.contains("poder") {
                return MediaTheme::Legales;
            }
            if name.contains("manual") || name.contains("guia") || name.contains("documentacion") || name.contains("tutorial") {
                return MediaTheme::Manuales;
            }
            if name.contains("nota") || name.contains("note") || name.contains("apunte") || name.contains("draft") {
                return MediaTheme::Notas;
            }
            if name.contains("plan") || name.contains("roadmap") || name.contains("objetivo") || name.contains("estrategia") {
                return MediaTheme::Planes;
            }
            if name.contains("convocatoria") || name.contains("edital") || name.contains("bases") || name.contains("pliego") {
                return MediaTheme::Convocatorias;
            }
            return MediaTheme::PDFs;
        }
        
        // Audio
        let audio_exts = ["mp3", "wav", "flac", "ogg", "opus", "m4a", "aac", "wma"];
        if audio_exts.contains(&ext.as_str()) {
            if name.contains("aud-") || name.contains("whatsapp") || name.contains("audio") || name.contains("voice") || name.contains("recording") || name.contains("grabacion") || name.contains("grabación") {
                if name.contains("whatsapp") {
                    return MediaTheme::WhatsAppAudio;
                }
                return MediaTheme::Grabaciones;
            }
            if name.contains("musica") || name.contains("music") || name.contains("song") || name.contains("track") || name.contains("album") {
                return MediaTheme::Musica;
            }
            if name.contains("podcast") || name.contains("cast") {
                return MediaTheme::Podcasts;
            }
            if name.contains("efecto") || name.contains("sound") || name.contains("effect") || name.contains("beep") {
                return MediaTheme::EfectosSonido;
            }
            return MediaTheme::OtroAudio;
        }
        
        // Video
        let video_exts = ["mp4", "mkv", "webm", "avi", "mov", "flv", "wmv", "m4v"];
        if video_exts.contains(&ext.as_str()) {
            if name.contains("captura") || name.contains("recording") || name.contains("record") {
                return MediaTheme::CapturasVideo;
            }
            if name.contains("tutorial") || name.contains("curso") || name.contains("cours") || name.contains("howto") || name.contains("learn") {
                return MediaTheme::Tutoriales;
            }
            if name.contains("pelicula") || name.contains("movie") || name.contains("series") || name.contains("tv") {
                return MediaTheme::PeliculasSeries;
            }
            if name.contains("personal") || name.contains("video") {
                return MediaTheme::Personales;
            }
            return MediaTheme::OtroVideo;
        }
        
        // Scripts
        if ext == "bat" || ext == "cmd" {
            return MediaTheme::ScriptsBatch;
        }
        if ext == "ps1" {
            return MediaTheme::ScriptsPowerShell;
        }
        if ext == "sh" || ext == "bash" || ext == "zsh" {
            return MediaTheme::ScriptsBash;
        }
        if ext == "py" {
            return MediaTheme::ScriptsPython;
        }
        
        // Config
        let config_exts = ["json", "yaml", "yml", "toml", "ini", "cfg", "conf", "config"];
        if config_exts.contains(&ext.as_str()) {
            return MediaTheme::Configuracion;
        }
        
        // SQL
        if ext == "sql" {
            return MediaTheme::SQL;
        }
        
        // Comprimidos
        let archive_exts = ["zip", "rar", "7z", "tar", "gz", "bz2", "xz", "tgz"];
        if archive_exts.contains(&ext.as_str()) {
            if name.contains("backup") || name.contains("bak") {
                return MediaTheme::Backups;
            }
            return MediaTheme::ArchivoFuente;
        }
        
        // Instaladores
        if ext == "exe" || ext == "msi" || ext == "apk" || ext == "deb" || ext == "rpm" {
            return MediaTheme::Instaladores;
        }
        
        // ISO/Disco
        if ext == "iso" {
            if name.contains("windows") || name.contains("win") {
                return MediaTheme::ISOsWindows;
            }
            if name.contains("linux") || name.contains("ubuntu") || name.contains("debian") || name.contains("fedora") || name.contains("arch") {
                return MediaTheme::ISOsLinux;
            }
            return MediaTheme::ISOsOtras;
        }
        
        // Imágenes disco
        let disk_exts = ["img", "vhd", "vhdx", "vmdk", "qcow2"];
        if disk_exts.contains(&ext.as_str()) {
            return MediaTheme::IMGsDisco;
        }
        
        // Fuentes
        if ext == "ttf" {
            return MediaTheme::FuentesTTF;
        }
        if ext == "otf" {
            return MediaTheme::FuentesOTF;
        }
        if ext == "woff" || ext == "woff2" {
            return MediaTheme::FuentesWeb;
        }
        
        // Documentos
        if ext == "docx" || ext == "doc" || ext == "odt" || ext == "rtf" {
            return MediaTheme::OtrosDocumentos;
        }
        if ext == "xlsx" || ext == "xls" || ext == "ods" || ext == "csv" || ext == "tsv" {
            return MediaTheme::HojasCalculo;
        }
        if ext == "pptx" || ext == "ppt" || ext == "odp" {
            return MediaTheme::Presentaciones;
        }
        if ext == "txt" || ext == "md" || ext == "rtf" {
            if name.contains("nota") || name.contains("note") || name.contains("apunte") || name.contains("draft") {
                return MediaTheme::Notas;
            }
            return MediaTheme::SinClasificar;
        }
        
        MediaTheme::SinClasificar
    }

    /// Detectar si archivo está vacío o corrupto
    fn check_file_health(path: &Path, size: u64) -> Result<Option<MediaTheme>> {
        // Archivo vacío
        if size == 0 {
            return Ok(Some(MediaTheme::Vacios));
        }
        
        // Verificar archivos pequeños (pueden estar corruptos)
        if size < 100 {
            // Intentar leer el primer byte para verificar si es accesible
            if let Ok(mut file) = std::fs::File::open(path) {
                let mut buf = [0u8; 1];
                if let Ok(n) = std::io::Read::read(&mut file, &mut buf) {
                    if n == 0 || buf[0] == 0 {
                        // Posible archivo corrupto
                        return Ok(Some(MediaTheme::Corruptos));
                    }
                } else {
                    return Ok(Some(MediaTheme::Corruptos));
                }
            }
        }
        
        Ok(None)
    }

    pub fn scan(&self) -> Result<(usize, usize, usize, u64, usize, usize)> {
        let db = self.db.clone();
        let root = self.root.clone();
        let project_roots = self.project_roots.clone();
        let stats = self.stats.clone();

        // Primera pasada: detectar raíces de proyecto
        info!("Pasada 1: Detectando raíces de proyecto...");
        {
            let walker = WalkBuilder::new(&root)
                .max_depth(Some(3))  // Solo buscar marcadores cerca de la raíz
                .build();
            
            for entry in walker {
                if let Ok(e) = entry {
                    let path = e.path();
                    if e.file_type().map(|ft| ft.is_dir()).unwrap_or(false) {
                        if Self::is_project_root(path) {
                            stats.project_roots_found.fetch_add(1, Ordering::Relaxed);
                            let mut roots = project_roots.lock().unwrap();
                            roots.insert(path.to_path_buf());
                            info!("  ✓ Proyecto detectado: {}", path.display());
                        }
                    }
                }
            }
        }

        // Segunda pasada: indexar archivos
        info!("Pasada 2: Indexando archivos...");
        
        let mut batch = Vec::new();
        
        // Walk filesystem
        let walker = WalkBuilder::new(&root)
            .hidden(false)
            .git_ignore(false)
            .ignore(false)
            .require_git(false)
            .parents(true)
            .build();
        
        for entry in walker {
            let entry = match entry {
                Ok(e) => e,
                Err(e) => {
                    stats.errors.fetch_add(1, Ordering::Relaxed);
                    warn!("Walk error: {}", e);
                    continue;
                }
            };

            let file_type = match entry.file_type() {
                Some(ft) => ft,
                None => {
                    stats.errors.fetch_add(1, Ordering::Relaxed);
                    continue;
                }
            };

            if file_type.is_dir() {
                // Ignorar carpetas de proyecto (ya indexadas)
                let path = entry.path();
                if Self::is_project_root(path) {
                    // Marcar como proyecto y no descender
                    let mut roots = project_roots.lock().unwrap();
                    roots.insert(path.to_path_buf());
                    continue;
                }
                
                // Indexar carpetas dentro de Organizado/ (no de proyecto)
                let file_path = entry.path();
                let file_entry = match FileEntry::new(file_path, &root, None) {
                    Ok(f) => f,
                    Err(e) => {
                        stats.errors.fetch_add(1, Ordering::Relaxed);
                        warn!("FileEntry error for dir {}: {}", file_path.display(), e);
                        continue;
                    }
                };
                batch.push(file_entry);
                if batch.len() >= BATCH_SIZE {
                    if let Err(e) = Self::write_batch(&db, &mut batch, &project_roots.lock().unwrap()) {
                        error!("DB write error: {}", e);
                    }
                    batch.clear();
                }
                continue;
            }

            if !file_type.is_file() {
                continue;
            }

            let path = entry.path();
            
            // Saltar archivos protegidos
            if is_global_protected_path(path) {
                continue;
            }

            let meta = match entry.metadata() {
                Ok(m) => m,
                Err(_) => {
                    stats.errors.fetch_add(1, Ordering::Relaxed);
                    continue;
                }
            };

            let size = meta.len();
            stats.scanned.fetch_add(1, Ordering::Relaxed);
            stats.total_size.fetch_add(size, Ordering::Relaxed);

            // Hash large files
            let hash = if size > HASH_THRESHOLD {
                stats.hashed.fetch_add(1, Ordering::Relaxed);
                Self::hash_file(path).ok()
            } else {
                None
            };

            // Verificar salud del archivo
            let health_theme = Self::check_file_health(path, size)?;
            
            let file_entry = match FileEntry::new(path, &root, hash) {
                Ok(f) => f,
                Err(e) => {
                    stats.errors.fetch_add(1, Ordering::Relaxed);
                    warn!("FileEntry error for {}: {}", path.display(), e);
                    continue;
                }
            };

            // Determinar tema (si es huérfano o tiene problemas)
            let mut final_entry = file_entry;
            if let Some(health) = health_theme {
                final_entry.theme = health;
            } else if !is_in_project(&project_roots.lock().unwrap(), path) && size > 0 {
                // Archivo huérfano (no dentro de proyecto)
                stats.orphan_files.fetch_add(1, Ordering::Relaxed);
                final_entry.theme = Self::classify_theme(path);
            }

            batch.push(final_entry);
            if batch.len() >= BATCH_SIZE {
                if let Err(e) = Self::write_batch(&db, &mut batch, &project_roots.lock().unwrap()) {
                    error!("DB write error: {}", e);
                }
                batch.clear();
            }
        }

        // Flush remaining batch
        if !batch.is_empty() {
            let _ = Self::write_batch(&db, &mut batch, &project_roots.lock().unwrap());
        }

        // Second pass: set parent_id based on path hierarchy
        self.build_parent_hierarchy()?;

        Ok(stats.get())
    }
}

fn is_global_protected_path(path: &Path) -> bool {
    let path_str = path.to_string_lossy().to_lowercase();
    // No tocar rutas de sistema
    for seg in &["windows", "program files", "programdata", "system32", "$recycle.bin", "recycler", "syswow64"] {
        if path_str.contains(seg) {
            return true;
        }
    }
    false
}

fn is_in_project(roots: &std::collections::HashSet<PathBuf>, path: &Path) -> bool {
    for root in roots {
        if path.starts_with(root) {
            return true;
        }
    }
    false
}

impl Scanner {
    fn hash_file(path: &Path) -> Result<Blake3Hash> {
        let mut hasher = Hasher::new();
        let mut file = std::fs::File::open(path)?;
        std::io::copy(&mut file, &mut hasher)?;
        Ok(Blake3Hash(hasher.finalize()))
    }

    fn write_batch(db: &Database, batch: &mut Vec<FileEntry>, project_roots: &std::collections::HashSet<PathBuf>) -> Result<()> {
        for mut entry in batch.drain(..) {
            // Asignar tema y categoría según reglas
            if entry.theme == MediaTheme::SinClasificar && !is_in_project(project_roots, &entry.path) {
                entry.theme = Self::classify_theme(&entry.path);
            }
            
            // Determinar categoría
            if !is_in_project(project_roots, &entry.path) {
                // Archivo huérfano: clasificar automáticamente
                entry.category = match entry.theme {
                    MediaTheme::CapturasPantalla | MediaTheme::FotosPersonales | MediaTheme::Wallpapers 
                    | MediaTheme::IAGenerada | MediaTheme::Diagramas | MediaTheme::IconosLogos 
                    | MediaTheme::Juegos | MediaTheme::WhatsAppAudio | MediaTheme::Musica 
                    | MediaTheme::Grabaciones | MediaTheme::Podcasts | MediaTheme::EfectosSonido 
                    | MediaTheme::OtroAudio | MediaTheme::CapturasVideo | MediaTheme::Personales 
                    | MediaTheme::Tutoriales | MediaTheme::PeliculasSeries | MediaTheme::OtroVideo => Category::Media,
                    MediaTheme::SVG_INICADE | MediaTheme::EPS_AI => Category::Assets,
                    MediaTheme::CV | MediaTheme::Legales | MediaTheme::Manuales | MediaTheme::Notas 
                    | MediaTheme::Planes | MediaTheme::Convocatorias | MediaTheme::PDFs 
                    | MediaTheme::HojasCalculo | MediaTheme::Presentaciones | MediaTheme::OtrosDocumentos => Category::Docs,
                    MediaTheme::ScriptsBatch | MediaTheme::ScriptsPowerShell | MediaTheme::ScriptsBash 
                    | MediaTheme::ScriptsPython | MediaTheme::Configuracion | MediaTheme::SQL 
                    | MediaTheme::Backups | MediaTheme::Instaladores | MediaTheme::ArchivoFuente 
                    | MediaTheme::Corruptos | MediaTheme::Vacios | MediaTheme::SinClasificar 
                    | MediaTheme::ISOsWindows | MediaTheme::ISOsLinux | MediaTheme::ISOsOtras 
                    | MediaTheme::IMGsDisco | MediaTheme::FuentesTTF | MediaTheme::FuentesOTF 
                    | MediaTheme::FuentesWeb | MediaTheme::OtrasImagenes => Category::Temp,
                    _ => Category::Temp,
                };
            } else {
                // Dentro de proyecto: mantener categoría original o asignar según ruta
                if let Some(suffix) = entry.path.to_str().and_then(|s| if s.contains("05_TEMP") { Some(s) } else { None }) {
                    entry.category = Category::Temp;
                }
            }
            
            db.upsert_file(&entry)?;
        }
        Ok(())
    }

    fn build_parent_hierarchy(&self) -> Result<()> {
        // Get all files ordered by path depth
        let conn = self.db.conn();
        let mut stmt = conn.prepare("SELECT id, path FROM files ORDER BY depth, path")?;
        let rows = stmt.query_map([], |row| Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?)))?;

        let mut path_to_id = std::collections::HashMap::new();
        for row in rows {
            let (id, path_str) = row?;
            let path = PathBuf::from(path_str);
            path_to_id.insert(path.clone(), id);

            if let Some(parent) = path.parent() {
                if let Some(&parent_id) = path_to_id.get(parent) {
                    conn.execute("UPDATE files SET parent_id = ?1 WHERE id = ?2", rusqlite::params![parent_id, id])?;
                }
            }
        }
        Ok(())
    }

    pub fn stats(&self) -> (usize, usize, usize, u64, usize, usize) {
        self.stats.get()
    }
}