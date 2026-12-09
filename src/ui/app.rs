use eframe::egui;
use egui::{CentralPanel, SidePanel, TopBottomPanel, ScrollArea, Vec2, Color32, RichText, Stroke, Frame};
use std::sync::Arc;
use crate::core::models::{FileEntry, Category, FileKind, SearchFilter, AppConfig, Theme, DuplicateGroup};
use crate::db::database::Database;
use crate::scanner::scanner::Scanner;
use crate::thumbs::thumbnails::ThumbnailGenerator;
use crate::commands::actions::{FileActions, IndexedActions};

pub struct ArchiXApp {
    config: AppConfig,
    db: Arc<Database>,
    thumb_gen: ThumbnailGenerator,
    indexed_actions: IndexedActions,

    // UI State
    search_filter: SearchFilter,
    search_query: String,
    selected_files: Vec<i64>,
    current_folder: Option<i64>,
    view_mode: ViewMode,
    sort_by: SortBy,
    sort_asc: bool,
    show_preview: bool,
    show_duplicates: bool,
    status_message: String,
    thumb_cache: std::collections::HashMap<i64, egui::TextureHandle>,
    duplicates: Vec<DuplicateGroup>,

    // Dialog state
    rename_dialog: Option<RenameDialog>,
    new_folder_dialog: Option<NewFolderDialog>,

    // Scan handle for sync scan
    scan_handle: Option<std::thread::JoinHandle<()>>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum ViewMode { Grid, List, Tree, Folders }
#[derive(Debug, Clone, Copy, PartialEq)]
enum SortBy { Name, Size, Modified, Kind }

/// Diálogo para renombrar archivo/carpeta
struct RenameDialog {
    entry_id: i64,
    current_name: String,
    new_name: String,
}

/// Diálogo para crear nueva carpeta
struct NewFolderDialog {
    parent_id: Option<i64>,
    name: String,
}

impl ArchiXApp {
    pub fn new(cc: &eframe::CreationContext<'_>, config: AppConfig) -> Self {
        setup_theme(&cc.egui_ctx, config.theme);

        let db_path = config.root_path.join("06_META/index.db");
        let db = Arc::new(Database::open(&db_path).expect("Failed to open DB"));

        let thumb_dir = config.root_path.join("06_META/thumbnails");
        let thumb_gen = ThumbnailGenerator::new(thumb_dir, config.thumb_size, config.thumb_quality);

        let indexed_actions = IndexedActions::new(db.clone());

        Self {
            config,
            db,
            thumb_gen,
            indexed_actions,
            search_filter: SearchFilter::default(),
            search_query: String::new(),
            selected_files: Vec::new(),
            current_folder: None,
            view_mode: ViewMode::Grid,
            sort_by: SortBy::Modified,
            sort_asc: false,
            show_preview: true,
            show_duplicates: false,
            status_message: "Listo".to_string(),
            thumb_cache: std::collections::HashMap::new(),
            duplicates: Vec::new(),
            rename_dialog: None,
            new_folder_dialog: None,
            scan_handle: None,
        }
    }

    fn current_files(&self) -> Vec<FileEntry> {
        if self.show_duplicates {
            self.duplicates.iter().flat_map(|g| g.files.clone()).collect()
        } else if let Some(folder_id) = self.current_folder {
            self.db.get_children(folder_id).unwrap_or_default()
        } else {
            self.db.get_root_folders().unwrap_or_default()
        }
    }

    fn filtered_files(&self) -> Vec<FileEntry> {
        let mut files = self.current_files();

        if !self.search_query.is_empty() {
            files.retain(|f| f.name_lower.contains(&self.search_query.to_lowercase()));
        }
        if !self.search_filter.categories.is_empty() {
            files.retain(|f| self.search_filter.categories.contains(&f.category));
        }
        if !self.search_filter.kinds.is_empty() {
            files.retain(|f| self.search_filter.kinds.contains(&f.kind));
        }
        if let Some(min) = self.search_filter.min_size {
            files.retain(|f| f.size >= min);
        }
        if let Some(max) = self.search_filter.max_size {
            files.retain(|f| f.size <= max);
        }

        files.sort_by(|a, b| {
            let ord = match self.sort_by {
                SortBy::Name => a.name_lower.cmp(&b.name_lower),
                SortBy::Size => a.size.cmp(&b.size),
                SortBy::Modified => a.modified.cmp(&b.modified),
                SortBy::Kind => (a.kind as u8).cmp(&(b.kind as u8)),
            };
            if self.sort_asc { ord } else { ord.reverse() }
        });

        files
    }

