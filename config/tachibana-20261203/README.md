# Tachibana — December 3, 2026

## Source identity

The graphics integration is based on the installed 05e0138 source, merged with Linux upstream 1772b27d0d5c0070368362b7fb4bdb6f462b7bd4. The upstream references were fetched directly from public GitHub repositories. The merge retains local exact upload receipts and resolves the sole texture conflict using the upstream all_parts_spared predicate, which rejects zero and more than 64 parts.

- Linux upstream: zocram4cc/victory-linux-perf at 1772b27.
- Xmem review: lobomfz/VIctory-xmem at 842767a8e4a51ba3e342355176dd91e7d4d5147b.
- Valhalla review: Slaktarn700/SlaktarnVI at 3e7f5dbd115bfd23b226d938c2806768970f70d4.
- Runtime choice: verified GE-Proton 11-16 and Mesa/RADV 26.3.1-based patched driver; the new RADV patches are source-only and not yet built.
- Keyboard recovery remains separate on fix/input-recovery-20261202. The rejected exclusive input branch is not imported.

## Profile selection

Start with baseline.env after a successful isolated build and runtime preflight. Compare one variable at a time against that baseline in an identical gameplay scene:

| Profile | Change | Measurement |
|---|---|---|
| texture-retention | KEEP_SHOWN=2 | Black/grey flashes, wrong old textures |
| upload-correctness | UPLOAD_AHEAD=0 | Frame-time tails, late texture publication |
| resident-wait | TEXTURE_NO_WAIT=0 | Flashing and stalls |
| late-fence | LATE_FENCE=1 | CPU submission waits and frame-time tails |
| quality-75 | RENDER_SCALE=0.75 | Image quality versus GPU time |

Baseline retains 1080p output, 0.667 render scale, 33 ms frame interval, direct mouse configuration and two-frame presentation queue. The compact panel is enabled to verify FPS. Game-native upscaling is retained; FSR4 or frame generation is not enabled by these profiles. Keep GPU-written mips and card pool enabled; leave lazy touch, short staging rest and covered-upload skip off. Upstream measured worse tails or no gain from those three experimental optimizations.

Valhalla's directional ambient memory and partly mapped mip clamping require a separate port and GPU validation. The ambient module differs substantially and the new partial-mip publication path must preserve the local upload-identity and lifetime invariants. Do not copy the fork's driver, launcher or whole renderer into production. Its RDNA4 benchmark is not an RDNA2 benchmark.

## Verification

25 targeted host CPU tests passed: six GPU-written mask and ordering tests from texture.rs (with synthetic D3D12 descriptor fields), five exact upload identity tests, nine staging readiness/upload proof tests, and five deferred heap-lifetime tests. The last three modules were compiled directly with rustc. Merge diff check passed. These tests are not a full Windows build or a gameplay acceptance test.

No gameplay FPS, visual stability or input response improvement has been measured from this merge. Installed binary remains 476d8b9be522732912780687a332932897fe94ad436bc006cbf2aac6ab17c654. The full build is held by the existing 12 GiB disk-space gate. No production config, saves, driver binaries or launchers were modified.
