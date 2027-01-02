//! Il testo come si legge in lettere latine: tutto sul PC, senza chiedere niente a nessuno.
/// Consonanti e vocali delle scritture indiane: stanno tutte nello stesso ordine, cambia solo il blocco.
fn indic(o: u32) -> Option<(&'static str, u8)> {
    // 1 consonante, 2 vocale a se', 3 vocale attaccata, 4 senza vocale, 5 nasale, 6 altro
    Some(match o {
        0x01 | 0x02 | 0x70 => ("n", 5), 0x03 => ("h", 6), 0x3C => ("", 7), 0x4D => ("", 4), 0x71 => ("", 8),
        0x05 => ("a", 2), 0x06 => ("aa", 2), 0x07 => ("i", 2), 0x08 => ("ee", 2), 0x09 => ("u", 2), 0x0A => ("oo", 2), 0x0B => ("ri", 2), 0x0D..=0x0F => ("e", 2), 0x10 => ("ai", 2), 0x11..=0x13 => ("o", 2), 0x14 => ("au", 2),
        0x15 => ("k", 1), 0x16 => ("kh", 1), 0x17 => ("g", 1), 0x18 => ("gh", 1), 0x19 => ("ng", 1), 0x1A => ("ch", 1), 0x1B => ("chh", 1), 0x1C => ("j", 1), 0x1D => ("jh", 1), 0x1E => ("ny", 1), 0x1F => ("t", 1), 0x20 => ("th", 1), 0x21 => ("d", 1), 0x22 => ("dh", 1), 0x23 => ("n", 1), 0x24 => ("t", 1), 0x25 => ("th", 1), 0x26 => ("d", 1), 0x27 => ("dh", 1), 0x28 | 0x29 => ("n", 1),
        0x2A => ("p", 1), 0x2B => ("ph", 1), 0x2C => ("b", 1), 0x2D => ("bh", 1), 0x2E => ("m", 1), 0x2F => ("y", 1), 0x30 | 0x31 => ("r", 1), 0x32 | 0x33 => ("l", 1), 0x34 => ("zh", 1), 0x35 => ("v", 1), 0x36 | 0x37 => ("sh", 1), 0x38 => ("s", 1), 0x39 => ("h", 1),
        0x3E => ("aa", 3), 0x3F => ("i", 3), 0x40 => ("ee", 3), 0x41 => ("u", 3), 0x42 => ("oo", 3), 0x43 => ("ri", 3), 0x45..=0x47 => ("e", 3), 0x48 => ("ai", 3), 0x49..=0x4B => ("o", 3), 0x4C => ("au", 3),
        0x58 => ("q", 1), 0x59 => ("kh", 1), 0x5A => ("gh", 1), 0x5B => ("z", 1), 0x5C => ("r", 1), 0x5D => ("rh", 1), 0x5E => ("f", 1), 0x5F => ("y", 1),
        _ => return None,
    })
}
/// Segni che in una sola di quelle scritture valgono altro: le consonanti finali del malayalam, la "t" e la "r" del bengalese, i due segni del punjabi.
#[allow(clippy::option_option)]
fn own(k: u32) -> Option<Option<(&'static str, u8)>> {
    Some(match k {
        0xD7A | 0xD7B => Some(("n", 6)), 0xD7C => Some(("r", 6)), 0xD7D | 0xD7E => Some(("l", 6)), 0xD7F => Some(("k", 6)),
        0x9CE => Some(("t", 6)), 0x9F0 => Some(("r", 1)), 0x9F1 | 0xB71 => Some(("w", 1)),
        _ if matches!(k & 0x7F, 0x70 | 0x71) && k & !0x7F != 0xA00 => None,
        _ => return None,
    })
}
fn indic_word(w: &str) -> String {
    let b = w.chars().map(|c| c as u32).find(|c| (0x900..0xD80).contains(c)).map_or(0x900, |c| c & !0x7F);
    // le lingue del sud pronunciano sempre la "a" che non si scrive
    let keep = b >= 0xB80;
    let inh = if b == 0x980 { "o" } else { "a" };
    // (consonante, vocale); la vocale sottintesa e' None finche' non si decide
    let mut v: Vec<(String, Option<String>)> = vec![];
    let (mut dbl, mut out) = (false, String::new());
    let cs: Vec<char> = w.chars().collect();
    for c in cs {
        let k = c as u32;
        let Some((s, t)) = (if k >= b && k < b + 0x80 { own(k).unwrap_or_else(|| indic(k - b)) } else { None }) else { v.push((c.to_string(), Some(String::new()))); continue };
        match t {
            1 => { let s = if dbl { format!("{}{s}", &s[..1]) } else { s.into() }; dbl = false; v.push((s, None)) }
            2 => v.push((String::new(), Some(s.into()))),
            3 => if let Some(l) = v.last_mut() { l.1 = Some(s.into()) },
            4 => if let Some(l) = v.last_mut() { l.1 = Some(String::new()) },
            5 => { if let Some(l) = v.last_mut() { if l.1.is_none() { l.1 = Some(inh.into()) } } v.push((s.into(), Some(String::new()))) }
            7 => if let Some(l) = v.last_mut() { l.0 = match l.0.as_str() { "j" => "z", "ph" => "f", "s" => "sh", "k" => "q", "d" => "r", "dh" => "rh", x => x }.into() },
            8 => dbl = true,
            _ => v.push((s.into(), Some(String::new()))),
        }
    }
    let n = v.len();
    for i in (0..n).rev() {
        if v[i].1.is_some() { continue }
        // in fondo alla parola, e in mezzo tra due sillabe piene, la "a" non si sente
        let last = v[i + 1..].iter().all(|x| x.1.as_ref().is_some_and(String::is_empty) && !x.0.chars().any(char::is_alphanumeric));
        let has = |x: &(String, Option<String>)| x.1.as_ref().is_none_or(|s| !s.is_empty());
        let drop = !keep && n > 1 && (last || (i > 0 && has(&v[i - 1]) && !v[i + 1].0.is_empty() && v[i + 1].1.as_ref().is_some_and(|s| !s.is_empty())));
        v[i].1 = Some(if drop { String::new() } else { inh.into() });
    }
    for (c, a) in v { out += &c; out += &a.unwrap_or_default() }
    for (a, z) in [("aa", "a"), ("ee", "i"), ("oo", "u")] { if out.len() > 2 && out.ends_with(a) { out.truncate(out.len() - 2); out += z } }
    out
}
/// Tutte le righe di una canzone. In quelle giapponesi le righe di soli ideogrammi restano vuote: da sole sembrano cinese, e si leggerebbero sbagliate.
pub fn song<'a>(v: impl Iterator<Item = &'a str> + Clone) -> Vec<String> {
    let has = |t: &str, f: fn(u32) -> bool| t.chars().any(|c| f(c as u32));
    let ja = v.clone().any(|t| has(t, |c| (0x3040..=0x30FF).contains(&c)));
    v.map(|t| if ja && has(t, |c| (0x3400..=0x9FFF).contains(&c)) { String::new() } else { latin(t) }).collect()
}
/// Il testo come si legge in lettere latine. Vuoto se e' gia' latino o se non si puo' fare bene (arabo, ebraico, thai, ideogrammi giapponesi).
pub fn latin(t: &str) -> String {
    let (mut other, mut kana, mut han) = (false, false, false);
    for c in t.chars() {
        match c as u32 {
            0x590..=0x8FF | 0xD80..=0x10FF if !(0x10A0..=0x10FF).contains(&(c as u32)) => return String::new(),
            0x1200..=0x1BFF | 0x2D30..=0x2DDF | 0xA000..=0xABFF => return String::new(),
            0x3040..=0x30FF => { kana = true; other = true }
            0x2E80..=0x9FFF | 0xF900..=0xFAFF => if c.is_alphabetic() { han = true; other = true },
            0x370..=0x58F | 0x900..=0xD7F | 0x10A0..=0x10FF | 0x1F00..=0x1FFF | 0xAC00..=0xD7FF => other = true,
            _ => {}
        }
    }
    if !other || (kana && han) { return String::new() }
    let mut o = String::new();
    for w in t.split_inclusive(char::is_whitespace) {
        if w.chars().any(|c| (0x900..0xD80).contains(&(c as u32))) {
            // punteggiatura fuori dalla parola
            let sp = &w[w.trim_end().len()..];
            o += &indic_word(w.trim_end());
            o += sp;
        } else if kana { o += &romaji(w) } else if w.chars().any(|c| matches!(c as u32, 0x2E80..=0x9FFF | 0xAC00..=0xD7FF)) {
            for c in w.chars() { let a = any_ascii::any_ascii_char(c).to_lowercase(); if han && !a.is_empty() && !o.is_empty() && !o.ends_with(' ') && c.is_alphabetic() { o.push(' ') } o += &a }
        } else { o += any_ascii::any_ascii(w).as_str() }
    }
    let o = o.trim().to_owned();
    let mut c = o.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}
