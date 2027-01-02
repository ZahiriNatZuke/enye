//! The accent bar: a small no-activate popup painted with GDI on a memory bitmap.

use std::cell::RefCell;

use enye_core::config::{BarSize, Position, Theme};
use enye_core::place::{self, Rect};
use enye_core::sys::{read_user_dword, wide};
use enye_core::tables::describe;

use crate::win::*;

const CLASS: &str = "EnyeBar";
/// Upper bound of the bar width in pixels, whatever the configuration asks for.
const MAX_WIDTH: i32 = 6000;

#[derive(Clone, Copy)]
pub struct Look {
    pub position: Position,
    pub size: BarSize,
    pub describe: bool,
    pub theme: Theme,
}

#[derive(Clone, Copy)]
struct Colors {
    background: u32,
    text: u32,
    muted: u32,
    border: u32,
    accent: u32,
    on_accent: u32,
}

struct Bar {
    hwnd: HWND,
    rounded: bool,
    dc: HANDLE,
    bitmap: HANDLE,
    stock_bitmap: HANDLE,
    bits: *mut u32,
    width: i32,
    height: i32,
    font: HANDLE,
    small_font: HANDLE,
    /// The scale the fonts were made for, in thousandths.
    font_scale: u32,
    /// Scale of the monitor times the size the user chose: every measure of the bar goes through it.
    scale: f32,
    chars: Vec<String>,
    cells: Vec<(i32, i32)>,
    /// How far the cells are shifted left when they do not all fit on the screen.
    scroll: i32,
    selected: Option<usize>,
    describe: bool,
    colors: Colors,
    /// The bitmap matches the current layout (false after a failed allocation).
    drawable: bool,
    /// How the bar on screen was asked for, to place it again when the caret is found late.
    look: Option<Look>,
    /// A panel drawn above every window (the Start menu) that the bar must not sit over.
    avoid: Option<Rect>,
}

thread_local! {
    static BAR: RefCell<Option<Bar>> = const { RefCell::new(None) };
}

/// The shift that keeps the selected cell (`x`, width) inside a view `width` wide, moving as little
/// as possible from the current one. `content` is the width of all the cells with their padding.
fn scroll_to_show(current: i32, selected: Option<(i32, i32)>, width: i32, content: i32, pad: i32) -> i32 {
    let mut scroll = current;
    if let Some((x, w)) = selected {
        scroll = scroll.min(x - pad).max(x + w + pad - width);
    }
    scroll.clamp(0, (content - width).max(0))
}

fn colorref(rgb: u32) -> u32 {
    ((rgb & 0xFF) << 16) | (rgb & 0xFF00) | ((rgb >> 16) & 0xFF)
}

fn blend(dst: u32, src: u32, alpha: f32) -> u32 {
    let mix = |shift: u32| {
        let (d, s) = (((dst >> shift) & 0xFF) as f32, ((src >> shift) & 0xFF) as f32);
        ((d + (s - d) * alpha).round() as u32) << shift
    };
    mix(16) | mix(8) | mix(0)
}

fn colors(theme: Theme) -> Colors {
    const PERSONALIZE: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
    let dark = match theme {
        Theme::Dark => true,
        Theme::Light => false,
        Theme::Auto => read_user_dword(PERSONALIZE, "AppsUseLightTheme") == Some(0),
    };
    // The registry keeps the accent as 0xAABBGGRR.
    let accent = read_user_dword(r"Software\Microsoft\Windows\DWM", "AccentColor").map_or(0x0067C0, colorref);
    let luminance = 0.299 * ((accent >> 16) & 0xFF) as f32 + 0.587 * ((accent >> 8) & 0xFF) as f32 + 0.114 * (accent & 0xFF) as f32;
    let on_accent = if luminance > 150.0 { 0x000000 } else { 0xFFFFFF };
    if dark {
        Colors {
            background: 0x2C2C2C,
            text: 0xFFFFFF,
            muted: 0xA6A6A6,
            border: 0x4A4A4A,
            accent,
            on_accent,
        }
    } else {
        Colors {
            background: 0xF9F9F9,
            text: 0x1A1A1A,
            muted: 0x5F5F5F,
            border: 0xD6D6D6,
            accent,
            on_accent,
        }
    }
}

