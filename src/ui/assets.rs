pub use super::fonts::install_cjk_fonts;

use crate::persona::sandrone::SandroneMood;
use eframe::egui::{self, ColorImage, TextureHandle, TextureOptions};
use shakmaty::{Color, Piece, Role};
use std::collections::HashMap;

const PIECE_RENDER_PX: u32 = 256;

/// Bundled rasterized chess piece textures and official Sandrone portrait textures.
pub struct UiAssets {
    pieces: HashMap<(Color, Role), TextureHandle>,
    portrait_neutral: TextureHandle,
    portrait_pleased: TextureHandle,
    portrait_annoyed: TextureHandle,
}

impl UiAssets {
    pub fn load(ctx: &egui::Context) -> Self {
        let mut pieces = HashMap::new();
        let piece_defs: [(Color, Role, &str, &[u8]); 12] = [
            (Color::White, Role::King, "wK", include_bytes!("../../assets/pieces/wK.svg")),
            (Color::White, Role::Queen, "wQ", include_bytes!("../../assets/pieces/wQ.svg")),
            (Color::White, Role::Rook, "wR", include_bytes!("../../assets/pieces/wR.svg")),
            (Color::White, Role::Bishop, "wB", include_bytes!("../../assets/pieces/wB.svg")),
            (Color::White, Role::Knight, "wN", include_bytes!("../../assets/pieces/wN.svg")),
            (Color::White, Role::Pawn, "wP", include_bytes!("../../assets/pieces/wP.svg")),
            (Color::Black, Role::King, "bK", include_bytes!("../../assets/pieces/bK.svg")),
            (Color::Black, Role::Queen, "bQ", include_bytes!("../../assets/pieces/bQ.svg")),
            (Color::Black, Role::Rook, "bR", include_bytes!("../../assets/pieces/bR.svg")),
            (Color::Black, Role::Bishop, "bB", include_bytes!("../../assets/pieces/bB.svg")),
            (Color::Black, Role::Knight, "bN", include_bytes!("../../assets/pieces/bN.svg")),
            (Color::Black, Role::Pawn, "bP", include_bytes!("../../assets/pieces/bP.svg")),
        ];

        for (color, role, key, svg_bytes) in piece_defs {
            let img = rasterize_svg(svg_bytes, PIECE_RENDER_PX);
            let tex = ctx.load_texture(format!("piece_{key}"), img, TextureOptions::LINEAR);
            pieces.insert((color, role), tex);
        }

        let portrait_neutral = decode_png_texture(
            ctx,
            "sandrone_neutral",
            include_bytes!("../../assets/portraits/sandrone_neutral.png"),
        );
        let portrait_pleased = decode_png_texture(
            ctx,
            "sandrone_pleased",
            include_bytes!("../../assets/portraits/sandrone_pleased.png"),
        );
        let portrait_annoyed = decode_png_texture(
            ctx,
            "sandrone_annoyed",
            include_bytes!("../../assets/portraits/sandrone_annoyed.png"),
        );

        Self {
            pieces,
            portrait_neutral,
            portrait_pleased,
            portrait_annoyed,
        }
    }

    pub fn piece_texture(&self, piece: Piece) -> Option<&TextureHandle> {
        self.pieces.get(&(piece.color, piece.role))
    }

    pub fn portrait(&self, mood: SandroneMood) -> &TextureHandle {
        match mood {
            SandroneMood::Neutral => &self.portrait_neutral,
            SandroneMood::Pleased => &self.portrait_pleased,
            SandroneMood::Annoyed => &self.portrait_annoyed,
        }
    }
}

fn rasterize_svg(svg_bytes: &[u8], size: u32) -> ColorImage {
    let opt = resvg::usvg::Options::default();
    if let Ok(tree) = resvg::usvg::Tree::from_data(svg_bytes, &opt)
        && let Some(mut pixmap) = resvg::tiny_skia::Pixmap::new(size, size)
    {
        let tree_size = tree.size();
        let sx = (size as f32) / tree_size.width().max(1.0);
        let sy = (size as f32) / tree_size.height().max(1.0);
        let transform = resvg::tiny_skia::Transform::from_scale(sx, sy);
        resvg::render(&tree, transform, &mut pixmap.as_mut());
        return ColorImage::from_rgba_premultiplied([size as usize, size as usize], pixmap.data());
    }
    ColorImage::new([size as usize, size as usize], egui::Color32::TRANSPARENT)
}

fn decode_png_texture(ctx: &egui::Context, name: &str, bytes: &[u8]) -> TextureHandle {
    let img = if let Ok(decoded) = image::load_from_memory(bytes) {
        let rgba = decoded.to_rgba8();
        let size = [rgba.width() as usize, rgba.height() as usize];
        ColorImage::from_rgba_unmultiplied(size, rgba.as_raw())
    } else {
        ColorImage::new([64, 64], egui::Color32::DARK_GRAY)
    };
    ctx.load_texture(name, img, TextureOptions::LINEAR)
}
