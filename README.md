# Interstellar-Style Black Hole Simulator (Rust + Web)

A cinematic black hole simulator written in Rust with `macroquad`.

It includes:
- Relativistic-style lensing and accretion disk rendering
- Mixed matter simulation (planets, meteors, rocks, gas)
- Horizon swallowing with Hawking-radiation event effects
- Atmospheric audio (ambient space + Hawking burst cues)

![Simulator screenshot](assets/screenshot.png)

## Requirements

- Rust toolchain (`rustup`, `cargo`)
- For web build: wasm target

```bash
rustup target add wasm32-unknown-unknown
```

## Run (Desktop)

```bash
cargo run
```

## Run (Web)

Build wasm and copy it to `web/`:

```bash
cargo build --release --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/blackhole_sim.wasm web/
```

Serve locally:

```bash
./scripts/serve_web.sh 8080
```

Open:

`http://localhost:8080`

If browser cache gets stubborn, hard refresh once (`Cmd+Shift+R`).

## Controls

Mouse:
- Right drag: orbit camera
- Wheel: zoom

Keyboard:
- `Space`: add infalling particles
- `O`: add orbiting particles
- `B`: burst spawn
- `T`: test Hawking sound
- `A`: toggle auto-cam
- `P`: pause/resume
- `M`: mute/unmute
- `[` / `]`: disk tuning

## Useful scripts

```bash
./scripts/kill_port.sh 8080
./scripts/serve_web.sh 8080
```

## Notes

- Sound starts after first user interaction (browser autoplay policy).
- This is a stylized real-time simulator, not a strict physics benchmark model.
