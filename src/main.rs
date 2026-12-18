#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod server;
mod web;

use egui::{
    Align2, Color32, ColorImage, FontId, Pos2, Rect, RichText, Rounding, Sense, Stroke,
    TextureHandle, TextureOptions, Ui, Vec2,
};
use qrcode::{Color as QrColor, QrCode};
use server::{
    adb_bin, adb_push_to_phone, copy_files_into_vault, list_available_drives, list_vault_files,
    open_folder, open_url, reveal_in_explorer, start_server, AppState, VaultFile,
};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

const BG_BED: Color32 = Color32::from_rgb(10, 12, 18);
const BG_PANEL: Color32 = Color32::from_rgb(18, 22, 32);
const BG_CARD: Color32 = Color32::from_rgb(24, 30, 44);
const BG_HOVER: Color32 = Color32::from_rgb(33, 41, 58);
const BORDER: Color32 = Color32::from_rgb(38, 47, 68);
const ACCENT: Color32 = Color32::from_rgb(34, 211, 238);
const ACCENT_DIM: Color32 = Color32::from_rgb(14, 48, 60);
const OK_GREEN: Color32 = Color32::from_rgb(52, 211, 153);
const WARN_AMBER: Color32 = Color32::from_rgb(251, 191, 36);
const TEXT_PRI: Color32 = Color32::from_rgb(238, 242, 248);
const TEXT_SEC: Color32 = Color32::from_rgb(148, 160, 184);
const TEXT_MUT: Color32 = Color32::from_rgb(96, 108, 132);

fn main() -> eframe::Result<()> {
    let state = start_server().expect("Không khởi động được server Truyền Tống");
    let icon = build_window_icon();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Truyền Tống — 0% Nén (PC ↔ Điện thoại)")
            .with_inner_size([920.0, 575.0])
            .with_min_inner_size([740.0, 500.0])
            .with_icon(icon),
        ..Default::default()
    };

    eframe::run_native(
        "TruyenTong",
        options,
        Box::new(move |cc| Ok(Box::new(TruyenTongApp::new(cc, state)))),
    )
}

struct TruyenTongApp {
    state: Arc<AppState>,
    selected_ip_idx: usize,
    qr_tex: Option<TextureHandle>,
    qr_for_url: String,
    files: Vec<VaultFile>,
    last_rev: u64,
    last_scan: Instant,
    drives: Vec<String>,
    has_adb: bool,
}

impl TruyenTongApp {
    fn new(cc: &eframe::CreationContext<'_>, state: Arc<AppState>) -> Self {
        *state.repaint_ctx.lock().unwrap() = Some(cc.egui_ctx.clone());
        install_vietnamese_font(&cc.egui_ctx);
        apply_theme(&cc.egui_ctx);

        let files = list_vault_files(&state.current_dir());
        let rev = state.rev.load(Ordering::Relaxed);
        let drives = list_available_drives();
        let has_adb = adb_bin().is_some();

        Self {
            state,
            selected_ip_idx: 0,
            qr_tex: None,
            qr_for_url: String::new(),
            files,
            last_rev: rev,
            last_scan: Instant::now(),
            drives,
            has_adb,
        }
    }

    fn current_ip(&self) -> String {
        self.state
            .ips
            .get(self.selected_ip_idx)
            .or_else(|| self.state.ips.first())
            .cloned()
            .unwrap_or_else(|| "127.0.0.1".into())
    }

    fn ensure_qr_texture(&mut self, ctx: &egui::Context) {
        let ip = self.current_ip();
        let qr_url = format!("http://{}:{}/?pin={}", ip, self.state.port, self.state.pin);
        if self.qr_tex.is_some() && self.qr_for_url == qr_url {
            return;
        }
        if let Some(img) = render_qr_color_image(&qr_url, 6, 3) {
            self.qr_tex = Some(ctx.load_texture("tt_qr", img, TextureOptions::NEAREST));
            self.qr_for_url = qr_url;
        }
    }

    fn refresh_files_if_needed(&mut self) {
        let rev = self.state.rev.load(Ordering::Relaxed);
        if rev != self.last_rev || self.last_scan.elapsed() >= Duration::from_millis(1200) {
            self.files = list_vault_files(&self.state.current_dir());
            self.last_rev = rev;
            self.last_scan = Instant::now();
        }
    }

