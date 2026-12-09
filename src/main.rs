// Archi-X - Organizador de archivos inteligente
mod core;
mod db;
mod scanner;
mod ui;
mod commands;
mod thumbs;

use core::models::AppConfig;
use crate::ui::app::ArchiXApp;
use anyhow::Result;

fn main() -> Result<()> {
    // Cargar configuracion
    let config = AppConfig::default();

    // Asegurar que la raiz existe
    std::fs::create_dir_all(&config.root_path)?;
    std::fs::create_dir_all(config.root_path.join("06_META/thumbnails"))?;
    std::fs::create_dir_all(config.root_path.join("06_META/logs"))?;

    // Inicializar logging
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .with_target(false)
        .compact()
        .init();

    tracing::info!("Starting Archi-X v{}", env!("CARGO_PKG_VERSION"));
    tracing::info!("Root: {}", config.root_path.display());

    // Ejecutar GUI
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1400.0, 900.0])
            .with_min_inner_size([1000.0, 700.0])
            .with_title("Archi-X")
            .with_icon(load_icon()),
        centered: true,
        persist_window: true,
        ..Default::default()
    };

    eframe::run_native(
        "Archi-X",
        options,
        Box::new(|cc| Ok(Box::new(ArchiXApp::new(cc, config)))),
    ).map_err(|e| anyhow::anyhow!("GUI error: {}", e))?;

    Ok(())
}

fn load_icon() -> egui::IconData {
    // Icono simple generado - en produccion embedir un .ico/.png real
    let size = 32;
    let mut pixels = vec![0u8; size * size * 4];
    for y in 0..size {
        for x in 0..size {
            let i = (y * size + x) * 4;
            let dist = ((x as f32 - size as f32 / 2.0).powi(2) + (y as f32 - size as f32 / 2.0).powi(2)).sqrt();
            if dist < size as f32 / 2.0 - 2.0 {
                pixels[i] = 0x2D;     // R
                pixels[i + 1] = 0x7D; // G
                pixels[i + 2] = 0xB8; // B
                pixels[i + 3] = 0xFF; // A
            }
        }
    }
    egui::IconData { rgba: pixels, width: size as u32, height: size as u32 }
}