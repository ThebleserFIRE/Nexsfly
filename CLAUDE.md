# Nexsfly

Player Spotify per Windows in Rust (eframe/egui 0.33 + OpenGL). L'utente parla italiano: rispondi in italiano semplice, senza termini tecnici.

## Comandi
- Avviare durante le modifiche: `cargo run` (con `cargo run --features test -- --demo` parte con brani finti, senza account)
- Versione finale: `cargo build --release` → `target/release/nexsfly.exe`
- Test: `cargo test --features test`
- Versione da distribuire (serve NSIS): `powershell -ExecutionPolicy Bypass -File setup\crea.ps1 -Repo utente/progetto`. Compila, toglie dal programma i percorsi del PC (c'era il nome utente) e crea `setup/Nexsfly Setup.exe`. Non distribuire quella fatta con `cargo build` da solo.
- Chiudere Nexsfly prima di ricompilare e prima di installare.

Le versioni consegnate finora sono state compilate da Linux con `--target x86_64-pc-windows-gnu`. Su Windows basta il Rust normale con gli strumenti C++ di Visual Studio (Build Tools).

## Dove sta cosa
- `src/core.rs` stato dell'app, comandi, code, testi, immagini · `src/api.rs` Spotify e LRCLIB · `src/local.rs` collegamento con Spotifast · `src/sound.rs` audio di Spotifast
- `src/lists.rs` playlist ufficiali pronte per ogni genere (si aprono senza consumare richieste)
- `src/align.rs` tempi veri delle parole · `src/word.rs` parola grande · `src/shape.rs` scritture indiane, arabe, thai
- `src/fx.rs` disegno di sfondi, effetti, vetro e sfumature · `src/shaders.rs` i 100 sfondi ed effetti · `assets/effetti.jpg` le loro anteprime
- `src/keys.rs` tasti, controller, MIDI · `src/room.rs` stanza a distanza · `src/jam.rs` Jam in Wi-Fi · `src/overlay.rs` mini player · `src/video.rs` video di sfondo · `src/pc.rs` cose di Windows
- `src/cfg.rs` tutte le impostazioni, i temi, gli stili dei testi e il ripristino per sezione
- `src/ui/` schermate: `mod` ciclo principale, `bars` barre, `center` centro e testi, `side` liste, `explore` home, `drawer` Personalizza, `modify` modalita' modifica, `menu` menu del brano, `mini`, `editor`, `help`, `guide` guida iniziale (si riapre da Personalizza > Altro), `kit` pezzi comuni e icone, `shots` foto delle schermate per le prove (solo con `--features test`: `SCENA_FOTO=elenco.txt`, le chiavi sono nel file)
- `src/trans.rs` lettere latine per i testi in altri alfabeti (la traduzione e' stata tolta per scelta dell'utente) · `src/stats.rs` conteggio degli ascolti (`%APPDATA%\Nexsfly\ascolti`) e importazione della cronologia di Spotify · `src/ui/stats.rs` la pagina · `src/upd.rs` aggiornamenti da GitHub: si accendono compilando con `NEXSFLY_REPO=utente/progetto`

## Regole
- Ogni scritta nuova va aggiunta in fondo a **tutti** i file `lang/*.txt`, stessa riga in ognuno (`it.txt` e' il riferimento). Un test lo controlla.
- Se si aggiungono o spostano sfondi in `shaders.rs`, rifare le anteprime: `SCENA_BAKE=effetti.png cargo run --features test -- --demo`, poi salvare il PNG come `assets/effetti.jpg`. L'ordine deve essere lo stesso.
- In `els` (cfg) e nell'enum `E` (modify) i pezzi nuovi vanno in fondo: le posizioni salvate usano il numero.
- Mai chiamare `ui.input` o `ctx.input` dentro `ctx.data_mut`: l'app si blocca.
- Spotify da' un numero limitato di richieste per persona: per leggere usare `api.keep` (tiene la risposta sul PC), non `api.get`, salvo per cio' che cambia di continuo.
- Stanze (`room.rs`): ogni messaggio e' firmato e il codice nasce dalla firma dell'host. Mai accettare un messaggio senza `Keys::open`; se cambia il formato alzare `WIRE_V`. I permessi (`Perm`) li fa rispettare l'host in `run_cmds`, non basta nascondere i pulsanti.
- Sincronia dell'ospite: le decisioni stanno tutte in `src/chase.rs` (senza rete, con test a lettori finti); `core::room_guest` le esegue soltanto.
- Prove con `SCENA_FOTO`: le impostazioni vere non vengono salvate. `SCENA_TEMPO=1` stampa brano e posizione, per confrontare due copie nella stessa stanza (`ROOM_BROKER`).
- Poca memoria: niente immagini o shader tenuti se non si vedono.
- Mai mettere nel codice il Client ID o l'accesso dell'utente. Le impostazioni stanno in `%APPDATA%\Nexsfly`.
- "Spotify" e' un marchio: non usarlo nel nome dell'app.
- Cose che si muovono: mai arrotondare ai pixel (va a scatti). Testi e righe in movimento passano da `loose`/`drift`, quelli inclinati da `fx::fine`, le molle da `sp`/`sp_live`.
- Le evidenziazioni dentro le liste si disegnano sotto al contenuto e dentro lo scorrimento, non sopra.
- Cambiare modalita' (ordine, casuale, intelligente) non deve mai mandare un "play" a canzone iniziata: si prepara un `Pend` e parte `fire` alla fine o con "avanti".
- Stile (`Cfg::look`/`wear`): solo l'aspetto. Un campo nuovo di `Cfg` che non e' aspetto va aggiunto tra quelli conservati in `theme`.
- Coda cambiata a mano: `queue_move` prepara un elenco nostro (`Pend::List(.., 3)`) che parte dalla canzone dopo; finito quello la playlist riprende da `then`.
- La vista Parola mostra una parola o una frase intera (`Cfg::phrase`); il carattere della frase e' la famiglia "p" di egui.
- Se cambia la guida o cio' che esce dal PC, aggiornare anche `README.md` (solo in inglese) e `PRIVACY.md`.
- I caratteri asiatici si caricano guardando il testo della canzone, non solo il titolo (`App::scripts`).
