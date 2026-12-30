//! Click-through transparent board arrow overlay.
//! On Windows uses a per-pixel alpha layered window (`WS_EX_LAYERED | WS_EX_TRANSPARENT |
//! WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW`) and `WDA_EXCLUDEFROMCAPTURE`
//! so ChessPilot's own suggestion arrows never confuse the ONNX board detector.

use chesspilot_core::{board::BoardGeometry, notation::Move, Color};

#[derive(Debug, Clone, PartialEq)]
pub struct OverlayArrow {
    pub uci: String,
    /// Premultiply-ready RGBA color `[r, g, b, a]`.
    pub color: [u8; 4],
}

#[derive(Debug, Clone)]
pub struct OverlayScene {
    pub origin_x: i32,
    pub origin_y: i32,
    pub width: usize,
    pub height: usize,
    pub geometry: BoardGeometry,
    pub orientation: Color,
    pub arrows: Vec<OverlayArrow>,
}

/// Signed distance from point `(px, py)` to segment `(x1, y1)-(x2, y2)`.
fn dist_to_segment(px: f32, py: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    let dx = x2 - x1;
    let dy = y2 - y1;
    let len_sq = dx * dx + dy * dy;
    if len_sq < 1e-4 {
        return ((px - x1).powi(2) + (py - y1).powi(2)).sqrt();
    }
    let t = (((px - x1) * dx + (py - y1) * dy) / len_sq).clamp(0.0, 1.0);
    let proj_x = x1 + t * dx;
    let proj_y = y1 + t * dy;
    ((px - proj_x).powi(2) + (py - proj_y).powi(2)).sqrt()
}

/// Point-in-triangle check for crisp arrowheads.
fn in_triangle(px: f32, py: f32, a: (f32, f32), b: (f32, f32), c: (f32, f32)) -> bool {
    let sign = |p1: (f32, f32), p2: (f32, f32), p3: (f32, f32)| -> f32 {
        (p1.0 - p3.0) * (p2.1 - p3.1) - (p2.0 - p3.0) * (p1.1 - p3.1)
    };
    let d1 = sign((px, py), a, b);
    let d2 = sign((px, py), b, c);
    let d3 = sign((px, py), c, a);
    let has_neg = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
    let has_pos = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
    !(has_neg && has_pos)
}

/// Blend a premultiplied BGRA pixel over `dst` (`[b, g, r, a]`).
fn blend_premultiplied(dst: &mut [u8], color: [u8; 4], coverage: f32) {
    let alpha = (f32::from(color[3]) / 255.0) * coverage.clamp(0.0, 1.0);
    if alpha <= 0.001 {
        return;
    }
    let src_b = f32::from(color[2]) * alpha;
    let src_g = f32::from(color[1]) * alpha;
    let src_r = f32::from(color[0]) * alpha;
    let inv = 1.0 - alpha;
    dst[0] = (src_b + f32::from(dst[0]) * inv).clamp(0.0, 255.0) as u8;
    dst[1] = (src_g + f32::from(dst[1]) * inv).clamp(0.0, 255.0) as u8;
    dst[2] = (src_r + f32::from(dst[2]) * inv).clamp(0.0, 255.0) as u8;
    dst[3] = (alpha * 255.0 + f32::from(dst[3]) * inv).clamp(0.0, 255.0) as u8;
}