    fn load_thumbnail(&mut self, ui: &mut egui::Ui, entry: &FileEntry) -> Option<egui::TextureHandle> {
        if let Some(thumb) = &entry.thumbnail {
            if let Some(cached) = self.thumb_cache.get(&entry.id) {
                return Some(cached.clone());
            }
            if thumb.exists() {
                if let Ok(img) = image::open(thumb) {
                    let size = [img.width() as usize, img.height() as usize];
                    let rgba = img.to_rgba8().into_raw();
                    let texture = ui.ctx().load_texture(
                        format!("thumb_{}", entry.id),
                        egui::ColorImage::from_rgba_unmultiplied(size, &rgba),
                        egui::TextureOptions::LINEAR,
                    );
                    self.thumb_cache.insert(entry.id, texture.clone());
                    return Some(texture);
                }
            }
        }
        None
    }
}

impl eframe::App for ArchiXApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Actualizar estado del thread de escaneo si está terminado
        if let Some(handle) = self.scan_handle.take() {
            if handle.is_finished() {
                let _ = handle.join(); // Esperar a que termine
                self.status_message = "Escaneo completado".to_string();
            } else {
                // El thread aún no terminó, guardarlo de nuevo
                self.scan_handle = Some(handle);
            }
        }

        // Mostrar diálogos modales
        egui::CentralPanel::default().show(ctx, |ui| {
            if self.rename_dialog.is_some() {
                egui::Window::new("Renombrar")
                    .collapsible(false)
                    .resizable(false)
                    .show(ctx, |ui| self.render_rename_dialog(ui));
            }
            if self.new_folder_dialog.is_some() {
                egui::Window::new("Nueva carpeta")
                    .collapsible(false)
                    .resizable(false)
                    .show(ctx, |ui| self.render_new_folder_dialog(ui));
            }
        });

