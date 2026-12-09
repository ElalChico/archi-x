//! Módulo de organización y movimiento de archivos
//! 
//! Nivel 3: Organización Inteligente

pub mod file_mover;
pub mod folder_manager;
pub mod error_handler;

pub use file_mover::FileMover;
pub use folder_manager::FolderManager;
pub use error_handler::ErrorHandler;