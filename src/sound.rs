//! Impostazioni audio di Spotifast, che e' il programma da cui esce la musica.
//! Il file si puo' cambiare solo a programma chiuso: lo chiudo, scrivo, lo riapro.
use serde_json::{json, Value};
use std::path::PathBuf;

#[derive(Clone, PartialEq, Debug)]
pub struct Sound {
    pub rate: u16,
    pub norm: bool,
    pub auto: bool,
    pub gap: bool,
    pub eq: bool,
    pub pre: f32,
    pub bands: [f32; 10],
    pub bal: f32,
    pub mono: bool,
}
impl Default for Sound {
    fn default() -> Self { Sound { rate: 320, norm: false, auto: true, gap: true, eq: false, pre: 0.0, bands: [0.0; 10], bal: 0.0, mono: false } }
}
pub const HZ: [&str; 10] = ["60", "170", "310", "600", "1K", "3K", "6K", "12K", "14K", "16K"];
pub const PRESETS: &[(&str, [f32; 10])] = &[
    ("Piatto", [0.0; 10]),
    ("Più bassi", [6.0, 5.0, 4.0, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
    ("Più voce", [-2.0, -1.5, 0.0, 2.0, 4.0, 4.0, 2.5, 1.0, 0.0, -1.0]),
    ("Più acuti", [0.0, 0.0, 0.0, 0.0, 0.0, 1.5, 3.5, 5.0, 5.5, 6.0]),
    ("Hip hop", [5.0, 4.0, 1.5, 2.5, -1.0, -1.0, 1.0, 0.0, 2.0, 3.0]),
    ("Rock", [4.5, 3.0, -2.0, -3.0, -1.0, 2.0, 4.0, 5.0, 5.0, 5.0]),
    ("Elettronica", [5.0, 4.0, 1.0, 0.0, -2.0, 1.5, 1.0, 2.5, 4.0, 5.0]),
    ("Pop", [-1.0, 1.0, 3.0, 4.0, 3.0, 0.5, -1.0, -1.0, -1.0, -1.0]),
    ("Notte", [-4.0, -3.0, -1.0, 0.0, 1.0, 1.0, 0.0, -2.0, -3.0, -4.0]),
];
fn file() -> Option<PathBuf> {
    #[cfg(feature = "test")]
    if let Ok(p) = std::env::var("SCENA_SF_CFG") {
        return Some(p.into());
    }
    let p = PathBuf::from(std::env::var_os("APPDATA")?).join("paolino/spotifast/config/settings.json");
    p.exists().then_some(p)
}
fn json() -> Option<Value> {
    serde_json::from_slice(&std::fs::read(file()?).ok()?).ok().filter(Value::is_object)
}
pub fn read() -> Option<Sound> {
    let j = json()?;
    let f = |k: &str, d: f64| j[k].as_f64().unwrap_or(d) as f32;
    let b = |k: &str, d: bool| j[k].as_bool().unwrap_or(d);
    let mut bands = [0.0; 10];
    for (i, v) in j["eq_bands_db"].as_array().into_iter().flatten().take(10).enumerate() {
        bands[i] = v.as_f64().unwrap_or(0.0).clamp(-12.0, 12.0) as f32;
    }
    Some(Sound { rate: j["bitrate"].as_u64().unwrap_or(320) as u16, norm: b("normalisation", false), auto: b("autoplay", true), gap: b("gapless", true), eq: b("eq_on", false), pre: f("eq_preamp_db", 0.0).clamp(-12.0, 12.0), bands, bal: f("balance", 0.0).clamp(-1.0, 1.0), mono: b("mono", false) })
}
/// Cambia solo le voci dell'audio, il resto del file resta com'e'. Tiene una copia di riserva.
fn write(s: &Sound) -> bool {
    let (Some(p), Some(mut j)) = (file(), json()) else { return false };
    let r = |v: f32| (v as f64 * 10.0).round() / 10.0;
    j["bitrate"] = json!(s.rate);
    j["normalisation"] = json!(s.norm);
    j["autoplay"] = json!(s.auto);
    j["gapless"] = json!(s.gap);
    j["eq_on"] = json!(s.eq);
    j["eq_preamp_db"] = json!(r(s.pre));
    j["eq_bands_db"] = json!(s.bands.map(r));
    j["balance"] = json!(r(s.bal));
    j["mono"] = json!(s.mono);
    let Ok(t) = serde_json::to_vec_pretty(&j) else { return false };
    let _ = std::fs::copy(&p, p.with_extension("json.spotifyfix-copia"));
    let tmp = p.with_extension("json.nuovo");
    std::fs::write(&tmp, t).is_ok() && std::fs::rename(&tmp, &p).is_ok()
}
/// Chiude Spotifast, scrive, lo riapre nascosto.
pub fn apply(s: &Sound) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let _ = std::process::Command::new("taskkill").args(["/IM", "spotifast.exe", "/F"]).creation_flags(0x0800_0000).status();
        std::thread::sleep(std::time::Duration::from_millis(500));
    }
    let ok = write(s);
    crate::local::start();
    ok
}
#[cfg(all(test, feature = "test"))]
mod tests {
    use super::*;
    #[test]
    fn cambia_solo_l_audio() {
        let p = std::env::temp_dir().join("sf-prova.json");
        std::fs::write(&p, r#"{"bitrate":160,"theme":"dark","eq_bands_db":[1,2,3],"web_client_id":"abc"}"#).unwrap();
        std::env::set_var("SCENA_SF_CFG", &p);
        let mut s = read().unwrap();
        assert_eq!((s.rate, s.bands[2], s.auto), (160, 3.0, true));
        s.rate = 320;
        s.eq = true;
        s.bands[9] = -4.25;
        assert!(write(&s));
        let j = json().unwrap();
        assert_eq!((&j["theme"], &j["web_client_id"], &j["bitrate"], &j["eq_on"]), (&json!("dark"), &json!("abc"), &json!(320), &json!(true)));
        assert!((read().unwrap().bands[9] + 4.25).abs() < 0.06);
    }
}
