use eframe::egui::{self, FontData, FontDefinitions, FontFamily};
use std::sync::Arc;

/// Load Traditional Chinese system font (Noto Sans CJK TC, index=3) into egui.
pub fn install_cjk_fonts(ctx: &egui::Context) {
    let candidates: [(&str, u32); 4] = [
        ("/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc", 3),
        ("/usr/share/fonts/noto-cjk/NotoSansCJK-Medium.ttc", 3),
        ("/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc", 0),
        ("/usr/share/fonts/TTF/NotoSansTC-Regular.ttf", 0),
    ];

    for (path, index) in candidates {
        if let Ok(bytes) = std::fs::read(path) {
            let mut fonts = FontDefinitions::default();
            let mut data = FontData::from_owned(bytes);
            data.index = index;
            fonts.font_data.insert("noto_cjk_tc".to_owned(), Arc::new(data));
            fonts
                .families
                .entry(FontFamily::Proportional)
                .or_default()
                .insert(0, "noto_cjk_tc".to_owned());
            fonts
                .families
                .entry(FontFamily::Monospace)
                .or_default()
                .push("noto_cjk_tc".to_owned());
            ctx.set_fonts(fonts);
            return;
        }
    }
}