impl Bar {
    fn px(&self, value: f32) -> i32 {
        (value * self.scale).round() as i32
    }

    fn ensure_fonts(&mut self) {
        let wanted = (self.scale * 1000.0).round() as u32;
        if self.font_scale == wanted {
            return;
        }
        let face = wide("Segoe UI");
        // SAFETY: GDI objects owned by this struct; the old ones are deleted once replaced.
        unsafe {
            let make = |height: i32| {
                CreateFontW(
                    -height,
                    0,
                    0,
                    0,
                    400,
                    0,
                    0,
                    0,
                    DEFAULT_CHARSET,
                    0,
                    0,
                    CLEARTYPE_QUALITY,
                    0,
                    face.as_ptr(),
                )
            };
            let (font, small) = (make(self.px(20.0)), make(self.px(12.0)));
            SelectObject(self.dc, font);
            for old in [self.font, self.small_font] {
                if old != 0 {
                    DeleteObject(old);
                }
            }
            self.font = font;
            self.small_font = small;
        }
        self.font_scale = wanted;
    }

    /// Places the cells and returns the size of the bar, never wider than `limit`: with more
    /// characters than fit, the bar shows a stretch of them and follows the selection.
    fn layout(&mut self, limit: i32) -> (i32, i32) {
        let (pad, gap, cell) = (self.px(6.0), self.px(2.0), self.px(40.0));
        let mut x = pad;
        self.cells.clear();
        // SAFETY: the DC is ours and the text pointers are valid for the given lengths.
        unsafe {
            SelectObject(self.dc, self.font);
            for c in &self.chars {
                let text: Vec<u16> = c.encode_utf16().collect();
                let mut size = SIZE::default();
                GetTextExtentPoint32W(self.dc, text.as_ptr(), text.len() as i32, &mut size);
                let width = cell.max(size.cx + self.px(18.0));
                self.cells.push((x, width));
                x += width + gap;
            }
        }
        let width = (x - gap + pad).max(cell + 2 * pad);
        let height = cell + 2 * pad + if self.describe { self.px(18.0) } else { 0 };
        self.scroll = 0;
        (width.min(limit.max(cell + 2 * pad)).min(MAX_WIDTH), height)
    }