    fn handle_os_drops(&mut self, ctx: &egui::Context) {
        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.clone())
                .collect()
        });
        if !dropped.is_empty() {
            copy_files_into_vault(Arc::clone(&self.state), dropped);
        }
    }

    fn pick_files_dialog(&self) {
        if let Some(picked) = rfd::FileDialog::new()
            .set_title("Chọn Video / Ảnh / File gốc để truyền tống (0% nén)")
            .pick_files()
        {
            if !picked.is_empty() {
                copy_files_into_vault(Arc::clone(&self.state), picked);
            }
        }
    }
}

impl eframe::App for TruyenTongApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.ensure_qr_texture(ctx);
        self.refresh_files_if_needed();
        self.handle_os_drops(ctx);
        ctx.request_repaint_after(Duration::from_millis(1200));

        // 1. Top Header Bar
        egui::TopBottomPanel::top("top_bar")
            .exact_height(54.0)
            .frame(egui::Frame::none().fill(BG_PANEL).inner_margin(egui::Margin::symmetric(18.0, 9.0)).stroke(Stroke::new(1.0_f32, BORDER)))
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    // Brand emblem
                    let (em_r, _) = ui.allocate_exact_size(Vec2::new(34.0, 34.0), Sense::hover());
                    paint_emblem(ui.painter(), em_r);
                    ui.add_space(6.0);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        ui.label(RichText::new("Truyền Tống").size(16.0).strong().color(TEXT_PRI));
                        ui.label(RichText::new("Truyền file gốc 2 chiều PC ↔ Điện thoại • 0% nén").size(11.0).color(TEXT_SEC));
                    });

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        // Live Wi-Fi pill
                        egui::Frame::none()
                            .fill(ACCENT_DIM)
                            .rounding(Rounding::same(99.0))
                            .inner_margin(egui::Margin::symmetric(12.0, 5.0))
                            .stroke(Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(34, 211, 238, 90)))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                    let (dr, _) = ui.allocate_exact_size(Vec2::new(8.0, 8.0), Sense::hover());
                                    ui.painter().circle_filled(dr.center(), 4.0, OK_GREEN);
                                    ui.label(RichText::new(format!("Wi-Fi LAN :{}", self.state.port)).size(11.5).strong().color(ACCENT));
                                });
                            });
                        ui.add_space(6.0);
                        if ui.button(RichText::new("Mở bản Web").size(11.5).color(TEXT_SEC)).clicked() {
                            open_url(&format!("http://127.0.0.1:{}", self.state.port));
                        }
                    });
                });
            });

        // 2. Bottom Status Bar
        egui::TopBottomPanel::bottom("status_bar")
            .exact_height(28.0)
            .frame(egui::Frame::none().fill(BG_PANEL).inner_margin(egui::Margin::symmetric(16.0, 5.0)).stroke(Stroke::new(1.0_f32, BORDER)))
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    let msg = self.state.status_msg.lock().unwrap().clone();
                    ui.label(RichText::new(msg).size(11.5).color(TEXT_SEC));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new("Độ nét gốc 100% • Không qua đám mây").size(10.5).color(TEXT_MUT));
                    });
                });
            });

        // 3. Left Connect & Folder Panel
        egui::SidePanel::left("left_connect")
            .exact_width(284.0)
            .resizable(false)
            .frame(egui::Frame::none().fill(BG_BED).inner_margin(egui::Margin { left: 14.0, right: 7.0, top: 12.0, bottom: 12.0 }))
            .show(ctx, |ui| {
                egui::Frame::none()
                    .fill(BG_PANEL)
                    .rounding(Rounding::same(14.0))
                    .inner_margin(egui::Margin::same(14.0))
                    .stroke(Stroke::new(1.0_f32, BORDER))
                    .show(ui, |ui| {
                        ui.set_min_height(ui.available_height());
                        ui.label(RichText::new("Quét QR bằng Điện thoại").size(13.0).strong().color(TEXT_PRI));
                        ui.add_space(8.0);

                        // Crisp White Framed QR Code
                        if let Some(ref tex) = self.qr_tex {
                            egui::Frame::none()
                                .fill(Color32::WHITE)
                                .rounding(Rounding::same(12.0))
                                .inner_margin(egui::Margin::same(8.0))
                                .show(ui, |ui| {
                                    ui.vertical_centered(|ui| {
                                        ui.image((tex.id(), Vec2::new(164.0, 164.0)));
                                    });
                                });
                        }
                        ui.add_space(8.0);

                        // IP Adapter Selector (if >1 LAN IP)
                        if self.state.ips.len() > 1 {
                            let cur_ip = self.current_ip();
                            egui::ComboBox::from_id_salt("ip_pick")
                                .selected_text(format!("Mạng LAN: {}", cur_ip))
                                .width(ui.available_width())
                                .show_ui(ui, |ui| {
                                    for (idx, ip) in self.state.ips.iter().enumerate() {
                                        if ui.selectable_label(self.selected_ip_idx == idx, ip).clicked() {
                                            self.selected_ip_idx = idx;
                                        }
                                    }
                                });
                            ui.add_space(6.0);
                        }

                        // LAN URL + Copy
                        let lan_url = format!("http://{}:{}", self.current_ip(), self.state.port);
                        egui::Frame::none()
                            .fill(BG_BED)
                            .rounding(Rounding::same(8.0))
                            .inner_margin(egui::Margin::symmetric(10.0, 5.0))
                            .stroke(Stroke::new(1.0_f32, BORDER))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.add(egui::Label::new(RichText::new(&lan_url).size(11.5).color(ACCENT).monospace()).truncate());
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        if ui.small_button("Copy").clicked() {
                                            let full = format!("{}/?pin={}", lan_url, self.state.pin);
                                            ctx.copy_text(full);
                                            self.state.set_status("Đã copy link kèm mã PIN!");
                                        }
                                    });
                                });
                            });
                        ui.add_space(6.0);

                        // PIN Card
                        egui::Frame::none()
                            .fill(Color32::from_rgba_unmultiplied(52, 211, 153, 18))
                            .rounding(Rounding::same(8.0))
                            .inner_margin(egui::Margin::symmetric(10.0, 5.0))
                            .stroke(Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(52, 211, 153, 70)))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new("Mã PIN bảo vệ").size(12.0).color(TEXT_SEC));
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        ui.label(RichText::new(&self.state.pin).size(16.5).strong().color(OK_GREEN).monospace());
                                    });
                                });
                            });

                        ui.add_space(10.0);
                        ui.label(RichText::new("Thư mục / Ổ đĩa kho").size(12.0).strong().color(TEXT_PRI));
                        ui.add_space(4.0);

                        // Quick Drive Pills
                        let cur_dir = self.state.current_dir();
                        let cur_dir_upper = cur_dir.to_string_lossy().to_uppercase();
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
                            for drv in self.drives.clone() {
                                let active = cur_dir_upper.starts_with(&drv.to_uppercase());
                                let lbl = drv.trim_end_matches('\\');
                                let b = egui::Button::new(RichText::new(lbl).size(11.5).color(if active { ACCENT } else { TEXT_SEC }))
                                    .fill(if active { ACCENT_DIM } else { BG_CARD })
                                    .stroke(Stroke::new(1.0_f32, if active { ACCENT } else { BORDER }))
                                    .rounding(Rounding::same(6.0));
                                if ui.add(b).clicked() {
                                    let _ = self.state.set_dir(PathBuf::from(&drv).join("TruyenTong"));
                                }
                            }
                            if ui.small_button("Chọn thư mục...").clicked() {
                                let mut dlg = rfd::FileDialog::new();
                                if cur_dir.exists() { dlg = dlg.set_directory(&cur_dir); }
                                if let Some(picked) = dlg.pick_folder() {
                                    let _ = self.state.set_dir(picked);
                                }
                            }
                        });
                        ui.add_space(4.0);
                        ui.add(egui::Label::new(RichText::new(cur_dir.to_string_lossy().as_ref()).size(10.0).color(TEXT_MUT).monospace()).truncate());
                        ui.add_space(6.0);
                        if ui.add_sized([ui.available_width(), 28.0], egui::Button::new("Mở thư mục trên PC")).clicked() {
                            open_folder(&cur_dir);
                        }
                    });
            });

        // 4. Right Main Workspace (Drop Zone + Vault List)
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(BG_BED).inner_margin(egui::Margin { left: 7.0, right: 14.0, top: 12.0, bottom: 12.0 }))
            .show(ctx, |ui| {
                // Drop / Pick Card
                egui::Frame::none()
                    .fill(BG_PANEL)
                    .rounding(Rounding::same(14.0))
                    .inner_margin(egui::Margin::same(14.0))
                    .stroke(Stroke::new(1.0_f32, BORDER))
                    .show(ui, |ui| {
                        let drop_w = ui.available_width();
                        let (dr, resp) = ui.allocate_exact_size(Vec2::new(drop_w, 102.0), Sense::click());
                        let p = ui.painter();
                        p.rect_filled(dr, Rounding::same(12.0), if resp.hovered() { Color32::from_rgb(18, 32, 44) } else { Color32::from_rgb(14, 21, 32) });
                        p.rect_stroke(dr, Rounding::same(12.0), Stroke::new(1.5_f32, if resp.hovered() { ACCENT } else { Color32::from_rgb(48, 64, 92) }));
                        p.text(Pos2::new(dr.center().x, dr.min.y + 26.0), Align2::CENTER_CENTER, "Kéo thả Video / Ảnh gốc vào đây (0% nén)", FontId::proportional(14.5), TEXT_PRI);
                        p.text(Pos2::new(dr.center().x, dr.min.y + 46.0), Align2::CENTER_CENTER, "Giữ nguyên 100% bitrate, 60fps & 4K • Quét QR trên điện thoại để tải bản gốc", FontId::proportional(11.0), TEXT_SEC);

                        let btn_r = Rect::from_center_size(Pos2::new(dr.center().x, dr.max.y - 23.0), Vec2::new(196.0, 30.0));
                        p.rect_filled(btn_r, Rounding::same(8.0), if resp.hovered() { Color32::from_rgb(56, 224, 245) } else { ACCENT });
                        p.text(btn_r.center(), Align2::CENTER_CENTER, "+ Chọn file từ Máy tính", FontId::proportional(12.5), Color32::from_rgb(6, 16, 24));
                        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                            self.pick_files_dialog();
                        }
                    });

                ui.add_space(10.0);

                // Vault File List Card
                egui::Frame::none()
                    .fill(BG_PANEL)
                    .rounding(Rounding::same(14.0))
                    .inner_margin(egui::Margin::same(14.0))
                    .stroke(Stroke::new(1.0_f32, BORDER))
                    .show(ui, |ui| {
                        ui.set_min_height(ui.available_height());
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(format!("Kho Truyền Tống ({})", self.files.len())).size(13.5).strong().color(TEXT_PRI));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button("Làm mới").clicked() {
                                    self.files = list_vault_files(&self.state.current_dir());
                                    self.last_scan = Instant::now();
                                }
                            });
                        });
                        ui.add_space(8.0);

                        if self.files.is_empty() {
                            ui.add_space(40.0);
                            ui.vertical_centered(|ui| {
                                ui.label(RichText::new("Chưa có file nào trong kho").size(13.5).color(TEXT_SEC));
                                ui.add_space(4.0);
                                ui.label(RichText::new("Kéo thả video/ảnh vào cửa sổ này, hoặc chọn ổ D:\\VibeCut_Exports để bắn thẳng video vừa xuất!").size(11.5).color(TEXT_MUT));
                            });
                        } else {
                            egui::ScrollArea::vertical().show(ui, |ui| {
                                for f in self.files.clone() {
                                    self.ui_file_row(ui, &f);
                                    ui.add_space(6.0);
                                }
                            });
                        }
                    });
            });

        // 5. Full-Window OS Drag-and-Drop Overlay
        let hovering = ctx.input(|i| !i.raw.hovered_files.is_empty());
        if hovering {
            let sr = ctx.screen_rect();
            let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("tt_drop")));
            p.rect_filled(sr, 0.0, Color32::from_rgba_unmultiplied(6, 10, 16, 190));
            let br = Rect::from_center_size(sr.center(), Vec2::new(380.0, 96.0));
            p.rect_filled(br, Rounding::same(14.0), BG_PANEL);
            p.rect_stroke(br, Rounding::same(14.0), Stroke::new(2.0_f32, ACCENT));
            p.text(Pos2::new(br.center().x, br.center().y - 10.0), Align2::CENTER_CENTER, "Thả file vào để Truyền Tống ngay", FontId::proportional(16.0), TEXT_PRI);
            p.text(Pos2::new(br.center().x, br.center().y + 14.0), Align2::CENTER_CENTER, "Sao chép nguyên bản 0% nén • Sẵn sàng tải trên Điện thoại", FontId::proportional(11.5), ACCENT);
        }
    }
}

