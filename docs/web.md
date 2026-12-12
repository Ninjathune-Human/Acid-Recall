# ACID RECALL in the browser

The same crates built for `wasm32-unknown-unknown`: the desktop UI (eframe on wgpu, WebGPU or
WebGL 2) draws into a canvas, and the engine plays through Web Audio (cpal's Web Audio host).
It is published with the project page: `site/app/` on GitHub Pages
(`.github/workflows/pages.yml`), and opens in Safari on an iPad as on a desktop browser.

## What changed for the browser

- `crates/orb-ui/src/main.rs`: a `main` for wasm32 that starts the app in the page's canvas
  `#acid-recall` on the new empty song with the built-in kit, and logs to the browser console.
  It shows the rack's touch pages (`App::touch_page`, below).
- `crates/orb-ui/src/studio/mod.rs`: the studio's worker jobs run inline (a browser has no
  threads); the next frame polls their result as it polls a thread's.
- `crates/orb-ui/Cargo.toml`: eframe with wgpu and the built-in fonts only, and no rfd, whose
  blocking dialogs do not exist in a browser: `rfd_stub` stands in, as on iOS (docs/ipad.md).
- `crates/orb-player`: cpal's `wasm-bindgen` feature (the Web Audio host), and `web_time`'s
  `Instant` (std's panics in a browser). `crates/orb-ui` takes `web_time`'s `SystemTime` for the
  same reason (the pattern generator's seed is read when the app starts).
- `crates/orb-cli`: no libvorbis on wasm32 (it is C); the Ogg export returns an error there.
- `web/index.html`: the canvas, and a script that resumes the page's audio contexts on the
  first touch, click or key (browsers start Web Audio suspended, and only a call made inside
  such an event may resume it). On iOS 17 and later it also asks for the playback audio
  session, so the sound plays with the ring/silent switch on silent. The canvas keeps to the
  safe area: from the home screen, the status bar and the home indicator stay clear of it.

## The touch pages

The whole rack shrunk to an iPad's window drew its controls at 63 % of their size on an iPad
Pro 11" (a drum step was 29×12 points), where Apple asks for touch targets of 44 points. The
rows are as wide as the window allows, so the browser build shows the rack in pages instead
(`App::graphite_pages`, `crates/orb-ui/src/graphite_rack.rs`):

- On top, the transport, as wide as the window. At the bottom, a rail with a tranche for each
  machine (its level and its ON, the controls of its mixer strip), the sampler (its level and
  ON) and the effects (the master's meters). A touch elsewhere on a tranche opens its page, and
  the tranches of the page shown are outlined. Both stay in place on every page.
- In the middle, one page: the two TB-303s, the TR-808, the TR-909, the sampler, or the
  console (the four machines' mixer strips side by side with the TB-303s' sidechain, then the
  effects and the master in a row of cards).
- The machines are drawn without their mixer strip, at the largest scale the window allows,
  and their step buttons are 44 points tall (the drum voices' buttons 40), whatever the scale.
  A drum machine alone on its page fills it: its voice columns take the height left, and their
  knobs grow with them (`Rack::drum_knob`). In landscape from the home screen (the safe area,
  below the menu bar), a drum step is 48×44 points and a drum knob 57 points wide on an iPad
  Pro 11" (55×44 and 65 on a 13"); Safari's toolbars leave a little less.

The desktop app keeps the whole rack (`touch_page` is None).

## Limits

- No MIDI: Safari has no Web MIDI, and the MIDI backend is WinMM (Windows) anyway.
- No files: the file pickers do nothing, settings are not saved, and the file browser has no
  folder to show.
- Higher latency than the desktop app: cpal's Web Audio host plays 2048-frame buffers.
- The audio runs on the page's main thread, with the UI: a heavy frame can cause a dropout.

## Build

```
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version VERSION --locked   # VERSION: wasm-bindgen in Cargo.lock
scripts/web-build.sh target/web
python3 -m http.server -d target/web 8000                  # then open http://localhost:8000
```

CI: `.github/workflows/pages.yml` builds it into `site/app/` and deploys the page. It also
pushes the build alone to the branch `web-preview` (one commit, replaced on each run), so it
can be fetched and served from a checkout.

## On an iPad

Open the page in Safari, touch the panel once to start the sound, then Share > Add to Home
Screen: the app opens full screen from its icon.