    /// Creates the bitmap for this size. The stored size only changes if it succeeds, so the
    /// pixel buffer and its dimensions always describe the same bitmap.
    fn ensure_bitmap(&mut self, width: i32, height: i32) -> bool {
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width,
                biHeight: -height,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: 0,
                biSizeImage: 0,
                biXPelsPerMeter: 0,
                biYPelsPerMeter: 0,
                biClrUsed: 0,
                biClrImportant: 0,
            },
            bmiColors: [0],
        };
        // SAFETY: a top-down 32-bit bitmap of width x height; `bits` stays valid while the bitmap lives.
        unsafe {
            let mut bits: *mut std::ffi::c_void = std::ptr::null_mut();
            let bitmap = CreateDIBSection(self.dc, &info, 0, &mut bits, 0, 0);
            if bitmap == 0 || bits.is_null() {
                self.drawable = false;
                return false;
            }
            let previous = SelectObject(self.dc, bitmap);
            if self.bitmap != 0 {
                DeleteObject(self.bitmap);
            } else {
                self.stock_bitmap = previous;
            }
            self.bitmap = bitmap;
            self.bits = bits.cast();
            self.width = width;
            self.height = height;
            self.drawable = true;
        }
        true
    }

    fn fill_round(&mut self, x: i32, y: i32, w: i32, h: i32, radius: f32, color: u32) {
        let (cx, cy) = (x as f32 + w as f32 / 2.0, y as f32 + h as f32 / 2.0);
        let (hw, hh) = (w as f32 / 2.0 - radius, h as f32 / 2.0 - radius);
        // SAFETY: the slice covers exactly the bitmap created in `ensure_bitmap`.
        let pixels = unsafe { std::slice::from_raw_parts_mut(self.bits, (self.width * self.height) as usize) };
        for py in y.max(0)..(y + h).min(self.height) {
            for px in x.max(0)..(x + w).min(self.width) {
                let dx = ((px as f32 + 0.5 - cx).abs() - hw).max(0.0);
                let dy = ((py as f32 + 0.5 - cy).abs() - hh).max(0.0);
                let coverage = (0.5 - ((dx * dx + dy * dy).sqrt() - radius)).clamp(0.0, 1.0);
                if coverage > 0.0 {
                    let i = (py * self.width + px) as usize;
                    pixels[i] = blend(pixels[i], color, coverage);
                }
            }
        }
    }

    fn render(&mut self) {
        if !self.drawable || self.bits.is_null() || self.cells.len() != self.chars.len() {
            return;
        }
        let c = self.colors;
        let (pad, cell) = (self.px(6.0), self.px(40.0));
        let content = self.cells.last().map_or(0, |(x, w)| x + w + pad);
        let selected_cell = self.selected.and_then(|i| self.cells.get(i).copied());
        self.scroll = scroll_to_show(self.scroll, selected_cell, self.width, content, pad);
        let scroll = self.scroll;
        // SAFETY: GDI is flushed before the pixels are touched directly; all handles are ours.
        unsafe {
            GdiFlush();
            let pixels = std::slice::from_raw_parts_mut(self.bits, (self.width * self.height) as usize);
            pixels.fill(c.background);
            if !self.rounded {
                let (w, h) = (self.width as usize, self.height as usize);
                for x in 0..w {
                    pixels[x] = c.border;
                    pixels[(h - 1) * w + x] = c.border;
                }
                for y in 0..h {
                    pixels[y * w] = c.border;
                    pixels[y * w + w - 1] = c.border;
                }
            }
        }
        if let Some((x, w)) = selected_cell {
            self.fill_round(x - scroll, pad, w, cell, self.scale * 5.0, c.accent);
        }
        // SAFETY: text drawn into our own DC with NUL-free buffers and explicit lengths.
        unsafe {
            SetBkMode(self.dc, TRANSPARENT);
            SelectObject(self.dc, self.font);
            for (i, ch) in self.chars.iter().enumerate() {
                let (x, w) = (self.cells[i].0 - scroll, self.cells[i].1);
                if x + w <= 0 || x >= self.width {
                    continue;
                }
                let text: Vec<u16> = ch.encode_utf16().collect();
                let mut rect = RECT {
                    left: x,
                    top: pad,
                    right: x + w,
                    bottom: pad + cell,
                };
                SetTextColor(self.dc, colorref(if self.selected == Some(i) { c.on_accent } else { c.text }));
                DrawTextW(
                    self.dc,
                    text.as_ptr(),
                    text.len() as i32,
                    &mut rect,
                    DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                );
            }
            if let (true, Some(ch)) = (self.describe, self.selected.and_then(|i| self.chars.get(i))) {
                let text: Vec<u16> = describe(ch).encode_utf16().collect();
                let mut rect = RECT {
                    left: 0,
                    top: pad + cell,
                    right: self.width,
                    bottom: self.height - pad / 2,
                };
                SelectObject(self.dc, self.small_font);
                SetTextColor(self.dc, colorref(c.muted));
                DrawTextW(
                    self.dc,
                    text.as_ptr(),
                    text.len() as i32,
                    &mut rect,
                    DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX | DT_NOCLIP,
                );
            }
            GdiFlush();
        }
    }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: usize, lparam: isize) -> isize {
    match msg {
        WM_PAINT => {
            // SAFETY: standard paint cycle; the bitmap copy happens only if the state is free.
            unsafe {
                let mut paint: PAINTSTRUCT = std::mem::zeroed();
                let hdc = BeginPaint(hwnd, &mut paint);
                BAR.with(|cell| {
                    if let Ok(guard) = cell.try_borrow() {
                        if let Some(bar) = guard.as_ref() {
                            BitBlt(hdc, 0, 0, bar.width, bar.height, bar.dc, 0, 0, SRCCOPY);
                        }
                    }
                });
                EndPaint(hwnd, &paint);
            }
            0
        }
        WM_ERASEBKGND => 1,
        WM_MOUSEACTIVATE => MA_NOACTIVATE,
        // SAFETY: default handling for everything else.
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

/// The normal arrow of the system; it is shared and never freed.
fn arrow() -> HANDLE {
    const IDC_ARROW: usize = 32512;
    // SAFETY: a cursor of the system, named by its number as documented.
    unsafe { LoadCursorW(0, IDC_ARROW as *const u16) }
}

/// The bar window shows the normal arrow under the mouse (self-test).
pub fn has_arrow() -> bool {
    const GCLP_HCURSOR: i32 = -12;
    // SAFETY: plain query on our own window.
    handle().is_some_and(|hwnd| arrow() != 0 && unsafe { GetClassLongPtrW(hwnd, GCLP_HCURSOR) } == arrow() as usize)
}

pub fn create() -> bool {
    let rounded = windows_11();
    let class = wide(CLASS);
    // SAFETY: class and window creation with valid, NUL-terminated names.
    unsafe {
        let instance = GetModuleHandleW(std::ptr::null());
        let info = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: if rounded { 0 } else { CS_DROPSHADOW },
            lpfnWndProc: Some(wndproc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: instance,
            hIcon: 0,
            // Without a cursor of its own Windows leaves the one of a program that is starting: the busy one.
            hCursor: arrow(),
            hbrBackground: 0,
            lpszMenuName: std::ptr::null(),
            lpszClassName: class.as_ptr(),
            hIconSm: 0,
        };
        RegisterClassExW(&info);
        let hwnd = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            class.as_ptr(),
            std::ptr::null(),
            WS_POPUP,
            0,
            0,
            10,
            10,
            0,
            0,
            instance,
            std::ptr::null(),
        );
        if hwnd == 0 {
            return false;
        }
        if rounded {
            let round: u32 = 2;
            DwmSetWindowAttribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE, (&round as *const u32).cast(), 4);
        }
        let bar = Bar {
            hwnd,
            rounded,
            dc: CreateCompatibleDC(0),
            bitmap: 0,
            stock_bitmap: 0,
            bits: std::ptr::null_mut(),
            width: 0,
            height: 0,
            font: 0,
            small_font: 0,
            font_scale: 0,
            scale: 1.0,
            chars: Vec::new(),
            cells: Vec::new(),
            scroll: 0,
            selected: None,
            describe: false,
            colors: colors(Theme::Auto),
            drawable: false,
            look: None,
            avoid: None,
        };
        BAR.with(|cell| *cell.borrow_mut() = Some(bar));
    }
    true
}