impl TruyenTongApp {
    fn ui_file_row(&self, ui: &mut Ui, f: &VaultFile) {
        let (tag, badge_bg, badge_fg) = file_badge(&f.name);
        egui::Frame::none()
            .fill(BG_CARD)
            .rounding(Rounding::same(10.0))
            .inner_margin(egui::Margin::symmetric(12.0, 9.0))
            .stroke(Stroke::new(1.0_f32, BORDER))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let (br, _) = ui.allocate_exact_size(Vec2::new(40.0, 34.0), Sense::hover());
                    ui.painter().rect_filled(br, Rounding::same(8.0), badge_bg);
                    ui.painter().text(br.center(), Align2::CENTER_CENTER, tag, FontId::proportional(10.5), badge_fg);

                    ui.add_space(4.0);
                    ui.vertical(|ui| {
                        ui.set_max_width((ui.available_width() - if self.has_adb { 155.0 } else { 78.0 }).max(110.0));
                        ui.add(egui::Label::new(RichText::new(&f.name).size(12.5).strong().color(TEXT_PRI)).truncate());
                        ui.label(RichText::new(fmt_size(f.size)).size(11.0).color(TEXT_SEC));
                    });

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button(RichText::new("Mở").size(11.5)).clicked() {
                            reveal_in_explorer(&f.path);
                        }
                        if self.has_adb {
                            let usb_btn = egui::Button::new(RichText::new("Đẩy USB").size(11.5).strong().color(Color32::from_rgb(6, 16, 24)))
                                .fill(ACCENT)
                                .stroke(Stroke::NONE)
                                .rounding(Rounding::same(7.0));
                            if ui.add(usb_btn).on_hover_text("Bắn thẳng bản gốc qua cáp USB vào Album Android (0% nén)").clicked() {
                                let p = f.path.clone();
                                let st = Arc::clone(&self.state);
                                let nm = f.name.clone();
                                st.set_status(format!("Đang đẩy qua cáp USB: {}...", nm));
                                thread::spawn(move || match adb_push_to_phone(&p) {
                                    Ok(ok) => st.set_status(ok),
                                    Err(err) => st.set_status(format!("Lỗi USB: {}", err)),
                                });
                            }
                        }
                    });
                });
            });
    }
}

