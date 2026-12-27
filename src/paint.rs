//! One premultiplied BGRA surface. Direct2D paints on demand, with no animation loop.
#![allow(unsafe_op_in_unsafe_fn)]
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    ffi::c_void,
};
use windows::{
    Win32::{
        Foundation::*,
        Graphics::{
            Direct2D::{Common::*, *},
            DirectWrite::*,
            Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM,
            Gdi::*,
        },
        UI::WindowsAndMessaging::*,
    },
    core::{Result, w},
};
use windows_numerics::Vector2;

pub type Rect = D2D_RECT_F;
pub fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect {
        left: x,
        top: y,
        right: x + w,
        bottom: y + h,
    }
}
pub fn contains(r: Rect, x: f32, y: f32) -> bool {
    x >= r.left && x < r.right && y >= r.top && y < r.bottom
}
fn rgba(c: u32, a: f32) -> D2D1_COLOR_F {
    D2D1_COLOR_F {
        r: ((c >> 16) & 255) as f32 / 255.,
        g: ((c >> 8) & 255) as f32 / 255.,
        b: (c & 255) as f32 / 255.,
        a,
    }
}
const PIXEL: D2D1_PIXEL_FORMAT = D2D1_PIXEL_FORMAT {
    format: DXGI_FORMAT_B8G8R8A8_UNORM,
    alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
};
pub struct Text {
    pub layout: IDWriteTextLayout,
    pub w: f32,
    pub h: f32,
}
pub struct Canvas {
    rt: ID2D1DCRenderTarget,
    write: IDWriteFactory,
    brush: ID2D1SolidColorBrush,
    formats: RefCell<HashMap<(u32, u8), IDWriteTextFormat>>,
    chat: RefCell<Option<(u64, ID2D1Bitmap)>>,
    sky: RefCell<Option<ID2D1Bitmap>>,
    dc: HDC,
    bitmap: HBITMAP,
    old: HGDIOBJ,
    size: SIZE,
    #[cfg(test)]
    pub pixels: *mut c_void,
    pub w: f32,
    pub h: f32,
    pub contrast: Cell<bool>,
}
impl Drop for Canvas {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            let _ = DeleteObject(self.bitmap.into());
            let _ = DeleteDC(self.dc);
        }
    }
}
impl Canvas {
    pub fn new(width: i32, height: i32, scale: f32) -> Result<Self> {
        unsafe {
            let factory: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let write: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let rt = factory.CreateDCRenderTarget(&D2D1_RENDER_TARGET_PROPERTIES {
                r#type: D2D1_RENDER_TARGET_TYPE_SOFTWARE,
                pixelFormat: PIXEL,
                dpiX: scale * 96.,
                dpiY: scale * 96.,
                ..Default::default()
            })?;
            rt.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            let brush = rt.CreateSolidColorBrush(&rgba(0xffffff, 1.), None)?;
            let info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as _,
                    biWidth: width,
                    biHeight: -height,
                    biPlanes: 1,
                    biBitCount: 32,
                    ..Default::default()
                },
                ..Default::default()
            };
            let mut pixels: *mut c_void = std::ptr::null_mut();
            let bitmap = CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut pixels, None, 0)?;
            let dc = CreateCompatibleDC(None);
            let old = SelectObject(dc, bitmap.into());
            let c = Self {
                contrast: Cell::new(false),
                rt,
                write,
                brush,
                formats: RefCell::default(),
                chat: RefCell::default(),
                sky: RefCell::default(),
                dc,
                bitmap,
                old,
                size: SIZE {
                    cx: width,
                    cy: height,
                },
                #[cfg(test)]
                pixels,
                w: width as f32 / scale,
                h: height as f32 / scale,
            };
            c.rt.BindDC(
                dc,
                &RECT {
                    right: width,
                    bottom: height,
                    ..Default::default()
                },
            )?;
            Ok(c)
        }
    }
    pub fn begin(&self) {
        unsafe {
            self.rt.BeginDraw();
            self.rt.Clear(Some(&rgba(0, 0.)));
        }
    }
    pub fn finish(&self) -> Result<()> {
        unsafe { self.rt.EndDraw(None, None) }
    }
    pub fn present(&self, hwnd: HWND, opacity: u8) -> Result<()> {
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: opacity,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        unsafe {
            UpdateLayeredWindow(
                hwnd,
                None,
                None,
                Some(&self.size),
                Some(self.dc),
                Some(&POINT::default()),
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            )
        }
    }
    fn color(&self, c: u32, a: f32) -> &ID2D1SolidColorBrush {
        unsafe { self.brush.SetColor(&rgba(c, a)) }
        &self.brush
    }
    pub fn fill(&self, r: Rect, k: f32, c: u32) {
        self.alpha(r, k, c, 1.)
    }
    pub fn alpha(&self, r: Rect, k: f32, c: u32, a: f32) {
        unsafe {
            self.rt.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: r,
                    radiusX: k,
                    radiusY: k,
                },
                self.color(c, a),
            );
        }
    }
    pub fn border(&self, r: Rect, k: f32, c: u32) {
        unsafe {
            self.rt.DrawRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: r,
                    radiusX: k,
                    radiusY: k,
                },
                self.color(c, 1.),
                1.,
                None,
            );
        }
    }
    pub fn line(&self, x: f32, y: f32, x2: f32, y2: f32, c: u32, thick: f32) {
        unsafe {
            self.rt.DrawLine(
                Vector2 { X: x, Y: y },
                Vector2 { X: x2, Y: y2 },
                self.color(c, 1.),
                thick,
                None,
            );
        }
    }
    pub fn clip(&self, r: Rect) {
        unsafe { self.rt.PushAxisAlignedClip(&r, D2D1_ANTIALIAS_MODE_ALIASED) }
    }
    pub fn unclip(&self) {
        unsafe { self.rt.PopAxisAlignedClip() }
    }
    pub fn invalidate_chat(&self) {
        self.chat.borrow_mut().take();
    }
    // The chat is always drawn first on a transparent target. Keep a single surface,
    // so that a new notification or clock tick doesn't rebuild every DirectWrite layout.
    pub fn chat_layer(&self, key: u64, draw: impl FnOnce()) {
        let mut cache = self.chat.borrow_mut();
        unsafe {
            if let Some((old, bitmap)) = cache.as_ref()
                && *old == key
            {
                self.rt.DrawBitmap(
                    bitmap,
                    None,
                    1.,
                    D2D1_BITMAP_INTERPOLATION_MODE_NEAREST_NEIGHBOR,
                    None,
                );
                return;
            }
            draw();
            let (mut dx, mut dy) = (0., 0.);
            self.rt.GetDpi(&mut dx, &mut dy);
            let bitmap = if let Some((_, b)) = cache.take() {
                b
            } else if let Ok(b) = self.rt.CreateBitmap(
                self.rt.GetPixelSize(),
                None,
                0,
                &D2D1_BITMAP_PROPERTIES {
                    pixelFormat: PIXEL,
                    dpiX: dx,
                    dpiY: dy,
                },
            ) {
                b
            } else {
                return;
            };
            if bitmap.CopyFromRenderTarget(None, &self.rt, None).is_ok() {
                *cache = Some((key, bitmap))
            }
        }
    }
    #[cfg(test)]
    pub fn has_chat_layer(&self) -> bool {
        self.chat.borrow().is_some()
    }
    pub fn release_image(&self) {
        self.sky.borrow_mut().take();
    }
    pub fn landscape(&self, r: Rect) {
        unsafe {
            let mut sky = self.sky.borrow_mut();
            if sky.is_none() {
                let mut pixels = include_bytes!("../assets/valley.rgba").to_vec();
                for p in pixels.as_chunks_mut::<4>().0 {
                    p.swap(0, 2)
                }
                *sky = self
                    .rt
                    .CreateBitmap(
                        D2D_SIZE_U {
                            width: 800,
                            height: 360,
                        },
                        Some(pixels.as_ptr().cast()),
                        3200,
                        &D2D1_BITMAP_PROPERTIES {
                            pixelFormat: PIXEL,
                            dpiX: 96.,
                            dpiY: 96.,
                        },
                    )
                    .ok();
            }
            if let Some(b) = sky.as_ref() {
                let w = r.right - r.left;
                let h = r.bottom - r.top;
                let s = (800. / w).min(360. / h);
                let src = rect((800. - w * s) * 0.8, (360. - h * s) * 0.5, w * s, h * s);
                self.rt.DrawBitmap(
                    b,
                    Some(&r),
                    1.,
                    D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
                    Some(&src),
                );
            }
        }
    }
    // face 0 = regular, 1 = semibold, 2 = bold, 3 = Windows glyphs.
    pub fn layout(&self, s: &str, px: f32, face: u8, width: f32, height: f32, wrap: bool) -> Text {
        unsafe {
            let mut cache = self.formats.borrow_mut();
            let fmt = cache.entry((px.to_bits(), face)).or_insert_with(|| {
                let family = match face {
                    3 => w!("Segoe MDL2 Assets"),
                    4..=6 => w!("Arial"),
                    7..=9 => w!("Verdana"),
                    10..=12 => w!("Tahoma"),
                    _ => w!("Segoe UI"),
                };
                let weight = match if face >= 4 { (face - 4) % 3 } else { face } {
                    1 => DWRITE_FONT_WEIGHT_SEMI_BOLD,
                    2 => DWRITE_FONT_WEIGHT_BOLD,
                    _ => DWRITE_FONT_WEIGHT_NORMAL,
                };
                self.write
                    .CreateTextFormat(
                        family,
                        None,
                        weight,
                        DWRITE_FONT_STYLE_NORMAL,
                        DWRITE_FONT_STRETCH_NORMAL,
                        px,
                        w!("id-ID"),
                    )
                    .expect("Windows font")
            });
            let units: Vec<u16> = s.encode_utf16().collect();
            let layout = self
                .write
                .CreateTextLayout(&units, &*fmt, width.max(1.), height.max(1.))
                .expect("DirectWrite layout");
            let _ = layout.SetWordWrapping(if wrap {
                DWRITE_WORD_WRAPPING_WRAP
            } else {
                DWRITE_WORD_WRAPPING_NO_WRAP
            });
            if face != 3
                && let Ok(mark) = self.write.CreateEllipsisTrimmingSign(&*fmt)
            {
                let _ = layout.SetTrimming(
                    &DWRITE_TRIMMING {
                        granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER,
                        ..Default::default()
                    },
                    &mark,
                );
            }
            let mut metrics = DWRITE_TEXT_METRICS::default();
            let _ = layout.GetMetrics(&mut metrics);
            Text {
                layout,
                w: metrics.width.ceil().min(width),
                h: metrics.height.ceil().min(height),
            }
        }
    }
    pub fn ink(&self, text: &Text, x: f32, y: f32, c: u32) {
        unsafe {
            if self.contrast.get() && c >= 0x500000 {
                for (dx, dy) in [(0., 1.5), (1., 0.), (-1., 0.), (0., -1.)] {
                    self.rt.DrawTextLayout(
                        Vector2 {
                            X: x + dx,
                            Y: y + dy,
                        },
                        &text.layout,
                        self.color(0x010307, 1.),
                        D2D1_DRAW_TEXT_OPTIONS_CLIP,
                    );
                }
            }
            self.rt.DrawTextLayout(
                Vector2 { X: x, Y: y },
                &text.layout,
                self.color(c, 1.),
                D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT | D2D1_DRAW_TEXT_OPTIONS_CLIP,
            )
        }
    }
    pub fn highlight(&self, t: &Text, len: u32, c: u32) {
        unsafe {
            if let Ok(brush) = self.rt.CreateSolidColorBrush(&rgba(c, 1.), None) {
                let _ = t.layout.SetDrawingEffect(
                    &brush,
                    DWRITE_TEXT_RANGE {
                        startPosition: 0,
                        length: len,
                    },
                );
            }
        }
    }
    pub fn label(&self, r: Rect, s: &str, px: f32, face: u8, c: u32, center: bool) {
        let t = self.layout(
            s,
            px,
            face,
            r.right - r.left,
            (r.bottom - r.top).max(px * 1.5),
            false,
        );
        self.ink(
            &t,
            if center {
                ((r.left + r.right - t.w) / 2.).round()
            } else {
                r.left
            },
            ((r.top + r.bottom - t.h) / 2.).round(),
            c,
        );
    }
    pub fn icon(&self, r: Rect, code: char, px: f32, c: u32) {
        self.label(r, &code.to_string(), px, 3, c, true)
    }
}

// Render an example over the same scene as the home preview.
#[cfg(test)]
impl Canvas {
    pub fn scene(&mut self, x: f32, y: f32, width: f32, height: f32) {
        self.landscape(rect(0., 0., self.w, self.h));
        let (cx, cy) = (self.w / 2., self.h / 2.);
        for (a, b) in [(1., 0.), (-1., 0.), (0., 1.), (0., -1.)] {
            self.line(
                cx + a * 4.,
                cy + b * 4.,
                cx + a * 11.,
                cy + b * 11.,
                0xffffff,
                1.5,
            );
        }
        unsafe {
            self.rt.SetTransform(&windows_numerics::Matrix3x2 {
                M11: 1.,
                M12: 0.,
                M21: 0.,
                M22: 1.,
                M31: x,
                M32: y,
            });
        }
        self.w = width;
        self.h = height;
    }
}