        TopBottomPanel::top("toolbar").show(ctx, |ui| {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label("🔍");
                let response = ui.add_sized([300.0, 28.0], egui::TextEdit::singleline(&mut self.search_query)
                    .hint_text("Buscar archivos..."));
                if response.changed() {
                    self.search_filter.query = self.search_query.clone();
                }

                ui.separator();

                egui::ComboBox::from_label("")
                    .selected_text(format!("{:?}", self.view_mode))
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.view_mode, ViewMode::Grid, "📷 Grid");
                        ui.selectable_value(&mut self.view_mode, ViewMode::List, "📋 Lista");
                        ui.selectable_value(&mut self.view_mode, ViewMode::Tree, "🌲 Árbol");
                        ui.selectable_value(&mut self.view_mode, ViewMode::Folders, "📁 Carpetas");
                    });

                egui::ComboBox::from_label("")
                    .selected_text(format!("{:?} {}", self.sort_by, if self.sort_asc { "↑" } else { "↓" }))
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.sort_by, SortBy::Name, "Nombre");
                        ui.selectable_value(&mut self.sort_by, SortBy::Size, "Tamaño");
                        ui.selectable_value(&mut self.sort_by, SortBy::Modified, "Modificado");
                        ui.selectable_value(&mut self.sort_by, SortBy::Kind, "Tipo");
                        ui.separator();
                        if ui.button(if self.sort_asc { "↑ Asc" } else { "↓ Desc" }).clicked() {
                            self.sort_asc = !self.sort_asc;
                        }
                    });

                ui.separator();

                if ui.button("🔄 Reescanear").clicked() {
                    self.start_scan();
                }
                if ui.button("📦 Duplicados").clicked() {
                    self.show_duplicates = !self.show_duplicates;
                    if self.show_duplicates {
                        self.duplicates = self.db.get_duplicates(2).unwrap_or_default();
                    }
                }
                if ui.button("🗂 Temp").clicked() {
                    self.current_folder = None;
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    egui::global_theme_preference_buttons(ui);
                });
            });
            ui.add_space(4.0);
        });

        SidePanel::left("sidebar")
            .min_width(200.0)
            .max_width(400.0)
            .resizable(true)
            .show(ctx, |ui| {
                ui.heading("📁 Categorías");
                ui.add_space(4.0);

                let categories = Category::all();
                for cat in categories {
                    let count = self.db.count_files_in_category(cat).unwrap_or(0);

                    let is_selected = self.current_folder.is_none() && !self.show_duplicates;
                    let label = format!("{} ({})", cat.label(), count);
                    if ui.selectable_label(is_selected, label).clicked() {
                        self.current_folder = None;
                        self.show_duplicates = false;
                    }
                }

                ui.add_space(8.0);
                ui.separator();
                ui.add_space(4.0);

                ui.heading("🏷 Tipos");
                for kind in FileKind::sidebar_kinds() {
                    let count = self.db.count_files_in_kind(kind).unwrap_or(0);
                    let selected = self.search_filter.kinds.contains(&kind);
                    let mut new_selected = selected;
                    if ui.checkbox(&mut new_selected, format!("{} {} ({})", kind.icon(), kind.label(), count)).changed() {
                        if new_selected {
                            self.search_filter.kinds.push(kind);
                        } else {
                            self.search_filter.kinds.retain(|k| *k != kind);
                        }
                    }
                }

                ui.add_space(8.0);
                ui.separator();
                ui.add_space(4.0);

                // OTROS bucket
                let other_count = self.db.count_files_in_kind(FileKind::Other).unwrap_or(0);
                let is_other_selected = self.search_filter.kinds.contains(&FileKind::Other);
                let mut new_selected = is_other_selected;
                if ui.checkbox(&mut new_selected, format!("📎 OTROS ({})", other_count)).changed() {
                    if new_selected {
                        self.search_filter.kinds.push(FileKind::Other);
                    } else {
                        self.search_filter.kinds.retain(|k| *k != FileKind::Other);
                    }
                }
            });

        if self.show_preview && !self.selected_files.is_empty() {
            SidePanel::right("preview")
                .min_width(250.0)
                .max_width(500.0)
                .resizable(true)
                .show(ctx, |ui| {
                    ui.heading("👁 Vista previa");
                    ui.add_space(4.0);

                    if let Some(&id) = self.selected_files.last() {
                        if let Ok(Some(entry)) = self.db.get_file_by_id(id) {
                            self.render_preview(ui, &entry);
                        }
                    }
                });
        }

        CentralPanel::default().show(ctx, |ui| {
            let files = self.filtered_files();

            ui.horizontal(|ui| {
                ui.label("🏠");
                if ui.button("Raíz").clicked() { self.current_folder = None; }
                if let Some(folder_id) = self.current_folder {
                    if let Ok(Some(folder)) = self.db.get_file_by_id(folder_id) {
                        ui.label("›");
                        if ui.button(&folder.name).clicked() { self.current_folder = folder.parent_id; }
                    }
                }

                if ui.button("➕ Nueva carpeta").clicked() {
                    self.new_folder_dialog = Some(NewFolderDialog {
                        parent_id: self.current_folder,
                        name: String::new(),
                    });
                }
            });
            ui.separator();

            ScrollArea::vertical().show(ui, |ui| {
                match self.view_mode {
                    ViewMode::Grid => self.render_grid(ui, &files),
                    ViewMode::List => self.render_list(ui, &files),
                    ViewMode::Tree => self.render_tree(ui),
                    ViewMode::Folders => self.render_folders(ui, &files),
                }
            });

            ui.add_space(4.0);
            ui.separator();
            ui.horizontal(|ui| {
                ui.label(format!("{} archivos", files.len()));
                ui.separator();
                ui.label(&self.status_message);
            });
        });

        ctx.input(|i| {
            if i.key_pressed(egui::Key::F5) { self.start_scan(); }
            if i.key_pressed(egui::Key::Delete) {
                if !self.selected_files.is_empty() {
                    self.delete_selected();
                }
            }
            if i.modifiers.ctrl && i.key_pressed(egui::Key::A) {
                self.select_all();
            }
        });
    }
}