fn render_qr_color_image(data: &str, scale: usize, border: usize) -> Option<ColorImage> {
    let code = QrCode::new(data.as_bytes()).ok()?;
    let w = code.width();
    let colors = code.to_colors();
    let img_w = (w + border * 2) * scale;
    let mut pixels = vec![Color32::WHITE; img_w * img_w];
    for y in 0..w {
        for x in 0..w {
            if colors[y * w + x] == QrColor::Dark {
                let px0 = (x + border) * scale;
                let py0 = (y + border) * scale;
                for dy in 0..scale {
                    let row = (py0 + dy) * img_w;
                    for dx in 0..scale {
                        pixels[row + px0 + dx] = Color32::from_rgb(10, 12, 18);
                    }
                }
            }
        }
    }
    Some(ColorImage { size: [img_w, img_w], pixels })
}

fn build_window_icon() -> egui::IconData {
    let sz = 64usize;
    let mut rgba = vec![0u8; sz * sz * 4];
    for y in 0..sz {
        for x in 0..sz {
            let o = (y * sz + x) * 4;
            let in_box = x >= 4 && x < 60 && y >= 4 && y < 60;
            if in_box {
                let is_arrow = (y >= 20 && y <= 26 && x >= 14 && x <= 48)
                    || (y >= 38 && y <= 44 && x >= 16 && x <= 50)
                    || (x >= 38 && x <= 50 && (y as isize - 23).abs() <= (50 - x as isize))
                    || (x >= 14 && x <= 26 && (y as isize - 41).abs() <= (x as isize - 14));
                if is_arrow {
                    rgba[o] = 34; rgba[o + 1] = 211; rgba[o + 2] = 238; rgba[o + 3] = 255;
                } else {
                    rgba[o] = 14; rgba[o + 1] = 18; rgba[o + 2] = 28; rgba[o + 3] = 255;
                }
            }
        }
    }
    egui::IconData { rgba, width: sz as u32, height: sz as u32 }
}

