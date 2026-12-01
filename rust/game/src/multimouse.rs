//! Più mouse (o trackpad e mouse) letti uno per uno, per MOUSE SPINNER 2P: ogni giocatore ha il suo.
//!
//! Il sistema somma i movimenti di tutti i dispositivi in un cursore solo; qui invece si sa da
//! quale arriva ogni movimento.
//! - Windows: Raw Input. miniquad registra già il mouse con Raw Input per la finestra del gioco;
//!   qui ci si mette davanti alla sua procedura della finestra (subclassing) e da ogni WM_INPUT si
//!   legge il dispositivo (`hDevice`), lo spostamento verticale e i pulsanti, poi il messaggio va
//!   a miniquad come sempre.
//! - Linux: i dispositivi di `/dev/input/event*` con un gestore `mouse` (da
//!   `/proc/bus/input/devices`), uno per thread. Serve il permesso di leggerli (gruppo `input`).
//!   I trackpad danno posizioni assolute: conta lo spostamento del dito appoggiato.
//! - Browser: non si può (il browser fonde i mouse): `available` è falso.
//!
//! `take` restituisce, per ogni dispositivo visto, lo spostamento verticale dall'ultima chiamata
//! in pixel (positivo in giù) e i pulsanti premuti e tenuti.

#[cfg(any(all(windows, target_pointer_width = "64"), target_os = "linux"))]
use std::sync::Mutex;

/// Un dispositivo dall'ultima chiamata a `take`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Report {
    pub id: u64,
    pub dy: f32,
    /// appena premuti: sinistro, destro, centrale
    pub pressed: [bool; 3],
    /// sinistro tenuto giù adesso
    pub left_down: bool,
    /// la rotella (o lo scorrimento a due dita del trackpad) si è mossa
    pub wheel: bool,
}

#[cfg(any(all(windows, target_pointer_width = "64"), target_os = "linux"))]
static REPORTS: Mutex<Vec<Report>> = Mutex::new(Vec::new());

/// Il dispositivo `id` si è mosso di `dy` pixel; `button` (0-2) premuto (true) o rilasciato;
/// `wheel` la rotella si è mossa.
#[cfg(any(all(windows, target_pointer_width = "64"), target_os = "linux"))]
fn record(id: u64, dy: f32, button: Option<(usize, bool)>, wheel: bool) {
    let Ok(mut all) = REPORTS.lock() else { return };
    let i = match all.iter().position(|r| r.id == id) {
        Some(i) => i,
        None => {
            all.push(Report { id, ..Default::default() });
            all.len() - 1
        }
    };
    let r = &mut all[i];
    r.dy += dy;
    r.wheel |= wheel;
    if let Some((b, down)) = button {
        if down {
            r.pressed[b] = true;
        }
        if b == 0 {
            r.left_down = down;
        }
    }
}

/// I dispositivi visti finora, con quello che hanno fatto dall'ultima chiamata (dopo, spostamenti
/// e pressioni si azzerano; resta lo stato del sinistro tenuto giù).
pub fn take() -> Vec<Report> {
    #[cfg(any(all(windows, target_pointer_width = "64"), target_os = "linux"))]
    {
        let Ok(mut all) = REPORTS.lock() else { return Vec::new() };
        let out = all.clone();
        for r in all.iter_mut() {
            r.dy = 0.0;
            r.pressed = [false; 3];
            r.wheel = false;
        }
        out
    }
    #[cfg(not(any(all(windows, target_pointer_width = "64"), target_os = "linux")))]
    Vec::new()
}

/// Su questa piattaforma i mouse si possono leggere uno per uno.
pub const fn available() -> bool {
    cfg!(any(all(windows, target_pointer_width = "64"), target_os = "linux"))
}

/// Comincia a leggere i mouse (la prima volta; le altre non fa niente).
pub fn start() {
    #[cfg(any(all(windows, target_pointer_width = "64"), target_os = "linux"))]
    {
        use std::sync::Once;
        static STARTED: Once = Once::new();
        STARTED.call_once(sys::start);
    }
}