/// Render an `OverlayScene` into a tightly packed premultiplied BGRA buffer
/// sized to the board bounding box (relative to `origin_x, origin_y`).
pub fn render_board_arrows(
    board_w: usize,
    board_h: usize,
    scene: &OverlayScene,
) -> Result<Vec<u8>, String> {
    let count = board_w
        .checked_mul(board_h)
        .filter(|&n| n > 0 && n <= 16 * 1024 * 1024)
        .ok_or("Invalid overlay canvas dimensions")?;
    let mut bgra = vec![0u8; count * 4];
    let sq = scene.geometry.square_size as f32;
    let half_stroke = (sq * 0.11).max(3.0);
    let head_len = (sq * 0.44).max(12.0);
    let head_half_w = head_len * 0.56;

    for arrow in scene.arrows.iter().rev() {
        let Ok(mv) = Move::parse(&arrow.uci) else {
            continue;
        };
        let (from, to) = mv.indices(scene.orientation);
        let x1 = (from.0 as f32 + 0.5) * sq;
        let y1 = (from.1 as f32 + 0.5) * sq;
        let x2 = (to.0 as f32 + 0.5) * sq;
        let y2 = (to.1 as f32 + 0.5) * sq;
        let dx = x2 - x1;
        let dy = y2 - y1;
        let len = (dx * dx + dy * dy).sqrt();
        if len < 4.0 {
            continue;
        }
        let ux = dx / len;
        let uy = dy / len;
        let px_perp = -uy;
        let py_perp = ux;
        let shaft_x2 = x2 - ux * (head_len * 0.65);
        let shaft_y2 = y2 - uy * (head_len * 0.65);
        let tip = (x2, y2);
        let base_l = (
            x2 - ux * head_len + px_perp * head_half_w,
            y2 - uy * head_len + py_perp * head_half_w,
        );
        let base_r = (
            x2 - ux * head_len - px_perp * head_half_w,
            y2 - uy * head_len - py_perp * head_half_w,
        );

        let pad = (head_half_w + half_stroke + 2.0) as i32;
        let min_x = (x1.min(x2) as i32 - pad).max(0) as usize;
        let max_x = (x1.max(x2) as i32 + pad).min(board_w as i32) as usize;
        let min_y = (y1.min(y2) as i32 - pad).max(0) as usize;
        let max_y = (y1.max(y2) as i32 + pad).min(board_h as i32) as usize;

        for y in min_y..max_y {
            for x in min_x..max_x {
                let fx = x as f32 + 0.5;
                let fy = y as f32 + 0.5;
                let d = dist_to_segment(fx, fy, x1, y1, shaft_x2, shaft_y2);
                let shaft_cov = (half_stroke + 0.75 - d).clamp(0.0, 1.0);
                let head_cov = if in_triangle(fx, fy, tip, base_l, base_r) {
                    1.0
                } else {
                    0.0
                };
                let cov = shaft_cov.max(head_cov);
                if cov > 0.0 {
                    let idx = (y * board_w + x) * 4;
                    blend_premultiplied(&mut bgra[idx..idx + 4], arrow.color, cov);
                }
            }
        }
    }
    Ok(bgra)
}

#[cfg(windows)]
mod platform {
    use super::{render_board_arrows, OverlayScene};
    use std::{
        ffi::c_void,
        mem::size_of,
        ptr::{null, null_mut},
    };
    use windows_sys::Win32::{
        Foundation::{COLORREF, HWND, POINT, SIZE},
        Graphics::Gdi::*,
        System::LibraryLoader::GetModuleHandleW,
        UI::WindowsAndMessaging::*,
    };

    const CLASS_NAME: &[u16] = &[
        b'C' as u16,
        b'h' as u16,
        b'e' as u16,
        b's' as u16,
        b's' as u16,
        b'P' as u16,
        b'i' as u16,
        b'l' as u16,
        b'o' as u16,
        b't' as u16,
        b'O' as u16,
        b'v' as u16,
        b'l' as u16,
        0,
    ];

    fn register_class() {
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(|| unsafe {
            let hinst = GetModuleHandleW(null());
            let wc = WNDCLASSW {
                lpfnWndProc: Some(DefWindowProcW),
                hInstance: hinst,
                lpszClassName: CLASS_NAME.as_ptr(),
                ..std::mem::zeroed()
            };
            RegisterClassW(&wc);
        });
    }

    pub struct NativeOverlay {
        hwnd: isize,
    }

    impl NativeOverlay {
        pub fn new() -> Result<Self, String> {
            register_class();
            let hwnd = unsafe {
                CreateWindowExW(
                    WS_EX_LAYERED
                        | WS_EX_TRANSPARENT
                        | WS_EX_TOPMOST
                        | WS_EX_NOACTIVATE
                        | WS_EX_TOOLWINDOW,
                    CLASS_NAME.as_ptr(),
                    CLASS_NAME.as_ptr(),
                    WS_POPUP,
                    0,
                    0,
                    1,
                    1,
                    null_mut(),
                    null_mut(),
                    GetModuleHandleW(null()),
                    null(),
                )
            };
            if hwnd.is_null() {
                return Err("Could not create overlay window".into());
            }
            // Exclude overlay arrows from screen capture (Windows 10 2004+).
            let _ = unsafe { SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE) };
            Ok(Self {
                hwnd: hwnd as isize,
            })
        }

