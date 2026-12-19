[Play Rune Clash](https://shiva498689.github.io/rune-clash/) · [How to Play](https://shiva498689.github.io/rune-clash/guide/) · [Plan playground](https://shiva498689.github.io/rune-clash/guide/chapter4.html)

# Rune Clash

A single-player 3D arena fighter in Rust, Bevy and WebAssembly. Fight a best-of-three duel, build a battle plan while the clock slows, and spend rewards on the next weapon. All combat runs locally. The optional model changes the opponent’s tactics.

## First duel

Choose **Ladder → Kael → Fight**. Pick **Play without AI download** to start immediately. Walk close with D, tap J, then K. Guard with I just before a hit to parry. Training Dojo gives you full Heat and a passive target.

| Action | Keyboard | Gamepad |
|---|---|---|
| Walk and jump | A / D and W | Left stick, click right stick |
| Light, heavy, kick | J, K, L | West, North, South |
| Guard, dodge | I, Space | RB, LT |
| Cast, burst, enchant, ultimate | U, H, Y, T | East casts |
| Weapon skill, super | O, P | RT, Select |
| Throw or recall the axe | R | Click left stick |
| Grab, bait, feint | G, B, F | Plan cards |
| Plan | Hold Tab, 1–8, Shift to change cards | Hold LB, right stick and South |
| Quick plans | F1–F4 | D-pad |
| Pause | Esc | Start |

Every round waits for your first move. Click **Speed** to go from the default 50% to 25%. Further clicks cycle through 100%, 75% and 50%. Hover over a move for help. Hold a direction to walk, hold **Guard** to defend or click **Light** to approach and strike.

Click **Plan** to freeze time. Try **Use suggestion**, change the sequence with Undo and the move cards, then click **Run plan**. You can also click a quick plan, use Insight, pause, toggle training hitboxes or click a cinematic prompt. The keyboard and gamepad shortcuts above are optional.

## Connect the AI

Your opponent's AI brain runs on your own PC.

| Tier | Model | Approximate weight download |
|---|---|---|
| Lite | Qwen3 0.6B | 335 MB |
| Standard | Qwen3.5 0.8B | 500 MB |
| High | Qwen3.5 2B | 1.1 GB |
| Ultra | Qwen3.5 4B | 2.3 GB |

WebLLM runs in a worker and requests a short sequence of legal moves. The game keeps fighting if a model cannot load. The browser caches models and stores progress locally. Delete a model through Settings → AI opponent. Clearing site data also deletes saves. No model weights or keys are in the repository.

## Build

Rust stable, the wasm32-unknown-unknown target, wasm-bindgen-cli 0.2.129, Trunk 0.22.2, Binaryen, mdBook 0.5.4 and Node are needed for a full site. Use an x86-64 toolchain for Windows builds. The native build needs a matching 64-bit assembler and linker. Linux native builds also need ALSA and udev development headers.

```sh
cargo fmt --check
cargo clippy --target wasm32-unknown-unknown -- -D warnings
cargo test
cargo run --bin rune-clash
```

The [deployment workflow](.github/workflows/deploy.yml) gives the release commands. Run `cargo run --bin gen_docs` after changing combat data to regenerate the tables. The main build uses WebGPU. The fallback build uses `--no-default-features --features gl` and goes into `dist/gl/`. The guide uses the same plan validator in a separate WASM module. Serve the completed folder at `/rune-clash/` over HTTP or HTTPS. To test WebGL2 directly append `?gl=1`.

## Current scope

This is a playable development build. The art and motion are procedural. The arenas share a stage layout. Weapon variants share core attacks, and the conditional card currently tests an attack with a guard or heavy response. The Forge uses iron and runes. The local opponent uses action history and simple counters. The WebLLM integration is optional and experimental. Advanced model endpoints, custom-trained models, a full replay library and retargeted character packs are outside this build.

See [credits](CREDITS.md) for dependencies and assets.