#[cfg(all(windows, target_pointer_width = "64"))]
mod sys {
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicIsize, Ordering};

    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
    use windows_sys::Win32::System::Threading::GetCurrentThreadId;
    use windows_sys::Win32::UI::Input::{GetRawInputData, HRAWINPUT, RID_INPUT};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CallWindowProcW, EnumThreadWindows, GWLP_WNDPROC, GetClassNameW, GetSystemMetrics, SM_CYSCREEN,
        SetWindowLongPtrW, WM_INPUT, WNDPROC,
    };

    /// la procedura della finestra di miniquad, a cui passa ogni messaggio
    static OLD_PROC: AtomicIsize = AtomicIsize::new(0);
    /// ultima y assoluta (0-65535) dei dispositivi che danno posizioni assolute: (id, y)
    static LAST_ABS: Mutex<Vec<(u64, i32)>> = Mutex::new(Vec::new());

    // RAWINPUT a 64 bit: intestazione di 24 byte (tipo, dimensione, dispositivo, wParam), poi
    // RAWMOUSE: usFlags (+0), usButtonFlags (+4), lLastX (+12), lLastY (+16)
    const HEADER: usize = 24;
    const RIM_TYPEMOUSE: u32 = 0;
    const MOUSE_MOVE_ABSOLUTE: u16 = 1;
    /// RI_MOUSE_*: premuto e rilasciato per sinistro, destro e centrale, e la rotella verticale
    const BUTTONS: [(u16, u16); 3] = [(0x0001, 0x0002), (0x0004, 0x0008), (0x0010, 0x0020)];
    const RI_MOUSE_WHEEL: u16 = 0x0400;

    pub fn start() {
        // la finestra di miniquad è di questo thread (quello del gioco), classe MINIQUADAPP
        unsafe extern "system" fn found(hwnd: HWND, out: LPARAM) -> i32 {
            let mut name = [0u16; 32];
            let n = unsafe { GetClassNameW(hwnd, name.as_mut_ptr(), name.len() as i32) };
            if String::from_utf16_lossy(&name[..n.max(0) as usize]) == "MINIQUADAPP" {
                unsafe { *(out as *mut HWND) = hwnd };
                return 0;
            }
            1
        }
        let mut hwnd: HWND = std::ptr::null_mut();
        unsafe {
            EnumThreadWindows(GetCurrentThreadId(), Some(found), &mut hwnd as *mut HWND as LPARAM);
            if hwnd.is_null() {
                eprintln!("Mouse separati non disponibili: finestra del gioco non trovata");
                return;
            }
            let old = SetWindowLongPtrW(hwnd, GWLP_WNDPROC, proc as *const () as isize);
            OLD_PROC.store(old, Ordering::SeqCst);
        }
    }

    unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        if msg == WM_INPUT {
            read(lparam as HRAWINPUT);
        }
        let old: WNDPROC = unsafe { std::mem::transmute(OLD_PROC.load(Ordering::SeqCst)) };
        unsafe { CallWindowProcW(old, hwnd, msg, wparam, lparam) }
    }

    /// Il dispositivo, lo spostamento verticale e i pulsanti di un WM_INPUT del mouse.
    fn read(handle: HRAWINPUT) {
        let mut buf = [0u8; 64];
        let mut size = buf.len() as u32;
        let got = unsafe { GetRawInputData(handle, RID_INPUT, buf.as_mut_ptr().cast(), &mut size, 24) };
        if got == u32::MAX || (got as usize) < HEADER + 20 {
            return;
        }
        let u16_at = |o: usize| u16::from_le_bytes([buf[o], buf[o + 1]]);
        let i32_at = |o: usize| i32::from_le_bytes([buf[o], buf[o + 1], buf[o + 2], buf[o + 3]]);
        if u32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]]) != RIM_TYPEMOUSE {
            return;
        }
        let id = u64::from_le_bytes(buf[8..16].try_into().unwrap_or_default());
        let flags = u16_at(HEADER);
        let y = i32_at(HEADER + 16);
        let dy = if flags & MOUSE_MOVE_ABSOLUTE != 0 {
            // posizione normalizzata 0-65535 sullo schermo: lo spostamento dalla precedente
            let screen = unsafe { GetSystemMetrics(SM_CYSCREEN) }.max(1) as f32;
            let Ok(mut all) = LAST_ABS.lock() else { return };
            match all.iter_mut().find(|(d, _)| *d == id) {
                Some((_, last)) => {
                    let d = (y - *last) as f32 * screen / 65535.0;
                    *last = y;
                    d
                }
                None => {
                    all.push((id, y));
                    0.0
                }
            }
        } else {
            y as f32
        };
        let buttons = u16_at(HEADER + 4);
        // PADDWS_MICE_LOG=1: ogni pulsante con il suo dispositivo (per capire chi manda cosa)
        if std::env::var_os("PADDWS_MICE_LOG").is_some() && (buttons != 0 || y != 0) {
            println!("mouse {id:#x}: dy {y}, pulsanti {buttons:#06x}, flag {flags:#06x}");
        }
        if dy != 0.0 || buttons & RI_MOUSE_WHEEL != 0 {
            super::record(id, dy, None, buttons & RI_MOUSE_WHEEL != 0);
        }
        for (b, (down, up)) in BUTTONS.into_iter().enumerate() {
            if buttons & down != 0 {
                super::record(id, 0.0, Some((b, true)), false);
            }
            if buttons & up != 0 {
                super::record(id, 0.0, Some((b, false)), false);
            }
        }
    }
}

