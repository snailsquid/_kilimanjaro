use std::sync::Arc;

use gpui::{Image, ImageFormat, ImageSource};

pub struct PortfolioAssets {
    pub portrait: Arc<Image>,
    pub title_perfect: Arc<Image>,
    pub title_imperfection: Arc<Image>,
    pub title_available: Arc<Image>,
    pub title_arkk_dev: Arc<Image>,
    pub proj_01: Arc<Image>,
    pub proj_02: Arc<Image>,
    pub proj_03: Arc<Image>,
    pub proj_04: Arc<Image>,
    pub grain_overlay: Arc<Image>,
    pub bg_arrow: Arc<Image>,
}

impl PortfolioAssets {
    pub fn load() -> Self {
        Self {
            portrait: png(include_bytes!("../assets/images/portrait_ryo.png")),
            title_perfect: png(include_bytes!("../assets/images/title_perfect.png")),
            title_imperfection: png(include_bytes!("../assets/images/title_imperfection.png")),
            title_available: png(include_bytes!("../assets/images/title_available.png")),
            title_arkk_dev: png(include_bytes!("../assets/images/title_arkk_dev.png")),
            proj_01: png(include_bytes!("../assets/images/proj_01.png")),
            proj_02: png(include_bytes!("../assets/images/proj_02.png")),
            proj_03: png(include_bytes!("../assets/images/proj_03.png")),
            proj_04: png(include_bytes!("../assets/images/proj_04.png")),
            grain_overlay: png(include_bytes!("../assets/images/grain_overlay.png")),
            bg_arrow: png(include_bytes!("../assets/images/bg_arrow.png")),
        }
    }

    pub fn project_thumb(&self, index: usize) -> ImageSource {
        let image = match index {
            0 => Arc::clone(&self.proj_01),
            1 => Arc::clone(&self.proj_02),
            2 => Arc::clone(&self.proj_03),
            _ => Arc::clone(&self.proj_04),
        };
        ImageSource::Image(image)
    }
}

fn png(bytes: &'static [u8]) -> Arc<Image> {
    Arc::new(Image::from_bytes(ImageFormat::Png, bytes.to_vec()))
}