/// Hiragana e katakana, con le sillabe unite (kya), le doppie (tte) e le vocali lunghe.
fn romaji(w: &str) -> String {
    let mut o = String::new();
    let mut dbl = false;
    for c in w.chars() {
        let h = if (0x30A1..=0x30F6).contains(&(c as u32)) { char::from_u32(c as u32 - 0x60).unwrap_or(c) } else { c };
        match h {
            'っ' => dbl = true,
            'ー' => if let Some(l) = o.chars().last().filter(|l| "aeiou".contains(*l)) { o.push(l) },
            'ゃ' | 'ゅ' | 'ょ' if o.ends_with('i') => {
                o.pop();
                let y = if ["sh", "ch", "j"].iter().any(|k| o.ends_with(k)) { "" } else { "y" };
                o += y;
                o.push(match h { 'ゃ' => 'a', 'ゅ' => 'u', _ => 'o' })
            }
            'ぁ' | 'ぃ' | 'ぅ' | 'ぇ' | 'ぉ' if o.ends_with(['a', 'e', 'i', 'o', 'u']) => { o.pop(); o.push(match h { 'ぁ' => 'a', 'ぃ' => 'i', 'ぅ' => 'u', 'ぇ' => 'e', _ => 'o' }) }
            _ => {
                let a = any_ascii::any_ascii_char(h).to_lowercase();
                let a = match a.as_str() { "si" => "shi", "ti" => "chi", "tu" => "tsu", "hu" => "fu", "zi" => "ji", x => x }.to_owned();
                if std::mem::take(&mut dbl) { if a.starts_with("ch") { o.push('t') } else if let Some(f) = a.chars().next() { o.push(f) } }
                o += &a
            }
        }
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn righe_giapponesi_e_punteggiatura() {
        let v = song(["ありがとう", "世界", "ok"].into_iter());
        assert_eq!(v, ["Arigatou", "", ""]);
        assert!(!song(["世界"].into_iter())[0].is_empty()); // canzone cinese
        // la "a" finale non si legge, nemmeno davanti a una virgola
        assert_eq!(latin("प्यार,"), format!("{},", latin("प्यार")));
        assert!(latin("അവൻ").ends_with('n'));
    }
    #[test]
    fn lettere_latine() {
        for (a, b) in [("ਅੱਜ ਮੌਸਮ ਚੰਗਾ ਹੈ", "Ajj mausam changa hai"), ("ਕਰਦਾ", "Karda"), ("मेरा नाम", "Mera naam"), ("जिंदगी", "Jindagi"), ("Привет", "Privet"), ("カラオケ", "Karaoke"), ("きょう まって", "Kyou matte"), ("안녕", "Annyeong"), ("ciao", ""), ("夜の海", ""), ("مرحبا", "")] {
            assert_eq!(latin(a), b, "{a}");
        }
    }
}
