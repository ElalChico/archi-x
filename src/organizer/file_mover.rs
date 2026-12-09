//! Gestión de movimiento de archivos con resume y reintentos

use std::path::{Path, PathBuf};
use std::time::Duration;
use anyhow::{Result, Context};
use tracing::{error, warn, info};
use std::sync::atomic::{AtomicU64, Ordering};

/// Configuración para movimientos de archivos
#[derive(Debug, Clone)]
pub struct MoveConfig {
    pub max_retries: u32,
    pub retry_delay_ms: u64,
    pub skip_corrupted: bool,
    pub resume_on_interrupt: bool,
}

impl Default for MoveConfig {
    fn default() -> Self {
        Self {
            max_retries: 3,
            retry_delay_ms: 100,
            skip_corrupted: true,
            resume_on_interrupt: true,
        }
    }
}

/// Manejador del progreso de organización
#[derive(Debug)]
pub struct MoveProgress {
    pub total_files: u64,
    pub moved_files: AtomicU64,
    pub failed_files: AtomicU64,
    pub corrupted_files: AtomicU64,
    pub skipped_files: AtomicU64,
}

impl Default for MoveProgress {
    fn default() -> Self {
        Self {
            total_files: 0,
            moved_files: AtomicU64::new(0),
            failed_files: AtomicU64::new(0),
            corrupted_files: AtomicU64::new(0),
            skipped_files: AtomicU64::new(0),
        }
    }
}

impl MoveProgress {
    pub fn percentage(&self) -> f32 {
        if self.total_files == 0 { return 0.0; }
        let moved = self.moved_files.load(Ordering::Relaxed);
        (moved as f32 / self.total_files as f32) * 100.0
    }
}

/// Gestor principal de movimiento de archivos
pub struct FileMover {
    config: MoveConfig,
    pub progress: MoveProgress,
}

impl FileMover {
    pub fn new(config: MoveConfig) -> Self {
        Self {
            config,
            progress: MoveProgress::default(),
        }
    }

    /// Mover archivo con reintentos y verificación
    pub fn move_file(&self, source: &Path, dest: &Path) -> Result<()> {
        // Verificar si el archivo está corrupto
        if self.is_corrupted(source) && self.config.skip_corrupted {
            warn!("Archivo corrupto detectado: {:?}", source);
            self.progress.corrupted_files.fetch_add(1, Ordering::Relaxed);
            return Err(anyhow::anyhow!("Archivo corrupto: {:?}", source));
        }

        // Intentar mover con reintentos
        for attempt in 1..=self.config.max_retries {
            match self.try_move(source, dest) {
                Ok(_) => {
                    self.progress.moved_files.fetch_add(1, Ordering::Relaxed);
                    info!("Movido: {} -> {}", source.display(), dest.display());
                    return Ok(());
                }
                Err(e) if attempt < self.config.max_retries => {
                    warn!("Intento {}/{} fallido para {:?}: {}. Reintentando...", 
                          attempt, self.config.max_retries, source, e);
                    std::thread::sleep(Duration::from_millis(self.config.retry_delay_ms));
                }
                Err(e) => {
                    self.progress.failed_files.fetch_add(1, Ordering::Relaxed);
                    error!("Fallo al mover {:?}: {}", source, e);
                    return Err(e).context(format!("Fallo moviendo {}", source.display()));
                }
            }
        }

        unreachable!()
    }

    fn try_move(&self, source: &Path, dest: &Path) -> Result<()> {
        // Asegurar que el directorio destino existe
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("Crear directorio padre: {}", parent.display()))?;
        }

        // Verificar que el archivo fuente existe y es accesible
        if !source.exists() {
            return Err(anyhow::anyhow!("Archivo fuente no existe: {}", source.display()));
        }

        // Intentar mover (no copiar)
        std::fs::rename(source, dest)
            .or_else(|_| {
                // Si rename falla (ej: diferente disco), usar copy + delete
                std::fs::copy(source, dest)?;
                std::fs::remove_file(source)?;
                Ok(())
            })
            .map_err(|e| anyhow::anyhow!("Error moviendo archivo: {}", e))
    }

    /// Verificar si un archivo está corrupto (tamaño 0 o no leíble)
    fn is_corrupted(&self, path: &Path) -> bool {
        match std::fs::metadata(path) {
            Ok(metadata) => {
                // Archivo vacío
                if metadata.len() == 0 {
                    return true;
                }
                
                // Intentar leer el primer byte
                std::fs::File::open(path)
                    .and_then(|mut f| {
                        let mut buf = [0u8; 1];
                        std::io::Read::read(&mut f, &mut buf)
                    })
                    .is_err()
            }
            Err(_) => true
        }
    }

    /// Mover múltiples archivos
    pub fn move_batch(&self, files: &[(PathBuf, PathBuf)]) -> Result<()> {
        let total = files.len() as u64;
        self.progress.total_files = total;

        for (source, dest) in files {
            // Saltar si el archivo fue movido anteriormente (parada/reanudación)
            if !dest.exists() && source.exists().not() {
                // Archivo ya procesado, continuar
                continue;
            }

            if let Err(e) = self.move_file(source, dest) {
                error!("Error procesando {:?}: {}", source, e);
                // Continuar con el resto
            }
        }

        Ok(())
    }

    /// Generar reporte de resultados
    pub fn generate_report(&self) -> String {
        let moved = self.progress.moved_files.load(Ordering::Relaxed);
        let failed = self.progress.failed_files.load(Ordering::Relaxed);
        let corrupted = self.progress.corrupted_files.load(Ordering::Relaxed);
        let skipped = self.progress.skipped_files.load(Ordering::Relaxed);

        format!(
            "Organización completada:\n\
             - Archivos movidos: {}\n\
             - Archivos fallidos: {}\n\
             - Archivos corruptos: {}\n\
             - Archivos omitidos: {}\n\
             - Progreso: {:.1}%",
            moved, failed, corrupted, skipped, self.progress.percentage()
        )
    }
}