        pub fn show(&self, scene: &OverlayScene) -> Result<(), String> {
            if scene.arrows.is_empty() {
                self.hide();
                return Ok(());
            }
            let hwnd = self.hwnd as HWND;
            let board_w = (scene.geometry.square_size * 8.0).round().max(1.0) as usize;
            let board_h = (scene.geometry.square_size * 8.0).round().max(1.0) as usize;
            let bgra = render_board_arrows(board_w, board_h, scene)?;
            let x = scene.origin_x + scene.geometry.x.round() as i32;
            let y = scene.origin_y + scene.geometry.y.round() as i32;
            unsafe {
                let screen = GetDC(null_mut());
                if screen.is_null() {
                    return Err("Overlay GetDC failed".into());
                }
                let mem = CreateCompatibleDC(screen);
                if mem.is_null() {
                    ReleaseDC(null_mut(), screen);
                    return Err("Overlay CreateCompatibleDC failed".into());
                }
                let bmi = BITMAPINFO {
                    bmiHeader: BITMAPINFOHEADER {
                        biSize: size_of::<BITMAPINFOHEADER>() as u32,
                        biWidth: board_w as i32,
                        biHeight: -(board_h as i32),
                        biPlanes: 1,
                        biBitCount: 32,
                        biCompression: BI_RGB,
                        ..std::mem::zeroed()
                    },
                    ..std::mem::zeroed()
                };
                let mut bits: *mut c_void = null_mut();
                let bmp = CreateDIBSection(screen, &bmi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
                if !bmp.is_null() && !bits.is_null() {
                    std::ptr::copy_nonoverlapping(bgra.as_ptr(), bits.cast::<u8>(), bgra.len());
                    let prev = SelectObject(mem, bmp);
                    let dst = POINT { x, y };
                    let size = SIZE {
                        cx: board_w as i32,
                        cy: board_h as i32,
                    };
                    let src = POINT { x: 0, y: 0 };
                    let blend = BLENDFUNCTION {
                        BlendOp: AC_SRC_OVER as u8,
                        BlendFlags: 0,
                        SourceConstantAlpha: 255,
                        AlphaFormat: AC_SRC_ALPHA as u8,
                    };
                    UpdateLayeredWindow(
                        hwnd,
                        screen,
                        &dst,
                        &size,
                        mem,
                        &src,
                        COLORREF::default(),
                        &blend,
                        ULW_ALPHA,
                    );
                    ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                    SelectObject(mem, prev);
                    DeleteObject(bmp);
                }
                DeleteDC(mem);
                ReleaseDC(null_mut(), screen);
            }
            Ok(())
        }

        pub fn hide(&self) {
            unsafe {
                ShowWindow(self.hwnd as HWND, SW_HIDE);
            }
        }
    }

    impl Drop for NativeOverlay {
        fn drop(&mut self) {
            if self.hwnd != 0 {
                unsafe {
                    DestroyWindow(self.hwnd as HWND);
                }
            }
        }
    }
}

#[cfg(not(windows))]
mod platform {
    use super::OverlayScene;
    pub struct NativeOverlay;
    impl NativeOverlay {
        pub fn new() -> Result<Self, String> {
            Ok(Self)
        }
        pub fn show(&self, _scene: &OverlayScene) -> Result<(), String> {
            Ok(())
        }
        pub fn hide(&self) {}
    }
}

pub use platform::NativeOverlay;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_visible_arrow_pixels_into_bgra_canvas() {
        let scene = OverlayScene {
            origin_x: 0,
            origin_y: 0,
            width: 320,
            height: 320,
            geometry: BoardGeometry::new(0.0, 0.0, 40.0).unwrap(),
            orientation: Color::White,
            arrows: vec![OverlayArrow {
                uci: "e2e4".into(),
                color: [76, 175, 80, 220],
            }],
        };
        let bgra = render_board_arrows(320, 320, &scene).unwrap();
        let non_transparent = bgra.as_chunks::<4>().0.iter().filter(|p| p[3] > 0).count();
        assert!(non_transparent > 100);
    }
}
