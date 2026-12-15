//! Simge önbelleği. Simgeler arka plan iş parçacıklarında yüklenir (arayüz asla beklemez);
//! hazır olunca hedef pencereye WM_APP_ICONS gönderilir.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::ffi::c_void;
use std::rc::Rc;
use std::sync::atomic::{AtomicIsize, Ordering};
use std::sync::{mpsc, Mutex, OnceLock};

use windows::core::Interface;
use windows::Win32::Foundation::{HWND, LPARAM, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};

use super::shell::shell_item;
use crate::desktop;

pub const WM_APP_ICONS: u32 = WM_APP + 30;

/// Önceden çarpılmış BGRA piksel verisi
pub struct Icon {
    pub w: u32,
    pub h: u32,
    pub data: Vec<u8>,
    pub stamp: u64,
}

struct Raw {
    w: u32,
    h: u32,
    data: Vec<u8>,
}

type Key = (String, u32);

static TARGET: AtomicIsize = AtomicIsize::new(0);
static QUEUE: OnceLock<Mutex<mpsc::Sender<Key>>> = OnceLock::new();
static DONE: Mutex<Vec<(Key, Option<Raw>)>> = Mutex::new(Vec::new());

thread_local! {
    static CACHE: RefCell<HashMap<Key, Option<Rc<Icon>>>> = RefCell::new(HashMap::new());
    static PENDING: RefCell<HashSet<Key>> = RefCell::new(HashSet::new());
    static STAMP: std::cell::Cell<u64> = const { std::cell::Cell::new(1) };
}

fn next_stamp() -> u64 {
    STAMP.with(|s| {
        let v = s.get();
        s.set(v + 1);
        v
    })
}

/// İki yükleyici iş parçacığı başlatır. `notify`: hazır simgeler için bildirim penceresi.
pub fn init(notify: HWND) {
    TARGET.store(notify.0 as isize, Ordering::Relaxed);
    let (tx, rx) = mpsc::channel::<Key>();
    let _ = QUEUE.set(Mutex::new(tx));
    let rx = std::sync::Arc::new(Mutex::new(rx));
    for _ in 0..2 {
        let rx = rx.clone();
        std::thread::spawn(move || {
            unsafe {
                let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            }
            loop {
                let key = match rx.lock().unwrap().recv() {
                    Ok(k) => k,
                    Err(_) => return,
                };
                let t = std::time::Instant::now();
                let raw = load(&key.0, key.1);
                let ms = t.elapsed().as_millis();
                if ms > 400 {
                    crate::util::log(&format!("yavaş simge ({ms} ms): {}", key.0));
                }
                DONE.lock().unwrap().push((key, raw));
                let h = HWND(TARGET.load(Ordering::Relaxed) as *mut _);
                unsafe {
                    let _ = PostMessageW(Some(h), WM_APP_ICONS, WPARAM(0), LPARAM(0));
                }
            }
        });
    }
}

/// Yüklenen simgeleri önbelleğe alır. Yeni simge geldiyse true.
pub fn drain() -> bool {
    let done: Vec<(Key, Option<Raw>)> = std::mem::take(&mut *DONE.lock().unwrap());
    if done.is_empty() {
        return false;
    }
    CACHE.with(|c| {
        let mut c = c.borrow_mut();
        for (k, raw) in done {
            PENDING.with(|p| p.borrow_mut().remove(&k));
            let icon = raw.map(|r| Rc::new(Icon { w: r.w, h: r.h, data: r.data, stamp: next_stamp() }));
            c.insert(k, icon);
        }
    });
    true
}

pub fn invalidate(path: Option<&str>) {
    CACHE.with(|c| match path {
        Some(p) => c.borrow_mut().retain(|k, _| k.0 != p),
        None => c.borrow_mut().clear(),
    });
}

/// Önbellekte varsa simgeyi döndürür; yoksa yüklemeyi sıraya koyar ve None döner.
pub fn get(path: &str, px: u32) -> Option<Rc<Icon>> {
    let key = (path.to_string(), px);
    if let Some(v) = CACHE.with(|c| c.borrow().get(&key).cloned()) {
        return v; // None = yüklenemedi, tekrar deneme
    }
    let queued = PENDING.with(|p| !p.borrow_mut().insert(key.clone()));
    if !queued {
        if let Some(q) = QUEUE.get() {
            let _ = q.lock().unwrap().send(key);
        }
    }
    None
}