/// Work area, whole area and DPI of a monitor.
fn monitor_metrics(monitor: HANDLE) -> (RECT, RECT, u32) {
    // SAFETY: the struct carries its size and is zero-initialised first.
    unsafe {
        let mut info: MONITORINFO = std::mem::zeroed();
        info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        GetMonitorInfoW(monitor, &mut info);
        let (mut dpi_x, mut dpi_y) = (96u32, 96u32);
        if GetDpiForMonitor(monitor, 0, &mut dpi_x, &mut dpi_y) != 0 {
            dpi_x = 96;
        }
        (info.rcWork, info.rcMonitor, dpi_x.clamp(48, 960))
    }
}

/// Work area and DPI of the monitor where the user is typing.
fn active_monitor() -> (RECT, u32) {
    // SAFETY: the struct carries its size and is zero-initialised first.
    unsafe {
        let mut gui: GUITHREADINFO = std::mem::zeroed();
        gui.cbSize = std::mem::size_of::<GUITHREADINFO>() as u32;
        GetGUIThreadInfo(0, &mut gui);
        let window = if gui.hwndActive != 0 {
            gui.hwndActive
        } else {
            GetForegroundWindow()
        };
        let (work, _, dpi) = monitor_metrics(MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST));
        (work, dpi)
    }
}

fn to_rect(r: RECT) -> Rect {
    Rect {
        left: r.left,
        top: r.top,
        right: r.right,
        bottom: r.bottom,
    }
}