impl ArchiXApp {
    fn render_grid(&mut self, ui: &mut egui::Ui, files: &[FileEntry]) {
        let available_width = ui.available_width();
        let thumb_size = 160.0;
        let cols = (available_width / (thumb_size + 16.0)).max(1.0) as usize;

        egui::Grid::new("file_grid")
            .num_columns(cols)
            .spacing([16.0, 16.0])
            .show(ui, |ui| {
                for (i, entry) in files.iter().enumerate() {
                    let selected = self.selected_files.contains(&entry.id);
                    let response = Frame::none()
                        .fill(if selected { Color32::from_rgb(60, 100, 160) } else { Color32::TRANSPARENT })
                        .stroke(Stroke::new(1.0_f32, Color32::from_gray(60)))
                        .rounding(8.0)
                        .inner_margin(8.0)
                        .show(ui, |ui| {
                            ui.set_min_size(Vec2::new(thumb_size, thumb_size + 40.0));
                            ui.vertical_centered(|ui| {
                                if let Some(tex) = self.load_thumbnail(ui, entry) {
                                    ui.add(egui::Image::new(&tex).fit_to_exact_size(Vec2::new(thumb_size, thumb_size)));
                                } else {
                                    ui.add_space(thumb_size * 0.5);
                                    ui.label(RichText::new(entry.kind.icon()).size(48.0));
                                }
                                ui.add_space(4.0);
                                let name = if entry.name.len() > 20 { format!("{}...", &entry.name[..17]) } else { entry.name.clone() };
                                ui.label(RichText::new(name).small());
                                ui.label(RichText::new(entry.size_human()).monospace().small().color(Color32::GRAY));
                                if entry.is_backup {
                                    ui.label(RichText::new("💾 Copia de seguridad").monospace().small().color(Color32::YELLOW));
                                }
                            });
                        }).response;

                    if response.clicked() {
                        if ui.input(|i| i.modifiers.shift) {
                            self.toggle_select(entry.id);
                        } else if ui.input(|i| i.modifiers.ctrl) {
                            self.toggle_select(entry.id);
                        } else {
                            self.select_only(entry.id);
                        }
                    }
                    if response.double_clicked() {
                        FileActions::open(entry).ok();
                    }
                    if response.secondary_clicked() {
                        self.select_only(entry.id);
                    }

                    if (i + 1) % cols == 0 { ui.end_row(); }
                }
            });
    }

    fn show_context_menu(&mut self, ui: &mut egui::Ui, entry: &FileEntry) {
        // Simple context menu implementation
        if ui.button("Renombrar").clicked() {
            self.rename_dialog = Some(RenameDialog {
                entry_id: entry.id,
                current_name: entry.name.clone(),
                new_name: entry.name.clone(),
            });
        }
        if ui.button("Borrar").clicked() {
            self.delete_entry_by_id(entry.id);
        }
    }

    fn render_list(&mut self, ui: &mut egui::Ui, files: &[FileEntry]) {
        egui::ScrollArea::vertical().show(ui, |ui| {
            for entry in files {
                let selected = self.selected_files.contains(&entry.id);
                let response = ui.selectable_label(selected, format!(
                    "{} {}  {:>10}  {}",
                    entry.kind.icon(), entry.name, entry.size_human(), entry.modified_human()
                ));
                if response.clicked() {
                    if ui.input(|i| i.modifiers.shift) { self.toggle_select(entry.id); }
                    else if ui.input(|i| i.modifiers.ctrl) { self.toggle_select(entry.id); }
                    else { self.select_only(entry.id); }
                }
                if response.double_clicked() {
                    FileActions::open(entry).ok();
                }
            }
        });
    }

    fn render_tree(&mut self, ui: &mut egui::Ui) {
        if let Ok(roots) = self.db.get_root_folders() {
            for root in roots {
                self.render_tree_node(ui, &root, 0);
            }
        }
    }

    fn render_tree_node(&mut self, ui: &mut egui::Ui, entry: &FileEntry, depth: usize) {
        let is_dir = entry.path.is_dir();
        let indent = depth as f32 * 20.0;

        ui.horizontal(|ui| {
            ui.add_space(indent);
            if is_dir {
                ui.label(format!("📁 {}", entry.name));
            } else {
                ui.add_space(20.0);
                ui.label(format!("{} {}", entry.kind.icon(), entry.name));
            }
        });

        if is_dir {
            if let Ok(children) = self.db.get_children(entry.id) {
                for child in children {
                    self.render_tree_node(ui, &child, depth + 1);
                }
            }
        }
    }