/// Bulutta duran (indirilmemiş) dosya mı? Bunlarda küçük resim istemek indirmeyi tetikler.
fn cloud_only(path: &str) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if let Ok(m) = std::fs::symlink_metadata(path) {
            // OFFLINE | RECALL_ON_OPEN | RECALL_ON_DATA_ACCESS
            return m.file_attributes() & (0x1000 | 0x40000 | 0x400000) != 0;
        }
    }
    let _ = path;
    false
}

fn load(path: &str, px: u32) -> Option<Raw> {
    unsafe {
        let item = shell_item(path)?;
        let factory: IShellItemImageFactory = item.cast().ok()?;
        let size = SIZE { cx: px as i32, cy: px as i32 };
        let want_thumb = desktop::kind_of(path) == "image" && !cloud_only(path);
        let hbm = if want_thumb {
            factory
                .GetImage(size, SIIGBF_BIGGERSIZEOK | SIIGBF_THUMBNAILONLY)
                .or_else(|_| factory.GetImage(size, SIIGBF_BIGGERSIZEOK | SIIGBF_ICONONLY))
                .ok()?
        } else {
            factory.GetImage(size, SIIGBF_BIGGERSIZEOK | SIIGBF_ICONONLY).ok()?
        };
        let r = hbitmap_pixels(hbm);
        let _ = DeleteObject(hbm.into());
        r
    }
}

unsafe fn hbitmap_pixels(hbm: HBITMAP) -> Option<Raw> {
    unsafe {
        let mut bm = BITMAP::default();
        if GetObjectW(hbm.into(), std::mem::size_of::<BITMAP>() as i32, Some(&mut bm as *mut BITMAP as *mut c_void)) == 0 {
            return None;
        }
        let (w, h) = (bm.bmWidth.max(1) as u32, bm.bmHeight.unsigned_abs().max(1));
        let mut bi = BITMAPINFO::default();
        bi.bmiHeader = BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w as i32,
            biHeight: -(h as i32),
            biPlanes: 1,
            biBitCount: 32,
            ..Default::default()
        };
        let mut data = vec![0u8; (w * h * 4) as usize];
        let dc = GetDC(None);
        let n = GetDIBits(dc, hbm, 0, h, Some(data.as_mut_ptr() as *mut c_void), &mut bi, DIB_RGB_COLORS);
        ReleaseDC(None, dc);
        if n == 0 {
            return None;
        }
        if data.chunks_exact(4).all(|p| p[3] == 0) {
            for p in data.chunks_exact_mut(4) {
                p[3] = 255;
            }
        }
        Some(Raw { w, h, data })
    }
}

/// Ton ve bukalemun efekti uygulanmış kopya.
pub fn with_effects(icon: &Icon, tint: Option<(u8, u8, u8)>, strength: f32, chameleon: bool) -> Icon {
    let mut data = icon.data.clone();
    for p in data.chunks_exact_mut(4) {
        let a = p[3] as f32;
        let (mut b, mut g, mut r) = (p[0] as f32, p[1] as f32, p[2] as f32);
        if chameleon {
            let gray = 0.3 * r + 0.59 * g + 0.11 * b;
            r = r * 0.45 + gray * 0.55;
            g = g * 0.45 + gray * 0.55;
            b = b * 0.45 + gray * 0.55;
        }
        if let Some((tr, tg, tb)) = tint {
            let k = strength;
            r = r * (1.0 - k) + tr as f32 * (a / 255.0) * k;
            g = g * (1.0 - k) + tg as f32 * (a / 255.0) * k;
            b = b * (1.0 - k) + tb as f32 * (a / 255.0) * k;
        }
        let m = if chameleon { 0.72 } else { 1.0 };
        p[0] = (b * m).min(255.0) as u8;
        p[1] = (g * m).min(255.0) as u8;
        p[2] = (r * m).min(255.0) as u8;
        p[3] = (a * m) as u8;
    }
    Icon { w: icon.w, h: icon.h, data, stamp: next_stamp() }
}
