//! Lingue. Le scritte nel codice sono in italiano; `lang/xx.txt` ha la traduzione riga per riga di `lang/it.txt`.
use std::collections::HashMap;
use std::sync::RwLock;
const KEYS: &str = include_str!("../lang/it.txt");
include!(concat!(env!("OUT_DIR"), "/lingue.rs"));
static CUR: RwLock<Option<HashMap<&'static str, &'static str>>> = RwLock::new(None);
static CODE: RwLock<&'static str> = RwLock::new("it");
pub fn code() -> &'static str {
    *CODE.read().unwrap()
}

/// "" = lingua di Windows.
pub fn set(code: &str) {
    let c = if code.is_empty() { system() } else { code.to_owned() };
    let m = pick(&c).map(|i| KEYS.lines().zip(LANGS[i].2.lines()).filter(|(_, v)| !v.trim().is_empty()).collect());
    *CODE.write().unwrap() = pick(&c).map_or("it", |i| LANGS[i].0);
    *CUR.write().unwrap() = m;
}
fn pick(c: &str) -> Option<usize> {
    let c = match c.to_lowercase() {
        x if x.starts_with("zh") && (x.contains("tw") || x.contains("hk") || x.contains("hant")) => "zh-tw".into(),
        x if x.starts_with("zh") => "zh-cn".into(),
        x if x.starts_with("nb") || x.starts_with("nn") => "no".into(),
        x if x.starts_with("es-") && x != "es-es" => "es-419".into(),
        x if x == "pt" => "pt-br".into(),
        x => x,
    };
    if c.starts_with("it") { return None }
    let short = c.split('-').next().unwrap_or("").to_owned();
    let at = |k: &str| LANGS.iter().position(|l| l.0.eq_ignore_ascii_case(k));
    at(&c).or_else(|| at(&short)).or_else(|| at("en"))
}
/// Codice della lingua di Windows, tra quelle che ci sono.
pub fn guess() -> String {
    pick(&system()).map_or("it".into(), |i| LANGS[i].0.to_owned())
}
/// La lingua in uso e' l'italiano?
pub fn italian() -> bool {
    CUR.read().unwrap().is_none()
}
pub fn asian(code: &str) -> bool {
    let c = if code.is_empty() { system() } else { code.to_owned() };
    ["zh", "ja", "ko"].iter().any(|k| c.to_lowercase().starts_with(k))
}
pub fn t(s: &str) -> &str {
    CUR.read().unwrap().as_ref().and_then(|m| m.get(s).copied()).unwrap_or(s)
}
/// Traduce e mette i valori al posto di {} (o {1}, {2} se l'ordine cambia).
pub fn f(s: &str, v: &[&str]) -> String {
    let mut o = t(s).to_owned();
    for (i, x) in v.iter().enumerate() {
        let k = format!("{{{}}}", i + 1);
        o = if o.contains(&k) { o.replace(&k, x) } else { o.replacen("{}", x, 1) };
    }
    o
}
#[cfg(windows)]
fn system() -> String {
    let mut b = [0u16; 85];
    let n = unsafe { windows::Win32::Globalization::GetUserDefaultLocaleName(&mut b) };
    String::from_utf16_lossy(&b[..(n.max(1) - 1) as usize])
}
#[cfg(not(windows))]
fn system() -> String {
    std::env::var("SCENA_LANG").unwrap_or_else(|_| "it".into())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn righe_e_segnaposto() {
        let n = KEYS.lines().count();
        for (c, _, x) in LANGS {
            assert_eq!(x.lines().count(), n, "{c}: righe");
            for (a, b) in KEYS.lines().zip(x.lines()) {
                assert!(!b.trim().is_empty(), "{c}: vuota: {a}");
                assert_eq!(a.matches('{').count(), b.matches('{').count(), "{c}: segnaposto: {a} / {b}");
            }
        }
        assert!(pick("it-IT").is_none());
        if LANGS.len() > 40 {
            for (a, b) in [("en-GB", "en"), ("zh-Hant-TW", "zh-TW"), ("zh-CN", "zh-CN"), ("nb-NO", "no"), ("es-MX", "es-419"), ("es-ES", "es"), ("xx", "en")] {
                assert_eq!(LANGS[pick(a).unwrap()].0, b, "{a}");
            }
        }
        assert_eq!(f("zz {} e {}", &["a", "b"]), "zz a e b");
    }
}