    fn render_folders(&mut self, ui: &mut egui::Ui, files: &[FileEntry]) {
        // Vista tipo escritorio para carpetas
        ui.heading("📁 Mis carpetas");
        ui.add_space(8.0);

        let available_width = ui.available_width();
        let thumb_size = 140.0;
        let cols = (available_width / (thumb_size + 16.0)).max(1.0) as usize;

        egui::Grid::new("folder_grid")
            .num_columns(cols)
            .spacing([16.0, 16.0])
            .show(ui, |ui| {
                // Filtrar solo carpetas
                let folders: Vec<_> = files.iter().filter(|f| f.kind == FileKind::Folder).collect();
                
                for (i, entry) in folders.iter().enumerate() {
                    let selected = self.selected_files.contains(&entry.id);
                    let response = Frame::none()
                        .fill(if selected { Color32::from_rgb(60, 100, 160) } else { Color32::TRANSPARENT })
                        .stroke(Stroke::new(1.0_f32, Color32::from_gray(60)))
                        .rounding(8.0)
                        .inner_margin(8.0)
                        .show(ui, |ui| {
                            ui.set_min_size(Vec2::new(thumb_size, thumb_size + 60.0));
                            ui.vertical_centered(|ui| {
                                ui.label("📁");
                                ui.add_space(8.0);
                                let name = if entry.name.len() > 18 { format!("{}...", &entry.name[..15]) } else { entry.name.clone() };
                                ui.label(RichText::new(name).small().italics());
                            });
                        }).response;

                    if response.clicked() {
                        self.select_only(entry.id);
                        self.current_folder = Some(entry.id);
                    }

                    if (i + 1) % cols == 0 { ui.end_row(); }
                }
            });
    }

    fn render_preview(&mut self, ui: &mut egui::Ui, entry: &FileEntry) {
        ui.group(|ui| {
            ui.set_min_width(250.0);
            ui.vertical(|ui| {
                if let Some(tex) = self.load_thumbnail(ui, entry) {
                    let size = tex.size_vec2();
                    let max_w = ui.available_width().min(300.0);
                    let scale = (max_w / size.x).min(1.0);
                    ui.add(egui::Image::new(&tex).fit_to_exact_size(size * scale));
                } else {
                    ui.add_space(150.0);
                    ui.centered_and_justified(|ui| ui.label(RichText::new(entry.kind.icon()).size(64.0)));
                }

                ui.add_space(8.0);
                ui.separator();
                ui.add_space(4.0);

                ui.label(RichText::new(&entry.name).heading().strong());
                ui.add_space(4.0);
                ui.label(format!("📍 {}", entry.path.display()));
                ui.label(format!("📏 {}", entry.size_human()));
                ui.label(format!("📅 {}", entry.modified_human()));
                ui.label(format!("🏷 {}", entry.category.label()));
                ui.label(format!("📂 {}", entry.kind.label()));

                if !entry.tags.is_empty() {
                    ui.add_space(4.0);
                    ui.label("🏷 Tags:");
                    ui.horizontal_wrapped(|ui| {
                        for tag in &entry.tags {
                            ui.label(RichText::new(format!("#{}", tag)).small().background_color(Color32::from_rgb(60, 80, 120)));
                        }
                    });
                }

                ui.add_space(8.0);
                ui.separator();
                ui.add_space(4.0);

                ui.horizontal(|ui| {
                    if ui.button("📂 Abrir").clicked() { FileActions::open(entry).ok(); }
                    if ui.button("📁 Carpeta").clicked() { FileActions::reveal_in_explorer(entry).ok(); }
                    if ui.button("📋 Copiar ruta").clicked() {
                        ui.output_mut(|o| o.copied_text = entry.path.to_string_lossy().to_string());
                    }
                    if ui.button("🗑 Papelera").clicked() {
                        FileActions::move_to_trash(&[entry.path.clone()]).ok();
                        self.indexed_actions.remove_from_index(&entry.path).ok();
                        self.selected_files.retain(|&id| id != entry.id);
                    }
                });
            });
        });
    }

    fn start_scan(&mut self) {
        self.status_message = "Iniciando escaneo...".to_string();

        let root = self.config.root_path.clone();
        let db = self.db.clone();
        let scan_fn = move || {
            let scanner = Scanner::new(root, db);
            let _ = scanner.scan();
        };
        // Ejecutar en thread separado para no bloquear la UI
        let handle = std::thread::spawn(scan_fn);
        // Mantener el handle para esperar a que termine
        self.scan_handle = Some(handle);
    }

    fn select_only(&mut self, id: i64) {
        self.selected_files = vec![id];
    }

    fn toggle_select(&mut self, id: i64) {
        if let Some(pos) = self.selected_files.iter().position(|&x| x == id) {
            self.selected_files.remove(pos);
        } else {
            self.selected_files.push(id);
        }
    }

    fn select_all(&mut self) {
        self.selected_files = self.filtered_files().iter().map(|f| f.id).collect();
    }