fn paint_emblem(p: &egui::Painter, r: Rect) {
    p.rect_filled(r, Rounding::same(9.0), Color32::from_rgb(16, 28, 42));
    p.rect_stroke(r, Rounding::same(9.0), Stroke::new(1.2_f32, Color32::from_rgba_unmultiplied(34, 211, 238, 130)));
    let cx = r.center().x;
    let cy = r.center().y;
    p.line_segment([Pos2::new(cx - 8.0, cy - 4.0), Pos2::new(cx + 8.0, cy - 4.0)], Stroke::new(2.2_f32, ACCENT));
    p.line_segment([Pos2::new(cx + 4.0, cy - 8.0), Pos2::new(cx + 8.0, cy - 4.0)], Stroke::new(2.2_f32, ACCENT));
    p.line_segment([Pos2::new(cx + 4.0, cy), Pos2::new(cx + 8.0, cy - 4.0)], Stroke::new(2.2_f32, ACCENT));

    p.line_segment([Pos2::new(cx + 8.0, cy + 5.0), Pos2::new(cx - 8.0, cy + 5.0)], Stroke::new(2.2_f32, TEXT_PRI));
    p.line_segment([Pos2::new(cx - 4.0, cy + 1.0), Pos2::new(cx - 8.0, cy + 5.0)], Stroke::new(2.2_f32, TEXT_PRI));
    p.line_segment([Pos2::new(cx - 4.0, cy + 9.0), Pos2::new(cx - 8.0, cy + 5.0)], Stroke::new(2.2_f32, TEXT_PRI));
}