/// The monitor of a caret, if the caret can be believed: (work area, DPI).
fn caret_monitor(caret: Rect) -> Option<(RECT, u32)> {
    let around = RECT {
        left: caret.left,
        top: caret.top,
        right: caret.right,
        bottom: caret.bottom,
    };
    // SAFETY: a valid rectangle of ours.
    let monitor = unsafe { MonitorFromRect(&around, MONITOR_DEFAULTTONEAREST) };
    let (work, whole, dpi) = monitor_metrics(monitor);
    place::usable(caret, to_rect(whole)).then_some((work, dpi))
}

/// What stands for the caret when a program only says where its text field is.
pub fn field_as_caret(field: Rect) -> Option<Rect> {
    let (_, whole, _) = monitor_metrics(unsafe {
        // SAFETY: a valid rectangle of ours.
        MonitorFromRect(
            &RECT {
                left: field.left,
                top: field.top,
                right: field.right,
                bottom: field.bottom,
            },
            MONITOR_DEFAULTTONEAREST,
        )
    });
    place::field_as_caret(field, to_rect(whole))
}

/// The caret is one the bar can be placed next to.
pub fn believable(caret: Rect) -> bool {
    caret_monitor(caret).is_some()
}

/// Moves the bar on screen next to a caret that was found after the bar was shown.
pub fn move_to_caret(caret: Rect) {
    let again = BAR.with(|cell| {
        let guard = cell.try_borrow().ok()?;
        let bar = guard.as_ref()?;
        // SAFETY: plain query on our own window.
        let visible = unsafe { IsWindowVisible(bar.hwnd) != 0 };
        let look = bar.look.filter(|_| visible)?;
        Some((bar.chars.clone(), bar.selected, look, bar.avoid))
    });
    if let Some((chars, selected, look, avoid)) = again {
        show(chars, selected, look, Some(caret), avoid);
    }
}

/// Shows the bar. With a caret that can be believed it goes next to it, on the caret's monitor;
/// otherwise at the fixed position of the configuration.
///
/// `avoid` is the window of the Start menu or of its search panel when the user is typing there:
/// Windows draws them above everything, so the bar keeps out of their way.
pub fn show(chars: Vec<String>, selected: Option<usize>, look: Look, caret: Option<Rect>, avoid: Option<Rect>) {
    let anchored = caret.and_then(|caret| caret_monitor(caret).map(|monitor| (caret, monitor)));
    let (work, dpi) = anchored.map_or_else(active_monitor, |(_, monitor)| monitor);
    let caret = anchored.map(|(caret, _)| caret);
    let placed = BAR.with(|cell| {
        let mut guard = cell.try_borrow_mut().ok()?;
        let bar = guard.as_mut()?;
        bar.look = Some(look);
        bar.avoid = avoid;
        let monitor_scale = dpi as f32 / 96.0;
        bar.scale = monitor_scale * look.size.factor();
        bar.chars = chars;
        bar.selected = selected;
        bar.describe = look.describe;
        bar.colors = colors(look.theme);
        bar.ensure_fonts();
        // The distance to the edge of the screen does not change with the size of the bar.
        let margin = (24.0 * monitor_scale).round() as i32;
        let (width, height) = bar.layout(work.right - work.left - 2 * margin);
        if !bar.ensure_bitmap(width, height) {
            return None;
        }
        bar.render();

        let (w, h) = (bar.width, bar.height);
        let (left, center, right) = (
            work.left + margin,
            work.left + (work.right - work.left - w) / 2,
            work.right - margin - w,
        );
        let (top, middle, bottom) = (
            work.top + margin,
            work.top + (work.bottom - work.top - h) / 2,
            work.bottom - margin - h,
        );
        let (x, y) = match look.position {
            Position::TopLeft => (left, top),
            Position::TopCenter => (center, top),
            Position::TopRight => (right, top),
            Position::Left => (left, middle),
            Position::Center => (center, middle),
            Position::Right => (right, middle),
            Position::BottomLeft => (left, bottom),
            Position::BottomCenter => (center, bottom),
            Position::BottomRight => (right, bottom),
        };
        let (x, y) = match caret {
            Some(caret) => place::at_caret(caret, (w, h), to_rect(work), bar.px(6.0)),
            None => (x, y),
        };
        let (x, y) = match avoid {
            Some(panel) => place::clear_of((x, y), (w, h), panel, caret, to_rect(work), bar.px(8.0)),
            None => (x, y),
        };
        Some((
            bar.hwnd,
            x.max(work.left),
            y.max(work.top),
            w,
            h,
            bar.rounded,
            colorref(bar.colors.border),
        ))
    });
    if let Some((hwnd, x, y, w, h, rounded, border)) = placed {
        // SAFETY: our own window; the state is no longer borrowed, so re-entrant messages are fine.
        unsafe {
            if rounded {
                DwmSetWindowAttribute(hwnd, DWMWA_BORDER_COLOR, (&border as *const u32).cast(), 4);
            }
            SetWindowPos(hwnd, HWND_TOPMOST, x, y, w, h, SWP_NOACTIVATE | SWP_SHOWWINDOW);
            InvalidateRect(hwnd, std::ptr::null(), 0);
        }
    }
}