#[cfg(target_os = "linux")]
mod sys {
    use std::fs::{self, File};
    use std::io::Read;
    use std::os::fd::AsRawFd;

    // eventi del kernel (linux/input-event-codes.h)
    const EV_KEY: u16 = 1;
    const EV_REL: u16 = 2;
    const EV_ABS: u16 = 3;
    const REL_Y: u16 = 1;
    const REL_WHEEL: u16 = 8;
    const ABS_Y: u16 = 1;
    const BTN_LEFT: u16 = 0x110;
    const BTN_RIGHT: u16 = 0x111;
    const BTN_MIDDLE: u16 = 0x112;
    const BTN_TOUCH: u16 = 0x14a;
    /// pixel di "mouse" per tutta l'altezza di un trackpad
    const PAD_PIXELS: f32 = 500.0;

    pub fn start() {
        let Ok(list) = fs::read_to_string("/proc/bus/input/devices") else {
            return;
        };
        // un blocco per dispositivo; "H: Handlers=mouse0 event5"
        for block in list.split("\n\n") {
            let Some(handlers) = block.lines().find_map(|l| l.strip_prefix("H: Handlers=")) else {
                continue;
            };
            let words: Vec<&str> = handlers.split_whitespace().collect();
            if !words.iter().any(|w| w.starts_with("mouse")) {
                continue;
            }
            let Some(n) = words.iter().find_map(|w| w.strip_prefix("event")?.parse::<u64>().ok()) else {
                continue;
            };
            match File::open(format!("/dev/input/event{n}")) {
                Ok(file) => {
                    std::thread::spawn(move || read(n, file));
                }
                Err(err) => eprintln!("Mouse separati: /dev/input/event{n} non leggibile ({err}; serve il gruppo input)"),
            }
        }
    }

    /// Altezza dell'asse ABS_Y del trackpad (EVIOCGABS), se ce l'ha.
    fn abs_range(file: &File) -> Option<i32> {
        let mut info = [0i32; 6]; // value, minimum, maximum, fuzz, flat, resolution
        // _IOR('E', 0x40 + ABS_Y, struct input_absinfo)
        let req = (2u32 << 30) | ((std::mem::size_of_val(&info) as u32) << 16) | (0x45 << 8) | (0x40 + ABS_Y as u32);
        let ok = unsafe { libc::ioctl(file.as_raw_fd(), req as _, info.as_mut_ptr()) } == 0;
        (ok && info[2] > info[1]).then_some(info[2] - info[1])
    }

    /// Legge il dispositivo `n` fino all'errore (scollegato).
    fn read(n: u64, mut file: File) {
        let range = abs_range(&file);
        // struct input_event: timeval (due long), type u16, code u16, value i32
        let long = std::mem::size_of::<libc::c_long>();
        let size = 2 * long + 8;
        let mut buf = vec![0u8; size * 64];
        let mut touching = false;
        let mut last_y: Option<i32> = None;
        loop {
            let Ok(got) = file.read(&mut buf) else { return };
            if got == 0 {
                return;
            }
            for ev in buf[..got].chunks_exact(size) {
                let kind = u16::from_ne_bytes([ev[2 * long], ev[2 * long + 1]]);
                let code = u16::from_ne_bytes([ev[2 * long + 2], ev[2 * long + 3]]);
                let value = i32::from_ne_bytes(ev[2 * long + 4..2 * long + 8].try_into().unwrap_or_default());
                match (kind, code) {
                    (EV_REL, REL_Y) => super::record(n, value as f32, None, false),
                    (EV_REL, REL_WHEEL) => super::record(n, 0.0, None, true),
                    (EV_KEY, BTN_LEFT | BTN_RIGHT | BTN_MIDDLE) => {
                        let b = (code - BTN_LEFT) as usize;
                        match value {
                            1 => super::record(n, 0.0, Some((b, true)), false),
                            0 => super::record(n, 0.0, Some((b, false)), false),
                            _ => {} // ripetizione
                        }
                    }
                    (EV_KEY, BTN_TOUCH) => {
                        touching = value != 0;
                        last_y = None;
                    }
                    (EV_ABS, ABS_Y) if touching => {
                        if let (Some(last), Some(range)) = (last_y, range) {
                            super::record(n, (value - last) as f32 * PAD_PIXELS / range as f32, None, false);
                        }
                        last_y = Some(value);
                    }
                    _ => {}
                }
            }
        }
    }
}