fn file_badge(name: &str) -> (&'static str, Color32, Color32) {
    let ext = name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    match ext.as_str() {
        "mp4" | "mov" | "mkv" | "webm" | "avi" | "m4v" => ("VID", Color32::from_rgba_unmultiplied(34, 211, 238, 32), ACCENT),
        "jpg" | "jpeg" | "png" | "webp" | "gif" | "heic" => ("ẢNH", Color32::from_rgba_unmultiplied(52, 211, 153, 32), OK_GREEN),
        "mp3" | "wav" | "m4a" | "flac" => ("NHẠC", Color32::from_rgba_unmultiplied(251, 191, 36, 32), WARN_AMBER),
        _ => ("FILE", Color32::from_rgba_unmultiplied(148, 163, 184, 30), TEXT_SEC),
    }
}

fn fmt_size(bytes: u64) -> String {
    if bytes < 1024 {
        return format!("{} B", bytes);
    }
    let units = ["KB", "MB", "GB", "TB"];
    let mut v = bytes as f64 / 1024.0;
    let mut i = 0;
    while v >= 1024.0 && i < units.len() - 1 {
        v /= 1024.0;
        i += 1;
    }
    format!("{:.2} {}", v, units[i])
}

fn install_vietnamese_font(ctx: &egui::Context) {
    for path in [r"C:\Windows\Fonts\segoeui.ttf", r"C:\Windows\Fonts\arial.ttf"] {
        if let Ok(bytes) = fs::read(path) {
            let mut fdefs = egui::FontDefinitions::default();
            fdefs.font_data.insert("sys_vn".into(), egui::FontData::from_owned(bytes));
            fdefs.families.entry(egui::FontFamily::Proportional).or_default().insert(0, "sys_vn".into());
            ctx.set_fonts(fdefs);
            return;
        }
    }
}

fn apply_theme(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    style.interaction.tooltip_delay = 0.0;
    style.spacing.button_padding = Vec2::new(10.0, 5.0);
    let mut v = egui::Visuals::dark();
    v.panel_fill = BG_BED;
    v.window_fill = BG_PANEL;
    v.extreme_bg_color = BG_BED;
    v.override_text_color = Some(TEXT_PRI);
    v.widgets.inactive.bg_fill = BG_CARD;
    v.widgets.inactive.weak_bg_fill = BG_CARD;
    v.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRI);
    v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    v.widgets.inactive.rounding = Rounding::same(7.0);
    v.widgets.hovered.bg_fill = BG_HOVER;
    v.widgets.hovered.weak_bg_fill = BG_HOVER;
    v.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, TEXT_PRI);
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, ACCENT);
    v.widgets.hovered.rounding = Rounding::same(7.0);
    v.widgets.active.bg_fill = ACCENT_DIM;
    v.widgets.active.weak_bg_fill = ACCENT_DIM;
    v.widgets.active.fg_stroke = Stroke::new(1.0_f32, ACCENT);
    v.widgets.active.bg_stroke = Stroke::new(1.0_f32, ACCENT);
    style.visuals = v;
    ctx.set_theme(egui::Theme::Dark);
    ctx.set_style_of(egui::Theme::Dark, style);
}