pub fn select(index: usize) {
    let hwnd = BAR.with(|cell| {
        let mut guard = cell.try_borrow_mut().ok()?;
        let bar = guard.as_mut()?;
        if !bar.drawable {
            return None;
        }
        bar.selected = Some(index);
        bar.render();
        Some(bar.hwnd)
    });
    if let Some(hwnd) = hwnd {
        // SAFETY: our own window.
        unsafe { InvalidateRect(hwnd, std::ptr::null(), 0) };
    }
}

fn handle() -> Option<HWND> {
    BAR.with(|cell| cell.try_borrow().ok().and_then(|g| g.as_ref().map(|b| b.hwnd)))
}

pub fn hide() {
    if let Some(hwnd) = handle() {
        // SAFETY: our own window.
        unsafe { ShowWindow(hwnd, SW_HIDE) };
    }
}

/// The rectangle of a window on screen.
pub fn window_rect(hwnd: HWND) -> Option<Rect> {
    let mut rect = RECT::default();
    // SAFETY: a rectangle of ours; a window that is gone makes the call fail.
    (unsafe { GetWindowRect(hwnd, &mut rect) } != 0).then(|| to_rect(rect))
}

/// Where the bar is on screen, for the self-test.
pub fn rect() -> Option<Rect> {
    let hwnd = handle()?;
    let mut rect = RECT::default();
    // SAFETY: our own window and a rectangle of ours.
    (unsafe { GetWindowRect(hwnd, &mut rect) } != 0).then(|| to_rect(rect))
}

pub fn visible() -> bool {
    // SAFETY: our own window.
    handle().is_some_and(|hwnd| unsafe { IsWindowVisible(hwnd) != 0 })
}

#[cfg(test)]
mod tests {
    use super::scroll_to_show;

    #[test]
    fn a_bar_that_fits_never_scrolls() {
        assert_eq!(scroll_to_show(0, Some((300, 40)), 400, 400, 6), 0);
        assert_eq!(scroll_to_show(50, None, 400, 380, 6), 0);
    }

    #[test]
    fn a_wide_bar_follows_the_selection_and_stops_at_its_ends() {
        // 1000 px of cells seen through a 400 px bar.
        assert_eq!(scroll_to_show(0, Some((6, 40)), 400, 1000, 6), 0, "first cell: no shift");
        assert_eq!(
            scroll_to_show(0, Some((500, 40)), 400, 1000, 6),
            146,
            "shifted just enough to show it whole"
        );
        assert_eq!(
            scroll_to_show(146, Some((300, 40)), 400, 1000, 6),
            146,
            "already visible: stays put"
        );
        assert_eq!(scroll_to_show(146, Some((100, 40)), 400, 1000, 6), 94, "back to the left");
        assert_eq!(
            scroll_to_show(0, Some((954, 40)), 400, 1000, 6),
            600,
            "last cell: the end of the content"
        );
    }
}
