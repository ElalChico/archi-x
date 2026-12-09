use image::{ImageFormat, GenericImageView};
use std::path::{Path, PathBuf};
use anyhow::Result;
use tokio::task;

pub struct ThumbnailGenerator {
    cache_dir: PathBuf,
    max_size: u32,
    quality: u8,
}

impl ThumbnailGenerator {
    pub fn new(cache_dir: PathBuf, max_size: u32, quality: u8) -> Self {
        std::fs::create_dir_all(&cache_dir).ok();
        Self { cache_dir, max_size, quality }
    }

    pub fn thumb_path(&self, file_id: i64, ext: &str) -> PathBuf {
        self.cache_dir.join(format!("{:016x}.{}", file_id, ext))
    }

    pub async fn generate(&self, file_id: i64, source: &Path) -> Result<Option<PathBuf>> {
        let kind = crate::core::models::FileKind::from_path(source);
        if !matches!(kind, crate::core::models::FileKind::Image | crate::core::models::FileKind::Video) {
            return Ok(None);
        }

        let ext = if kind == crate::core::models::FileKind::Image { "webp" } else { "jpg" };
        let dest = self.thumb_path(file_id, ext);

        if dest.exists() {
            return Ok(Some(dest.clone()));
        }

        let max_size = self.max_size;
        let quality = self.quality;
        let source = source.to_path_buf();
        let dest_for_write = dest.clone();

        task::spawn_blocking(move || -> Result<()> {
            let img = match kind {
                crate::core::models::FileKind::Image => {
                    image::open(&source)?
                }
                crate::core::models::FileKind::Video => {
                    return Ok(());
                }
                _ => return Ok(()),
            };

            let (w, h) = img.dimensions();
            let ratio = (max_size as f32 / w.max(h) as f32).min(1.0);
            let new_w = (w as f32 * ratio) as u32;
            let new_h = (h as f32 * ratio) as u32;

            let thumb = img.resize(new_w, new_h, image::imageops::FilterType::Lanczos3);

            match ext {
                "webp" => {
                    let mut buf = Vec::new();
                    thumb.write_to(&mut std::io::Cursor::new(&mut buf), ImageFormat::WebP)?;
                    std::fs::write(&dest_for_write, buf)?;
                }
                "jpg" => {
                    let mut buf = Vec::new();
                    let encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut buf, quality);
                    thumb.write_with_encoder(encoder)?;
                    std::fs::write(&dest_for_write, buf)?;
                }
                _ => {}
            }
            Ok(())
        }).await??;

        Ok(Some(dest))
    }

    pub async fn generate_batch(&self, entries: Vec<(i64, PathBuf)>) -> Vec<(i64, Option<PathBuf>)> {
        let mut handles = Vec::new();
        for (id, path) in entries {
            let gen = self.clone();
            handles.push(task::spawn(async move {
                let result = gen.generate(id, &path).await;
                (id, result.ok().flatten())
            }));
        }

        let mut results = Vec::new();
        for h in handles {
            if let Ok(r) = h.await {
                results.push(r);
            }
        }
        results
    }
}

impl Clone for ThumbnailGenerator {
    fn clone(&self) -> Self {
        Self {
            cache_dir: self.cache_dir.clone(),
            max_size: self.max_size,
            quality: self.quality,
        }
    }
}