//! Cose da programma installato: una copia sola aperta, avvio insieme al PC.
#[cfg(windows)]
mod w {
    use windows::core::{w, HSTRING, PCWSTR};
    use windows::Win32::Foundation::*;
    use windows::Win32::System::{Registry::*, Threading::CreateMutexW};
    use windows::Win32::UI::WindowsAndMessaging::*;
    const RUN: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
    /// Qui Gestione attivita' segna le app di avvio accese (2) e spente (3).
    const OK: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run");
    const NAME: PCWSTR = w!("Nexsfly");

    /// Falso se l'app e' gia' aperta: in quel caso porta davanti la sua finestra.
    pub fn only_one() -> bool {
        unsafe {
            let m = CreateMutexW(None, false, w!("Local\\Nexsfly.Unica"));
            if m.is_ok() && GetLastError() == ERROR_ALREADY_EXISTS {
                if let Ok(h) = FindWindowW(None, NAME) {
                    if IsIconic(h).as_bool() {
                        let _ = ShowWindow(h, SW_RESTORE);
                    }
                    let _ = SetForegroundWindow(h);
                }
                return false;
            }
            std::mem::forget(m); // resta preso finche' l'app vive
        }
        true
    }
    /// Restituisce a Windows i pezzi di memoria liberati. Da ridotta a icona lascia andare anche il resto: torna da solo quando serve.
    pub fn trim(away: bool) {
        use windows::Win32::System::{Memory::*, Threading::{GetCurrentProcess, SetProcessWorkingSetSize}};
        #[repr(C)]
        struct Info { v: u32, f: u32 }
        unsafe {
            let i = Info { v: 1, f: 0 };
            let _ = HeapSetInformation(None, HeapOptimizeResources, Some(&i as *const _ as _), std::mem::size_of::<Info>());
            if away { let _ = SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX); }
        }
    }
    /// Secondi da aggiungere all'ora universale per avere quella dell'orologio.
    pub fn zone() -> i32 {
        use windows::Win32::System::SystemInformation::{GetLocalTime, GetSystemTime};
        let (l, u) = unsafe { (GetLocalTime(), GetSystemTime()) };
        let m = |t: &SYSTEMTIME| crate::stats::days(t.wYear as i64, t.wMonth as i64, t.wDay as i64) * 1440 + t.wHour as i64 * 60 + t.wMinute as i64;
        // i due orologi si leggono a un istante di distanza: si arrotonda al quarto d'ora
        (((m(&l) - m(&u)) as f64 / 15.0).round() * 900.0) as i32
    }
    /// Lo spazio libero dello schermo in cui cade questo punto, senza la barra di Windows: sinistra, alto, destra, basso.
    pub fn work(x: i32, y: i32) -> Option<[i32; 4]> {
        use windows::Win32::{Foundation::POINT, Graphics::Gdi::{GetMonitorInfoW, MonitorFromPoint, MONITORINFO, MONITOR_DEFAULTTONEAREST}};
        let mut m = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
        unsafe { GetMonitorInfoW(MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST), &mut m).as_bool() }.then_some([m.rcWork.left, m.rcWork.top, m.rcWork.right, m.rcWork.bottom])
    }
    /// Come `zone`, ma per un momento passato: con l'ora legale o solare di allora.
    pub fn zone_at(t: u32) -> Option<i32> {
        use windows::Win32::{Foundation::FILETIME, System::Time::{FileTimeToSystemTime, SystemTimeToFileTime, SystemTimeToTzSpecificLocalTime}};
        let n = (t as u64 + 11_644_473_600) * 10_000_000;
        let (mut u, mut l, mut f) = (SYSTEMTIME::default(), SYSTEMTIME::default(), FILETIME::default());
        unsafe {
            FileTimeToSystemTime(&FILETIME { dwLowDateTime: n as u32, dwHighDateTime: (n >> 32) as u32 }, &mut u).ok()?;
            SystemTimeToTzSpecificLocalTime(None, &u, &mut l).ok()?;
            SystemTimeToFileTime(&l, &mut f).ok()?;
        }
        let m = (f.dwHighDateTime as u64) << 32 | f.dwLowDateTime as u64;
        Some(((m as i64 - n as i64) / 10_000_000) as i32)
    }
    /// Il portatile va a batteria?
    pub fn on_battery() -> bool {
        use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
        let mut s = SYSTEM_POWER_STATUS::default();
        unsafe { GetSystemPowerStatus(&mut s) }.is_ok() && s.ACLineStatus == 0
    }
    /// Nome di un mese o di un giorno nella lingua dell'app: 0x38 mesi, 0x44 mesi corti, 0x31 giorni corti (da lunedi').
    pub fn name(k: u32) -> String {
        let mut b = [0u16; 80];
        let n = unsafe { windows::Win32::Globalization::GetLocaleInfoEx(&HSTRING::from(crate::lang::code()), k, Some(&mut b)) };
        String::from_utf16_lossy(&b[..(n.max(1) - 1) as usize])
    }
    fn has(key: PCWSTR) -> bool {
        unsafe { RegGetValueW(HKEY_CURRENT_USER, key, NAME, RRF_RT_ANY, None, None, None) == ERROR_SUCCESS }
    }
    pub fn auto() -> Option<bool> {
        let (mut b, mut n) = ([0u8; 12], 12u32);
        let set = unsafe { RegGetValueW(HKEY_CURRENT_USER, OK, NAME, RRF_RT_REG_BINARY, None, Some(b.as_mut_ptr() as _), Some(&mut n)) } == ERROR_SUCCESS;
        Some(has(RUN) && (!set || b[0] % 2 == 0))
    }
    pub fn set_auto(on: bool) {
        let Ok(exe) = std::env::current_exe() else { return };
        let v = HSTRING::from(format!("\"{}\" --avvio", exe.display()));
        let b: [u8; 12] = [if on { 2 } else { 3 }, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        unsafe {
            let _ = RegSetKeyValueW(HKEY_CURRENT_USER, RUN, NAME, REG_SZ.0, Some(v.as_ptr() as _), (v.len() as u32 + 1) * 2);
            let _ = RegSetKeyValueW(HKEY_CURRENT_USER, OK, NAME, REG_BINARY.0, Some(b.as_ptr() as _), 12);
        }
    }
}
#[cfg(windows)]
pub use w::*;
#[cfg(not(windows))]
pub fn only_one() -> bool {
    true
}
#[cfg(not(windows))]
pub fn auto() -> Option<bool> {
    None
}
#[cfg(not(windows))]
pub fn set_auto(_: bool) {}
#[cfg(not(windows))]
pub fn trim(_: bool) {}
#[cfg(not(windows))]
pub fn zone() -> i32 {
    3600
}
#[cfg(not(windows))]
pub fn zone_at(_: u32) -> Option<i32> {
    None
}
#[cfg(not(windows))]
pub fn work(_: i32, _: i32) -> Option<[i32; 4]> {
    None
}
#[cfg(not(windows))]
pub fn on_battery() -> bool {
    std::path::Path::new("/tmp/batteria").exists()
}
#[cfg(not(windows))]
pub fn name(k: u32) -> String {
    const M: [&str; 12] = ["gennaio", "febbraio", "marzo", "aprile", "maggio", "giugno", "luglio", "agosto", "settembre", "ottobre", "novembre", "dicembre"];
    match k { 0x38..=0x43 => M[k as usize - 0x38].into(), 0x44..=0x4F => M[k as usize - 0x44][..3].into(), _ => ["lun", "mar", "mer", "gio", "ven", "sab", "dom"][(k as usize - 0x31) % 7].into() }
}
