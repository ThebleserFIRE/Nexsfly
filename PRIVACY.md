# Privacy

Nexsfly has no account, no ads and no telemetry. Its authors receive nothing about you.

*In italiano: [più sotto](#in-italiano).*

## What stays on your PC

Everything is kept in `%APPDATA%\Nexsfly`:

- your settings, styles and the pictures or videos you load
- your Spotify login (`accesso.bin`), encrypted by Windows for your user
- recent answers from Spotify, so the same thing is not asked twice
- your listening counts, including the Spotify history if you import it

Nexsfly also reads the lyrics, settings and local key (`instance.key`) that Spotifast keeps on the same PC:
that is how it sends commands to it. When you change something in *Customize → Sound* it writes Spotifast's
`settings.json`, after saving a copy as `settings.json.spotifyfix-copia`. Nothing of this leaves your PC.

## What leaves your PC

| To | What | When |
|---|---|---|
| Spotify | your login, commands, searches, and requests for lists and covers | while you use the app |
| [LRCLIB](https://lrclib.net) | title, artist, album and length of the song | when it looks for lyrics |
| Public MQTT servers (EMQX, HiveMQ) | remote room messages (your Spotify name, the song, the queue and the commands), end-to-end encrypted | only while a remote room is open |
| Phones on your Wi-Fi | the queue and search results | only while a Jam is open |
| GitHub | a check for a new version and, if you accept it, the download of the installer | only in builds with updates turned on |

As with any connection, these services also see your IP address. Each follows its own privacy policy.
Spotifast is a separate program with its own rules.

## How to delete it

- *Log out of Spotify* in *Customize → More* deletes the login.
- Uninstalling deletes the program and the login. To remove everything else, delete `%APPDATA%\Nexsfly`.
- To cut access from Spotify's side, remove your app at <https://www.spotify.com/account/apps/>.

## Contact

**ThebleserFIRE#4828** on Discord.

---

## In italiano

Nexsfly non ha account, pubblicità né raccolta di dati. A chi lo sviluppa non arriva niente di te.

**Resta sul tuo PC**, in `%APPDATA%\Nexsfly`: impostazioni, stili, foto e video caricati, accesso a Spotify (cifrato da Windows), risposte recenti di Spotify e conteggio degli ascolti. Nexsfly legge anche i testi, le impostazioni e la chiave locale (`instance.key`) che Spotifast tiene sullo stesso PC: così gli manda i comandi. Quando cambi qualcosa in *Personalizza → Suono* scrive nel `settings.json` di Spotifast, dopo averne salvato una copia in `settings.json.spotifyfix-copia`. Niente di questo esce dal tuo PC.

**Esce dal tuo PC**:

- verso Spotify: accesso, comandi, ricerche, elenchi e copertine
- verso LRCLIB: titolo, artista, album e durata, per trovare il testo
- verso server pubblici (EMQX, HiveMQ): i messaggi delle stanze a distanza (il tuo nome Spotify, il brano, la coda e i comandi), cifrati, solo se ne apri una
- verso i telefoni sul tuo Wi-Fi: coda e risultati di ricerca, solo se apri una Jam
- verso GitHub: il controllo di una nuova versione e, se l'accetti, lo scaricamento del programma di installazione, solo nelle copie con gli aggiornamenti accesi

Come per ogni collegamento, questi servizi vedono anche il tuo indirizzo IP.

**Per cancellare**: *Esci da Spotify* in *Personalizza → Altro* toglie l'accesso. La disinstallazione toglie programma e accesso. Per il resto cancella la cartella `%APPDATA%\Nexsfly`. Da Spotify puoi togliere la tua app su <https://www.spotify.com/account/apps/>.

**Contatto**: **ThebleserFIRE#4828** su Discord.
