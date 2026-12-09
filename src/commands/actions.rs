use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use anyhow::Result;
use crate::core::models::FileEntry;
use crate::db::database::Database;

pub struct FileActions;

impl FileActions {
    /// Abrir archivo con aplicación por defecto (Windows: ShellExecute)
    pub fn open(file: &FileEntry) -> Result<()> {
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x08000000;
            Command::new("cmd")
                .args(["/C", "start", "", &file.path.to_string_lossy()])
                .creation_flags(CREATE_NO_WINDOW)
                .spawn()?;
        }
        #[cfg(not(target_os = "windows"))]
        {
            use std::process::Command;
            Command::new("xdg-open").arg(&file.path).spawn()?;
        }
        Ok(())
    }

    /// Abrir carpeta contenedora y seleccionar archivo (Windows: explorer /select)
    pub fn reveal_in_explorer(file: &FileEntry) -> Result<()> {
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x08000000;
            Command::new("explorer")
                .args(["/select,", &file.path.to_string_lossy()])
                .creation_flags(CREATE_NO_WINDOW)
                .spawn()?;
        }
        #[cfg(target_os = "macos")]
        {
            Command::new("open").args(["-R", &file.path.to_string_lossy()]).spawn()?;
        }
        #[cfg(target_os = "linux")]
        {
            // xdg-open no soporta select, abrir parent
            if let Some(parent) = file.path.parent() {
                Command::new("xdg-open").arg(parent).spawn()?;
            }
        }
        Ok(())
    }

    /// Copiar al portapapeles (Windows: clip / PowerShell)
    pub fn copy_to_clipboard(paths: &[PathBuf]) -> Result<()> {
        #[cfg(target_os = "windows")]
        {
            let paths_str = paths.iter()
                .map(|p| format!("\"{}\"", p.to_string_lossy()))
                .collect::<Vec<_>>()
                .join(" ");
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x08000000;
            Command::new("powershell")
                .args(["-Command", &format!("Set-Clipboard -Path @({})", paths_str)])
                .creation_flags(CREATE_NO_WINDOW)
                .spawn()?;
        }
        #[cfg(not(target_os = "windows"))]
        {
            // Requiere xclip/xsel
            let list = paths.iter().map(|p| p.to_string_lossy().to_string()).collect::<Vec<_>>().join("\n");
            Command::new("sh").args(["-c", &format!("echo -n '{}' | xclip -selection clipboard", list)]).spawn()?;
        }
        Ok(())
    }

    /// Mover a papelera (Windows: IFileOperation / SHFileOperation)
    pub fn move_to_trash(paths: &[PathBuf]) -> Result<()> {
        #[cfg(target_os = "windows")]
        {
            use winapi::um::shellapi::{SHFileOperationW, FO_DELETE, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_SILENT};
            use winapi::um::shellapi::SHFILEOPSTRUCTW;
            use std::ffi::OsStr;
            use std::os::windows::ffi::OsStrExt;
            use std::ptr;

            let files_null_terminated: Vec<u16> = paths.iter()
                .flat_map(|p| OsStr::new(p.to_str().unwrap()).encode_wide().chain(Some(0)))
                .chain(Some(0)) // double null terminator
                .collect();

            let mut op: SHFILEOPSTRUCTW = unsafe { std::mem::zeroed() };
            op.hwnd = ptr::null_mut();
            op.wFunc = FO_DELETE as u32;
            op.pFrom = files_null_terminated.as_ptr();
            op.fFlags = FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_SILENT;

            let result = unsafe { SHFileOperationW(&mut op) };
            if result != 0 {
                anyhow::bail!("SHFileOperation failed with code {}", result);
            }
        }
        #[cfg(not(target_os = "windows"))]
        {
            // trash-cli o gvfs-trash
            for p in paths {
                Command::new("gio").args(["trash", &p.to_string_lossy()]).spawn()?;
            }
        }
        Ok(())
    }

    /// Eliminar permanentemente
    pub fn delete_permanently(paths: &[PathBuf]) -> Result<()> {
        for p in paths {
            if p.is_dir() {
                std::fs::remove_dir_all(p)?;
            } else {
                std::fs::remove_file(p)?;
            }
        }
        Ok(())
    }

    /// Renombrar
    pub fn rename(file: &FileEntry, new_name: &str) -> Result<PathBuf> {
        let parent = file.path.parent().ok_or_else(|| anyhow::anyhow!("No parent"))?;
        let new_path = parent.join(new_name);
        std::fs::rename(&file.path, &new_path)?;
        Ok(new_path)
    }

    /// Crear symlink (requiere admin en Windows para archivos)
    pub fn create_symlink(target: &Path, link: &Path) -> Result<()> {
        #[cfg(target_os = "windows")]
        {
            if target.is_dir() {
                std::os::windows::fs::symlink_dir(target, link)?;
            } else {
                std::os::windows::fs::symlink_file(target, link)?;
            }
        }
        #[cfg(not(target_os = "windows"))]
        {
            std::os::unix::fs::symlink(target, link)?;
        }
        Ok(())
    }

    /// Calcular hash Blake3
    pub fn hash_file(path: &Path) -> Result<crate::core::models::Blake3Hash> {
        let mut hasher = blake3::Hasher::new();
        let mut file = std::fs::File::open(path)?;
        std::io::copy(&mut file, &mut hasher)?;
        Ok(crate::core::models::Blake3Hash(hasher.finalize()))
    }

    /// Obtener propiedades del archivo (Windows: GetFileVersionInfo, etc.)
    pub fn get_properties(file: &FileEntry) -> Result<FileProperties> {
        let meta = std::fs::metadata(&file.path)?;
        Ok(FileProperties {
            size: meta.len(),
            created: meta.created().ok(),
            modified: meta.modified().ok(),
            accessed: meta.accessed().ok(),
            readonly: meta.permissions().readonly(),
            is_dir: meta.is_dir(),
            is_symlink: meta.file_type().is_symlink(),
        })
    }
}

#[derive(Debug, Clone)]
pub struct FileProperties {
    pub size: u64,
    pub created: Option<std::time::SystemTime>,
    pub modified: Option<std::time::SystemTime>,
    pub accessed: Option<std::time::SystemTime>,
    pub readonly: bool,
    pub is_dir: bool,
    pub is_symlink: bool,
}

// Integración con DB para operaciones que modifican índice
pub struct IndexedActions {
    db: Arc<Database>,
}

impl IndexedActions {
    pub fn new(db: Arc<Database>) -> Self {
        Self { db }
    }

    pub fn refresh_file(&self, path: &Path) -> Result<()> {
        if let Some(mut entry) = self.db.get_file_by_path(path)? {
            entry.hash = if entry.size > 1024 * 1024 {
                Some(FileActions::hash_file(path)?)
            } else {
                None
            };
            self.db.upsert_file(&entry)?;
        }
        Ok(())
    }

    pub fn remove_from_index(&self, path: &Path) -> Result<()> {
        if let Some(entry) = self.db.get_file_by_path(path)? {
            self.db.delete_file(entry.id)?;
        }
        Ok(())
    }

    pub fn update_tags(&self, path: &Path, tags: Vec<String>) -> Result<()> {
        if let Some(entry) = self.db.get_file_by_path(path)? {
            self.db.update_tags(entry.id, &tags)?;
        }
        Ok(())
    }
}