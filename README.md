# Nexsfly

A light, highly customizable music player for Windows that controls your own Spotify Premium account. Written in Rust (egui + OpenGL).

> Not affiliated with, endorsed by, or connected to Spotify AB. "Spotify" is a trademark of Spotify AB.
> Built with the help of AI (Claude).

## Get started

1. **Download** `Nexsfly Setup.exe` from the latest release and run it. Windows may show a SmartScreen warning because the program is not signed: *More info → Run anyway*. Nexsfly then appears in the Start menu, in *Installed apps* and, turned off, among the startup apps in Task Manager.
2. **Pick your language.** A short guide then walks you through the steps below. You can open it again from *Customize → More*.
3. **Create your own Spotify app** on the [developer dashboard](https://developer.spotify.com/dashboard) (Spotify **Premium** needed): *Create app*, tick **Web API**, and add both of these Redirect URIs:
   ```
   http://127.0.0.1:8990/callback
   http://127.0.0.1:8989/login
   ```
   The first is for Nexsfly, the second for Spotifast. Copy the **Client ID**. The Client secret is never needed: do not share it.
4. **Install [Spotifast](https://spotifast.rocks/)**, the program the music plays from. Paste the same Client ID, press *Sign in with Spotify*, then *Set up playback here* in its device menu. The official Spotify app works too, with slower controls.
5. **Paste the Client ID into Nexsfly** and press *Connect*.

Your login is stored encrypted on your PC and is only sent to Spotify. See [PRIVACY.md](PRIVACY.md) for everything that stays on your PC and everything that leaves it.

## Features

- Cover, vinyl, CD, story card or animated ring in the centre; synced lyrics as a full page, one phrase or one word at a time, lighting up with the voice, and ready-made text styles
- 74 animated backgrounds and 26 effects to layer on top, or your own photo, GIF or video with a built-in editor
- Edit mode: move, resize or hide every part of the window, with undo and redo
- Mini player in six shapes, always on top, with real transparency
- Explore page, search, queue, likes, playlists, sleep timer, song radio
- Shuffle, smart shuffle and repeat; equalizer and audio quality (through Spotifast)
- Jam: friends on your Wi-Fi add songs from their phone, or listen together remotely, each from their own PC
- Configurable keys, global shortcuts, game controllers and MIDI devices
- One button that stops the music and closes both Nexsfly and Spotifast
- 50 languages; lyrics and titles in Indic, Arabic, Hebrew, Thai and other complex scripts, with optional Latin letters underneath for many alphabets

## Listening together remotely

Everyone needs Premium, Nexsfly and a player. One person creates the room and shares the code. Everyone in a room needs version 3.6.0 or later. Song changes, seeks and pauses reach everyone right away, apart from network and Spotify delay.

People appear with their Spotify name. Members can skip, seek, pause, add songs to the queue, play songs from the queue and start their own playlists; in the room's *Settings* the host can turn off any of these, and can make a single person listen-only or kick them. Someone who was kicked and changes name could come back with the same code: in that case, open a new room.

Messages are end-to-end encrypted, signed by whoever sends them (so nobody can pose as the host), and travel through public MQTT brokers; audio is never shared, each person plays it from their own account. For a shared Client ID, the owner must add friends under *User Management* in the dashboard.

## Shortcuts

All of these can be changed in *Customize → Keys*.

`Space` play/pause · `← →` previous/next · `↑ ↓` volume · `1 2 3` centre/word/lyrics · `E` edit mode · `M` mini player · `F` full screen · `H` hide everything · `/` search · `Ctrl+Z` / `Ctrl+Y` undo/redo

## Build from source

On Windows, with Rust and the Visual Studio C++ Build Tools:
```
cargo build --release
```
Tests: `cargo test --features test`. To try it with made-up songs and no account: `cargo run --features test -- --demo`.

Program and installer in one go (needs [NSIS](https://nsis.sourceforge.io)), without your PC's folder names inside:
```
powershell -ExecutionPolicy Bypass -File setup\crea.ps1
```
Add `-Repo user/project` to turn on updates from that project's GitHub releases.

## Translations

Each file in `lang/` has one line per text, in the same order as `lang/it.txt`. They were written with AI help: corrections from native speakers are welcome. Run `python lang/controlla.py xx` to check a file.

## Contact

Questions, bugs or ideas: **ThebleserFIRE#4828** on Discord. Never send anyone your Client secret or the files in `%APPDATA%\Nexsfly`.

## Credits

Lyrics from [LRCLIB](https://lrclib.net). Music playback by [Spotifast](https://github.com/crmne/spotifast) (MIT).

## License

MIT, see [LICENSE](LICENSE). Nexsfly was created by **ThebleserFIRE**.

You can copy, modify and republish it, but **please give credit**: keep the copyright and license notice (the license requires it), and mention in your README or app page that it is based on [Nexsfly by ThebleserFIRE](https://github.com/ThebleserFIRE/Nexsfly).