    fn delete_selected(&mut self) {
        let ids: Vec<i64> = self.selected_files.clone();
        for id in &ids {
            self.delete_entry_by_id(*id);
        }
        self.selected_files.clear();
    }

    fn delete_entry_by_id(&mut self, id: i64) {
        if let Ok(Some(entry)) = self.db.get_file_by_id(id) {
            FileActions::move_to_trash(&[entry.path.clone()]).ok();
            self.indexed_actions.remove_from_index(&entry.path).ok();
        }
        self.selected_files.retain(|&x| x != id);
    }

    fn create_folder(&mut self, parent_id: Option<i64>, name: &str) {
        match self.db.create_folder(parent_id, name) {
            Ok(new_folder) => {
                self.current_folder = Some(new_folder.id);
                self.status_message = format!("Carpeta '{}' creada", name);
                // Forzar refresco del índice
                self.refresh_index();
            }
            Err(e) => {
                self.status_message = format!("Error creando carpeta: {}", e);
            }
        }
    }

    fn refresh_index(&mut self) {
        self.start_scan();
    }

    fn rename_entry(&mut self, id: i64, new_name: &str) {
        match self.db.rename_entry(id, new_name) {
            Ok(_) => {
                self.status_message = "Renombrado".to_string();
                self.refresh_index();
            }
            Err(e) => {
                self.status_message = format!("Error al renombrar: {}", e);
            }
        }
    }

    fn render_rename_dialog(&mut self, ui: &mut egui::Ui) {
        // Extract data before creating closure
        let (entry_id, current_name) = if let Some(ref dialog) = self.rename_dialog {
            (dialog.entry_id, dialog.current_name.clone())
        } else {
            return;
        };
        
        ui.group(|ui| {
            ui.heading("Renombrar");
            ui.add_space(8.0);
            
            ui.label("Nombre actual:");
            ui.label(&current_name);
            ui.add_space(8.0);
            
            ui.label("Nuevo nombre:");
            if let Some(ref mut dialog) = self.rename_dialog {
                egui::TextEdit::singleline(&mut dialog.new_name)
                    .hint_text("Introduce el nuevo nombre")
                    .show(ui);
            }
            
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                if ui.button("Cancelar").clicked() {
                    self.rename_dialog = None;
                }
                if ui.button("Guardar").clicked() {
                    let (id, new_name) = self.rename_dialog.take().map(|d| (d.entry_id, d.new_name)).unwrap_or((0, String::new()));
                    if !new_name.trim().is_empty() {
                        self.rename_entry(id, &new_name);
                    }
                }
            });
        });
    }

    fn render_new_folder_dialog(&mut self, ui: &mut egui::Ui) {
        if let Some(ref dialog) = self.new_folder_dialog {
            // Read parent info before the mutable borrow
            let parent_label = if let Ok(Some(entry)) = self.db.get_file_by_id(dialog.parent_id.unwrap_or(-1)) {
                Some(format!("Ubicación: {}", entry.name))
            } else if dialog.parent_id.is_none() {
                Some("Ubicación: Raíz".to_string())
            } else {
                None
            };
            
            ui.group(|ui| {
                ui.heading("Nueva carpeta");
                ui.add_space(8.0);
                
                if let Some(label) = parent_label {
                    ui.label(label);
                }
                
                ui.add_space(8.0);
                
                ui.label("Nombre de la carpeta:");
                let name = &mut self.new_folder_dialog.as_mut().unwrap().name;
                egui::TextEdit::singleline(name)
                    .hint_text("Mis Archivos")
                    .show(ui);
                
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    if ui.button("Cancelar").clicked() {
                        self.new_folder_dialog = None;
                    }
                    if ui.button("Crear").clicked() {
                        let (parent_id, name) = {
                            let d = self.new_folder_dialog.take().unwrap();
                            (d.parent_id, d.name)
                        };
                        self.create_folder(parent_id, &name);
                    }
                });
            });
        }
    }
}

fn setup_theme(ctx: &egui::Context, theme: Theme) {
    let mut style = (*ctx.style()).clone();
    match theme {
        Theme::Dark => {
            style.visuals.dark_mode = true;
            style.visuals.panel_fill = Color32::from_rgb(28, 28, 30);
            style.visuals.window_fill = Color32::from_rgb(32, 32, 36);
        }
        Theme::Light => {
            style.visuals.dark_mode = false;
        }
        Theme::System => {}
    }
    ctx.set_style(style);
}