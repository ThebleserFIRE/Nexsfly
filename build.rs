// Mette insieme i file delle lingue presenti in lang/.
fn main() {
    println!("cargo:rerun-if-changed=lang");
    let names: Vec<(String, String)> = std::fs::read_to_string("lang/nomi.tsv").unwrap().lines().filter_map(|l| l.split_once('\t')).map(|(a, b)| (a.into(), b.into())).collect();
    let root = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let mut o = String::from("pub const LANGS: &[(&str, &str, &str)] = &[\n");
    for (c, n) in names {
        if c != "it" && std::path::Path::new(&format!("lang/{c}.txt")).exists() {
            o += &format!("({c:?}, {n:?}, include_str!({:?})),\n", format!("{root}/lang/{c}.txt"));
        }
    }
    std::fs::write(format!("{}/lingue.rs", std::env::var("OUT_DIR").unwrap()), o + "];").unwrap();
    if std::env::var("CARGO_CFG_WINDOWS").is_ok() {
        println!("cargo:rerun-if-changed=logo/icona.ico");
        let mut r = winresource::WindowsResource::new();
        r.set_icon("logo/icona.ico").set("ProductName", "Nexsfly").set("FileDescription", "Nexsfly");
        if let Err(e) = r.compile() { println!("cargo:warning=icona: {e}") }
    }
}
