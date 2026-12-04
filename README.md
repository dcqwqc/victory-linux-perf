# VIctory — Linux (AMD, Proton)

A Linux build of [VIctory](https://github.com/Marvisak/VIctory) for running your own dump of an Xbox Series title under **Proton** on an **AMD** card. The title's memory is shared with the GPU instead of copied to it every frame: a patched Mesa RADV maps the same physical pages at the title's addresses and in the card's address space ([docs/unified-memory.md](docs/unified-memory.md)).

**No game files, compiled binaries, saves or proprietary DLLs are included.** Bring your own dump.

## Quick start

Full steps for Debian/Ubuntu, Fedora and Arch: [docs/INSTALL-linux.md](docs/INSTALL-linux.md).

```sh
./setup.sh                                  # SDK, DLLs, patched Mesa and vkd3d-proton, prefix, victory.exe
./setup.sh fsr4                             # optional: the PC FidelityFX upscaler
echo 'GAME=/path/to/your/dump' > run.conf   # folder with game_scarlett_master.exe and shaders.rpf
./run.sh shaders                            # translate the shaders once, before the first play
./play.sh                                   # play with the recommended settings
./run.sh warm                               # after the first session: prepare the recorded pipelines
```

Requirements:
- An AMD GPU (RDNA 2 or newer) with **Resizable BAR** on. NVIDIA is not supported: the shared memory depends on `patches/mesa.patch`.
- Proton (Proton - Experimental, GE-Proton or proton-cachyos). System Wine works as a fallback (`USE_SYSTEM_WINE=1`). **The numbers in [Measured](#measured) were taken on a patched Proton, not a stock one:** see [Wine and Proton](#wine-and-proton).
- 16 GB of VRAM and 32 GB of RAM recommended.

## Playing

`./play.sh` is `./run.sh play` with the settings measured best: the Series S profile rendering 1280x720, the PC's FidelityFX upscaler (FSR 4.1 after `./setup.sh fsr4`, RDNA 2 and newer) to 2560x1440, write-combined title memory in VRAM, a borderless window and mouse look, uncapped. `./play.sh --help` lists each setting with its reason. Any `VAR=value` argument overrides one; plain `./run.sh play` uses the runtime's own defaults.

What `./play.sh` sets:

| Setting | Why |
|---|---|
| `CONSOLE=series-s` | the Series S profile: the fastest |
| `VICTORY_OUTPUT=2560x1440`, `VICTORY_FFX_SCALE=0.5` | render 1280x720 (what Series S's memory pools hold), output 1440p |
| `VICTORY_FIDELITYFX_HOST=1` | the PC's FidelityFX upscaler serves the title's: FSR 4.1 after `./setup.sh fsr4` |
| `VICTORY_LEGACY_UI=1` | menus laid out on the 4K stage and scaled to the output |
| `VICTORY_UNIFIED_VRAM_MB=10240`, `VICTORY_PHYSICAL_TO_CARD=1` | title memory in VRAM (sized for a 16 GB card) |
| `VICTORY_EARLY_ALL=1` | pipelines prepared when the title creates them: fewer hitches |
| `VICTORY_ASK_AHEAD_SCOPED=1` | an asking ahead about written pages holds only its own pages |
| `VICTORY_WINDOW=borderless`, `VICTORY_KBM_PC=1`, `VICTORY_NATIVE_INPUT=0`, `VICTORY_ONE_PAD=1` | window and mouse look |

Two words choose a whole set:

| Argument | What it does |
|---|---|
| `PROFILE=x` | Series X rendering 1280x720, FSR 4 Performance to 2560x1440: `CONSOLE=series-x VICTORY_UPSCALER=7 VICTORY_PRELUDE_THREADS=4 VICTORY_TEXTURE_FENCE_REST=128`. On Series X the title picks its own upscaler unless `VICTORY_UPSCALER=7`, so `CONSOLE=series-x` alone never gets FSR |
| `DETAIL=high`, `medium`, `low`, `lowest` | the title's detail switches (level of detail, small-object culling, shadows), from the stacks measured in VIctory-xmem pull request #211 |

Switches that are faster in the camera sweep below and are not yet in `./play.sh` (not played with for long): add them to the command or to `run.conf`.

| Switch | Effect |
|---|---|
| `VICTORY_PRELUDE_THREADS=4` | a submission's texture uploads are recorded by four threads |
| `VICTORY_TILE_HEAP_S=1` | Series S asks for the Series X streaming heap (2.2 GiB more RAM) |
| `VICTORY_TEXTURE_FENCE_REST=128` | a texture's piece is used again when the card is through with it, not five seconds later |

On a 2560x1440 screen:

| Command | Picture |
|---|---|
| `./play.sh` | Series S, 1280x720 upscaled by FSR 4 to 1440p |
| `./play.sh VICTORY_OUTPUT=1920x1080 VICTORY_FFX_SCALE= VICTORY_LEGACY_UI=0` | Series S, 1080p output scaled to the screen |
| `./play.sh PROFILE=x` | Series X, 1280x720 upscaled by FSR 4 Performance to 1440p |
| `./play.sh CONSOLE=series-x VICTORY_FFX_SCALE=` | Series X, 1706x960 upscaled by its own upscaler to 1440p |
| `./play.sh CONSOLE=series-x VICTORY_FFX_SCALE= VICTORY_RENDER_SCALE=1.0` | Series X, 2560x1440 native |
| `./play.sh CONSOLE=series-x VICTORY_FSR_4K=performance` | Series X, 1920x1080 upscaled by FSR 4 Performance to 3840x2160 |

### Measured

Ryzen 7 5800X3D, Radeon RX 6900 XT 16 GB on PCIe 3.0 x16 with Resizable BAR, Mesa 26.3.1 with `patches/mesa.patch`, and a **patched** Proton Experimental 11.0 (20261112) with both Wine patches of [Wine and Proton](#wine-and-proton). GE-Proton 11-16, which has the view tree but not the write-watch patch, measured the same (see there).

The camera sweep: the open world from a 70 % save, the camera turning all the time (what comes into view changes every frame, so textures stream throughout), 36 one-second samples, uncapped, the window not in front. Frame times in ms; "long" is how many frames took 100 ms or more. One run each unless a range is given.

| Setup | Mean | Median | 99th | Long |
|---|---|---|---|---|
| Series S, 1280x720 to 1080p with FSR 4.1.1 | 45.6–47.2 | | ~97 | 43–54 |
| the same with `VICTORY_PRELUDE_THREADS=4 VICTORY_TILE_HEAP_S=1 VICTORY_TEXTURE_FENCE_REST=128` (four runs) | 40.1–41.0 | 40.3–41.3 | 80–84 | 13–24 |
| Series X, `PROFILE=x`: 1280x720 to 1440p with FSR 4.1.1 Performance | 47.6 | 48.2 | 97.6 | 39 |
| Series X, 1280x720 to 1440p with the title's own upscaler | 59.3 | 55.0 | 126.5 | 120 |
| Series X, 2560x1440 native | 69.7 | 68.6 | 152.2 | 312 |
| Series X, 2560x1440 native, `DETAIL=high` | 61.1 | 65.4 | 134.8 | 164 |
| Series X, 1920x1080 to 3840x2160 with FSR 4.1.1 Performance | 59.3 | 59.8 | 127.4 | 158 |

The Series X rows ran with `VICTORY_PRELUDE_THREADS=4 VICTORY_TEXTURE_FENCE_REST=128 VICTORY_ASK_AHEAD_SCOPED=1`. No run had a GPU fault.

Earlier builds, by MangoHud or the log's 5-second medians:

| Setup | Median | Notes |
|---|---|---|
| Series S, the earlier `./play.sh` settings (1080p output, 30 fps cap) | 33.5 ms | 34.0 ms before lazy mapping; standing, not turning |
| Series S, 1280x720 to 1440p with FSR 4.1.1 | 45.8–48.0 ms p50 | camera turning, MangoHud, three runs |
| Series X, 1706x960 to 1440p | 59.0–61.1 ms p50 | camera turning, MangoHud, two runs |

On Series S the frame waits on the title's processor work and on memory traffic over PCIe more than on pixels. On Series X the pixels count: native 1440p is 22 ms a frame slower than a 1280x720 render upscaled by FSR 4, and the title's own upscaler costs 12 ms more than FSR 4 at the same render size.

## Controls

- `F3`: show or hide the VIctory panel. `Shift+F3`: full or compact panel. Held with `F3`: an arrow key moves the panel to that corner, `+` or `-` resizes it, `0` resets its size. Those keys do not reach the title while `F3` is held.
- `Esc`: pause menu. `F2`, `F6` or `` ` ``: free the mouse cursor.
- Mouse look (`./play.sh`, `VICTORY_KBM_PC=1`): a left click into the window captures the mouse, `F2` or `Esc` frees it. The mouse turns the camera as in a PC game: each frame's movement goes through the inverse of the title's stick curve. `VICTORY_MOUSE_SENS` scales it (base 0.065 degrees a pixel).
- Key bindings: `config/native-keys.default.txt` (re-read while playing).

## Settings

Put them in `run.conf` or on the command line (`./run.sh play KEY=VAL`, `./play.sh KEY=VAL`). "Default" is what `./run.sh play` runs with.

| Setting | Default | Effect |
|---|---|---|
| `CONSOLE` | `series-x` | `series-s`: the Series S profile (`./play.sh` uses it) |
| `PROTON` | auto-detected | Proton folder (the one containing `files/bin/wine`) |
| `USE_SYSTEM_WINE` | `0` | `1`: system `wine` instead of Proton |
| `VICTORY_OUTPUT` | `2560x1440` on Series X | output size (`./play.sh`: `2560x1440`); on Series S at 2560x1440 only with `VICTORY_FFX_SCALE=0.5` |
| `VICTORY_FFX_SCALE` | unset (2/3) | Series S: FidelityFX's render scale, `0.5` to `1.0` (`./play.sh`: `0.5`, 1280x720 at 1440p; larger renders at 1440p stop at load) |
| `VICTORY_RENDER_SCALE` | unset (2/3) | Series X: the title's upscaler's scale, `0.5` to `1.0` |
| `VICTORY_TITLE_POOL_MB` | unset (6236) | Series X: the title's page pool in MiB, `3977` to `10240`, with its address windows grown to match |
| `VICTORY_LEGACY_UI` | off | `1`: UI laid out on the 4K stage and scaled to the output |
| `VICTORY_WINDOW` | framed | `borderless`: frameless window over the primary screen |
| `VICTORY_FRAME_INTERVAL_MS` | `0` | frame cap in ms (`33`: 30 fps) |
| `VICTORY_FIDELITYFX_HOST` | off | `1`: the PC's FidelityFX upscaler serves the title's: FSR 4.1 on RDNA 2 and newer after `./setup.sh fsr4` |
| `VICTORY_FSR_4K` | unset | `performance`, `balanced` or `quality`: FSR to 4K (needs `./setup.sh fsr4`) |
| `VICTORY_UNIFIED_VRAM_MB` | `1024` | MiB of write-combined title memory in VRAM (`0`: no cap; `./play.sh`: `10240`) |
| `VICTORY_PHYSICAL_TO_CARD` | off | `1`: the pool of physical pages the title maps only for the card moves to VRAM (`./play.sh`: on; −1.8 ms a frame measured) |
| `VICTORY_KBM_PC` | off | `1`: mouse look (`./play.sh`: on); needs `VICTORY_NATIVE_INPUT=0` |
| `VICTORY_NATIVE_INPUT` | `1` (`run.sh`) | `1`: keys and mouse feed the title's own keyboard bindings and raw mouse motion turns the camera; `0` with `VICTORY_KBM_PC=1` for mouse look (`./play.sh`) |
| `VICTORY_ONE_PAD` | `0` (`run.sh`) | `1`: the keyboard, the mouse and every pad show as one pad (`./play.sh`); `0`: each pad a device of its own |
| `VICTORY_MOUSE_SENS` | `1` | mouse look sensitivity multiplier |
| `VICTORY_PAD_DEADZONE` | `0` | a dead zone on the pads' sticks, a share of their travel (0 to 1); `0`: only the title's own |
| `VICTORY_LAZY` | on | `0`: map the title's pages whole instead of lazily |
| `VICTORY_LAZY_TOUCH` | off | `1`: a page of the title's mapped at its first touch is read once at its first byte, so the kernel fills in the whole page in one fault (about half the time the title's main thread spends in such faults on the camera sweep, but frames about 2 ms longer in two alternated pairs) |
| `VICTORY_PORT_HEAP` | on | `0`: Windows heap instead of mimalloc |
| `VICTORY_QUAD_BRANCHES` | on | `0`: no quad-wide pixel shader branches under WQM |
| `VICTORY_EARLY_ALL` | off | `1`: prepare every pipeline when the title creates it (fewer hitches) |
| `VICTORY_WARM_JOBS` | half the logical processors, at most 10, limited by memory | e.g. `16`: processes that prepare the pipelines (1 to 64) |
| `VICTORY_WARM_SYNC` | off | `1`: each prepared pipeline's file is synced to the disk as it is written, as before (slower; a file a power cut leaves short is made again either way) |
| `VICTORY_NAN_GUARD` | off | `1`: clamp NaN and infinite pixel colours (re-run `./run.sh shaders`) |
| `VICTORY_EARLY_DEPTH` | off | `1`: early depth test on eligible pixel shaders (re-run `./run.sh shaders`) |
| `VICTORY_UNIFORM_GUEST_LOADS` | off | `1`: scalar loads from title memory take a uniform descriptor where their address is the same in every lane (re-run `./run.sh shaders`) |
| `VICTORY_CLUSTER_GUEST_LOADS` | off | `1`: up to eight consecutive vector loads from title memory that the shader proves lie in one 64 KiB page share one directory lookup (re-run `./run.sh shaders`) |
| `VICTORY_SMART_BARRIERS` | off | `1`: a wait for work that only read before flushes no cache (write after read); about 20 % fewer frames of 100 ms or more in the camera sweep, still being play-tested |
| `VICTORY_MESH_ONE_DIM` | on | `0`: indirect mesh records multiplied by their y and z counts as before (sand and some terrain then render black) |
| `VICTORY_TEXTURE_ROOM_PERCENT` | `86` | texture admission ceiling, % of the VRAM budget |
| `VICTORY_AMBIENT_MOST` | `2.2` | most light from diffuse probes with ray tracing off |
| `VICTORY_AMBIENT_ALPHA` | `1` | dust, smoke and glass indoors: their light volume is held to this multiple of the light around, so the walls' sky light does not turn them into white specks and haze (`0`: the title's own; with ray tracing off) |
| `VICTORY_DSTORAGE_CACHE_MB` | `2048` (`run.sh`) | MiB of the title's decoded file reads kept and copied again when asked for again (`0`: none); about 6,700 a second come from it while the camera turns |
| `VICTORY_RECORDS` | on | `0`: descriptor records off |
| `VICTORY_TITLE_WATCHDOG` | off | `1`: the title's hang handlers (a cross-queue wait's and its heartbeat watchdog) stop the run as on the console |
| `VICTORY_SKIP_BINK` | off | `1`: skip the title's movies that play once (logos, intro); `all`: the looping menu backgrounds too (they stay dark) |
| `VICTORY_SKIP_INTRO` | off | `1`: skip only the intro movie, straight to the menu; the other movies play |
| `VICTORY_QUAD_GUARD` | off | `1`: pixel quad reads (DPP) take only from lanes that ran the block; `2`: pixel `ds_swizzle` quad reads too. Glass drawn by one pixel shader otherwise shows coloured blocks (re-run `./run.sh shaders`) |
| `VICTORY_KILL_CONTINUE` | off | `1`: a pixel the title kills runs on as a quad helper (a demote, not discard and return), so later 2x2 quad reads see its values. Frosted windows otherwise blink with grey lines and dot grids. Changes every pixel program with a kill (they are translated again) |
| `VICTORY_GLASS_DITHER_OFF` | off | `1`: the house window glass program takes one light-grid cell for every pixel (its 32-lane dither breaks on 64-lane waves: stripes that blink every other frame); the console's per-pixel dither is lost |
| `VICTORY_GLASS_DIRT_OPACITY` | off | e.g. `0.4`: the house window glass program's dirt opacity held at that value (hides grey drips; other windows' smears stay) |
| `VICTORY_KEEP_GPU_WRITTEN` | on | `0`: an upload from title memory may overwrite levels a GPU copy wrote into a texture (the baked decorations on faces and shirts showed confetti) |
| `VICTORY_BC7_DICTIONARY` | on | `0`: the old reading of the BC7 table's entries (31 indices, one pixel early) |
| `VICTORY_LOD_SCALE` | off | e.g. `0.35`: how far detailed models reach (1.0, the title's, is 1,000 m; 0.05 to 1.0); fewer draws, more pop-in. Kept against the title's later resets |
| `VICTORY_SMALL_CULL` | off | e.g. `2.5`: small objects go sooner the higher it is (the title's 1.0; 0.25 to 128) |
| `VICTORY_VEHICLE_LOD_BIAS` | off | e.g. `0.5`: simpler distant vehicles the higher it is (the title's 0.0; -2 to 4) |
| `VICTORY_LOW_SHADOWS`, `VICTORY_SHADOW_CASCADES`, `VICTORY_SHADOW_DIST`, `VICTORY_GRASS_SHADOWS`, `VICTORY_SHADOW_EXTRAS` | off | shadows: map resolution `512` to `2048`; cascades `1` to `3` (the title's 4); `low` for the shortest shadow distances; `0` for no grass shadows, and none of alpha-tinted surfaces and particles |
| `VICTORY_LOW_VOLUMETRIC`, `VICTORY_VOLUMETRIC_QUALITY` | off | `1`: a 128 px volumetric/reflection map; `0` to `3`: the volumetrics' raymarch and lighting quality |
| `VICTORY_TREE_QUALITY`, `VICTORY_TREE_TESS`, `VICTORY_FOLIAGE_TIER`, `VICTORY_TESS_LOW`, `VICTORY_ITER_TIER`, `VICTORY_WORLD_DIST_SCALE` | off | trees `0` to `3`, `0` for no tree tessellation, `0` for the nearest foliage tier, `1` for low tessellation, `0` for the lowest subsystem iteration tier, `0.05` to `1.0` for the world's LOD distances. All at their lowest with the three switches above: 26 ms a frame against 46 on the camera sweep, distant detail and shadows gone |
| `VICTORY_CARD_POOL` | on | `0`: buffers of 256 KiB or less made for the card (indirect batches, budgets, arguments) each get a committed resource of their own again; on, they share 4 MiB heaps (the driver gives every committed buffer 256 KiB of the card) |
| `VICTORY_STAGING_REST_MS` | `5000` | Milliseconds a texture staging piece rests before it is reused (xmem #279 used `250`; with it the camera sweep had more frames of 100 ms or more) |
| `VICTORY_SKIP_COVERED` | off | `1`: a texture refresh is skipped when earlier GPU copies already cover every level of the upload (xmem #248; no gain on the camera sweep) |
| `VICTORY_BVH_BUILDER` | off | `1`: experimental ray tracing |
| `VICTORY_LOOP_CAPS` | off | `<hash>=<cap>[,…]`: a lower loop limit for the named shaders (16 hex digits from the log), e.g. `a1b20bc47e3c9597=512,e8c962358d862e3f=512` for the ray traversal lanes stuck on bad nodes; ray tracing only |
| `VICTORY_SWEEP_SETTLE` | off | `1`: the sweep of idle host objects first waits until the card has run everything sent (the card runs empty every 1.5 s, a long frame each time), as before |
| `VICTORY_PANEL` | `1` | `compact` or `0`: the panel's initial state |
| `SAFE` | `0` | `1`: conservative fallback switches |
| `VICTORY_DSP_CONVOLUTION` | `shape` | convolution streams (reverb, TV and phone speakers): `shape` (upstream's rule, VIctory-xmem #457) passes a speaker filter (98 % of its response in the first 64 ms) five times louder and silences reverb; `auto` convolves each response in the layout it has (one in neither layout passes through dry; it crackles here), `samples` convolves every response as samples, `dry` passes blocks through, `0`: silent as before |
| `VICTORY_DSP_IR_S` | `6` | seconds kept of each impulse response, faded over the last partition (a 6 s stereo response costs about 0.6 ms of mixer time per 1024-frame block) |
| `MUTE` | `0` | `1`: no audio |
| `VICTORY_AUDIO_RT` | `1` | `0`: the title's audio threads keep the priority Wine gives them. On: `tools/audio-rt.py` moves them to real-time priority (`SCHED_RR`) while the title plays, so a CPU the title saturates does not make the sound crackle with every frame dip. Needs a real-time limit (`ulimit -r`) of at least 10 |
| `VICTORY_LATE_FENCE` | off | `1`: a queue's wait on a fence whose signal is already in the line of flights is met at once; its work goes to the card behind that signal instead of the sending thread waiting for the card to drain |
| `VICTORY_LINE_PRIORITY` | off | A Windows thread priority (`1`, `2`, `15`) for the threads between the title and the card: the one that sends lists, the one that waits for late flights and the one that tells the title a fence was reached. No gain measured on the camera sweep at `2` |
| `VICTORY_PRELUDE_THREADS` | off | e.g. `4` (up to 8): a submission's texture uploads are recorded by that many threads when there are 128 or more of them, instead of by the submitting thread alone while the card waits. A camera turn brings some hundreds at once. Camera sweep, same build: 41.4 / 42.3 ms a frame (99th percentile 83 / 86) with `4` against 45.9 / 47.2 (98) without |
| `VICTORY_TILE_HEAP_MB` | unset | Series X: the size of the streaming heap the title asks for at start, in MiB (1024 to 6236, its own); 3977 is Series S's, for less pinned RAM (from VIctory-xmem, Simo) |
| `VICTORY_TILE_HEAP_S` | off | `1`: Series S asks for the Series X streaming heap (6,236 MiB, or what `VICTORY_TILE_HEAP_MB` makes of it) instead of its own 3,977 MiB: 2.2 GiB more pinned RAM for a larger streaming cache. Camera sweep, same build: a quarter fewer page remaps (676,000 against 890,000 a run), 43.3 / 43.7 ms a frame against 45.6; texture uploads unchanged |
| `VICTORY_TEXTURE_FENCE_REST` | off | e.g. `128`: a texture's piece given back is used again once the card has finished that many submissions past the newest that may name it, instead of resting five seconds by the clock (the rule of VIctory-xmem pull request #364, lucamzanon). Camera sweep with `VICTORY_PRELUDE_THREADS=4 VICTORY_TILE_HEAP_S=1`, same build: frames of 100 ms or more 13 / 12 against 45 / 17, 99th percentile 86 / 81 against 88 / 85, mean unchanged (40.3 / 40.5 against 42.7 / 40.2); no GPU faults |
| `VICTORY_PARTS_ONE_CALL` | off | `1` (needs enhanced barriers): the parts of a submission joined by `VICTORY_JOIN_PARTS` go to the queue in one call, with a list that waits for everything before it between each two, instead of one call each (after VIctory-xmem pull request #330, Taylor Jones) |
| `VICTORY_SHADOW_RANGES` | 2 | `2` to `16`: how many ranges taken whole a buffer copy remembers; a buffer read through more views than that has the end pages of the others copied again at each refresh (after VIctory-xmem pull request #368, lucamzanon) |
| `VICTORY_ASK_AHEAD_SCOPED` | off | `1`: an asking ahead about written pages holds only the pages it asks about instead of all memory, so other threads' askings go on meanwhile (after VIctory-xmem pull request #312, Tommie Hansen) |
| `VICTORY_LIST_RESETS_MOST` | `256` | a host command list reset that many times is let go and a new one made, instead of pooled for ever with the most command memory it ever held (8 resets while the PC's memory shared with the card is over 80 % of its budget); `0`: never (VIctory-xmem pull request #3, tbarnavon) |
| `VICTORY_BORROW_RECORDING` | off | `1`: the title's own lists hold a host list only while they record, taking one from the pool at each reset (VIctory-xmem pull request #1, tbarnavon; written against "Kernel memory failure" on Windows) |
| `VICTORY_PORT_CONSTANTS_ORDER_ALONE` | every kind | which indirect executions that read their arguments from title memory are clamped on their own, outside a batch: unset or `1` all of them (some 7,000 a frame; stops palms popping in and out), `dispatch` the dispatches, `shadow` the title's ray-traced shadow dispatches only, `0` none. The last three are faster upstream (VIctory-xmem pull request #445, Spel0) and not measured here |

The switches of the shared memory are in [docs/unified-memory.md](docs/unified-memory.md#switches).

How frame times, GPU timings (RGP), GPU memory (RMV) and the kernel's GPU scheduler are measured: [docs/profiling.md](docs/profiling.md). Results: [PCIe traffic](docs/pcie-traffic-rgp.md), [where GPU memory lives](docs/gpu-memory-rmv.md), [driving frames](docs/rgp-driving.md), [long frames while streaming](docs/long-frames-trace.md), [page-table updates that hold the card](docs/page-table-holds.md).

## Known issues

- **Series S at 2560x1440** loads only with a 1280x720 render (`VICTORY_FFX_SCALE=0.5`, the `./play.sh` default): a larger render runs a title memory pool sized for Series S out at load.
- **`VICTORY_LAZY_CARD=1` is broken**: ground and buildings go missing or black. Off by default.
- **Ray tracing** (`VICTORY_BVH_BUILDER=1`) is experimental and costly; some ray-tracing shaders hang RADV's compiler and are skipped (`warm-bad.txt`).
- **Resolution does not buy speed** on PCIe 3.0: see [Measured](#measured).

## Wine and Proton

**Which Proton the measured numbers used.** Proton Experimental 11.0 (build 20261112, Wine 11.0), copied and changed in the two places below. (Its `win32u.so` is also changed, for an experiment this tree does not contain; nothing here calls it.)

| Patch | Where | What it does |
|---|---|---|
| `patches/wine-viewtree-proton.patch` | `wineserver` | Mapped views looked up in a red-black tree instead of a list ([Wine bug 60868](https://bugs.winehq.org/show_bug.cgi?id=60868)): CachyOS's wine-cachyos commit `fd66dbca8e`, applied to Valve's Wine `5b557605` (the Wine of that Proton build). The title maps and unmaps hundreds of pages a frame; each is a wineserver call that walked every view. |
| `patches/wine-writewatch.patch` | `ntdll.so` (unix side) | `NtGetWriteWatch` runs the kernel's `PAGEMAP_SCAN` after it lets go of Wine's `virtual_mutex`, not while holding it, so other threads' memory calls do not wait for the scan. |

- **The easy route: GE-Proton 11-16 or newer** (install it with ProtonUp-Qt, or unpack `GE-Proton11-16-x86_64.tar.gz` from its releases into `~/.steam/steam/compatibilitytools.d`; then `PROTON=~/.steam/steam/compatibilitytools.d/GE-Proton11-16-x86_64`). It carries the same view tree in its own build (`patches/wine-hotfixes/em-fixups/0078-server-store-process-views-in-an-rb-tree.patch`). What it lacks is only `patches/wine-writewatch.patch`. Stock Proton Experimental and older GE-Proton have neither.
- `./setup.sh` builds `patches/wine.patch` (another implementation of the same view tree, written for upstream Wine) into a `wineserver` **for system Wine only** (`USE_SYSTEM_WINE=1`). Neither Proton patch is applied by any script here. For a Proton you change yourself: copy its folder in `compatibilitytools.d`, build `wineserver` and `ntdll.so` from the same Wine source the Proton release was built from with `patches/wine-viewtree-proton.patch` and `patches/wine-writewatch.patch` applied, and replace them in `files/bin` and `files/lib/wine/x86_64-unix` of the copy. Point `PROTON` at the copy.
- **Measured: GE-Proton 11-16 is as fast as the patched Proton.** Same build, same camera sweep, Series S: GE-Proton 11-16 44.4 and 39.6 ms a frame, the patched Proton 41.8 to 43.1 ms over six runs (mean 42.7). The write-watch patch shows no gain beyond that run-to-run spread; the view tree is in both.

A crash in `ntdll.dll` (`RtlWakeAddressSingle`, a read near null) or a freeze
at a random moment, minutes or hours in, is Wine's wait-on-address wake race,
fixed in Wine by `81e52628b` (2026-10-14). `tools/wake-race.sh` tells whether
the Wine or Proton you run on has it; if it does, use one that has that commit.

## Patches

- `patches/mesa.patch`: Mesa 26.3.1 RADV: title memory mapped at the title's addresses and mirrored for the card (alias map, mirror arena, `HIDDEN`/`REVEAL` for lazy mapping), lazy L2 writeback.
- `patches/vkd3d.patch`: vkd3d-proton: the shader-visible descriptor heap's size without the Resizable-BAR gate.
- `patches/wine.patch`: wineserver mapped-view lookup in a red-black tree (Wine bug 60868), for upstream Wine; built by `./setup.sh` for system Wine only.
- `patches/wine-viewtree-proton.patch`: the view tree as built into the measured Proton (CachyOS wine-cachyos `fd66dbca8e` on Valve's Wine `5b557605`). Not built by any script.
- `patches/wine-writewatch.patch`: ntdll `NtGetWriteWatch` scans outside `virtual_mutex` (the same idea is in Some1sm's clankerVI). Not built by any script; see [Wine and Proton](#wine-and-proton).

Edit under `deps/<name>`, rebuild with `./setup.sh <name>`, save with `tools/patch.sh <name>`.

## Credits

Every change carried here keeps its author in git; ported commits name their source commit in the message.

**Base**
- [Marvisak/VIctory](https://github.com/Marvisak/VIctory) by **Marvisak** and contributors: the runtime, shader translator and HLE, and the upstream fixes named in the code (after VIctory 13091f6e and 4243a96a; upstream pull requests #193, #413, #573, #657, #658, #682 and #3158).
- [lobomfz/VIctory-xmem](https://github.com/lobomfz/VIctory-xmem) by **lobomfz**: the unified-memory architecture and `patches/mesa.patch`, the faces fix, GPU texture copies, prepared pipelines, texture streaming and the mirror arena; later ported here: lazy mapping, quad-wide WQM branches, the export guard rule and the mimalloc heap above the title's addresses.
- [erry/coasting](https://codeberg.org/erry/coasting) by **erry** (commits as eric): the Linux and Proton setup and launcher (Proton detection, x86-64-v3 release build, `WINEFSYNC`, lazy L2 writeback), the TrueType panel, native keyboard and mouse, the VRAM fixes (pool heaps retired, ReBAR cap, eviction from the real budget), the RADV GPUVM fault fix, the black boot window fix, 8 MiB pipeline worker stacks and `warm-bad.txt`, reflection hold, `VICTORY_AMBIENT_BLUE_FILTER` and `VICTORY_AMBIENT_REFLECT_IN`, DirectStorage worker tuning, thin-thread priority and the opt-in `VICTORY_NAN_GUARD` and `VICTORY_EARLY_DEPTH`.

**Pull requests to coasting, carried here**
- #3 by **libs** ([LibsMQG/hle-d3d12-amd](https://github.com/LibsMQG/hle-d3d12-amd)): placed-view shapes keyed without a texture description's filler and the view words the host never reads (the placed-view shape leak). With the fixes it carries: **EatCodeSleep2** (stale descriptors on null CBV writes), **AscilCH** (`v_div_fixup_f32` infinities; fence COM references held in queue waits and signals), **David** (PSV0 semantic names, repeats included), **HailLucifer666** (exact placement page give-back), **avt0m4t** (gamepad state for non-gamepad readings). Ported to coasting by **PRBC**.
- #6 by **PRBC** (PedroRBC): 66 fixes ported from other forks, each naming its source commit:
  - [proneonn/Vertex](https://github.com/proneonn/Vertex): most shader fixes, many from [AnyXboxX](https://github.com/LooperSalty/AnyXboxX) pull requests, with test rows measured by the AnyPS5 project; texture, tile, descriptor, barrier, shader-cache, loader and shadow fixes;
  - [trustno1-coder/VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA) and [dfmbrollins/victory-linux-nvidia](https://github.com/dfmbrollins/victory-linux-nvidia): format, XMem, HLE, descriptor and shader fixes, with fixes from [fxceless/victory-fork](https://github.com/fxceless/victory-fork), [DexNom/VIctory](https://github.com/DexNom/VIctory), [avatarmanz/VIctory-7900XTX](https://github.com/avatarmanz/VIctory-7900XTX) and [uiliannn/VItoriaBr](https://github.com/uiliannn/VItoriaBr);
  - VIctory-BigCheese, after [rorodev6's AMD megafork](https://github.com/rorodev6/victory-amd-megafork): pipeline-worker and host-list fixes;
  - [maakiopus/Legendary](https://github.com/maakiopus/Legendary), from avatarmanz/VIctory-7900XTX: the hang handler and the pipeline worker watch;
  - libs: frame pacing (`VICTORY_FPS`).
- #2 by **PRBC**: `victory warm` does not count pipelines the host refuses as missing.

**Other ports**
- **v.victory** (Radicle `rad:z3wr7L98eUk2TF6PzAKFBSrsFJPg9`): `VICTORY_LEGACY_UI`, from trustno1-coder/VIctory-NVIDIA 01e35e4 and 0c0d466.
- **Some1sm** ([Some1sm/clankerVI](https://github.com/Some1sm/clankerVI)): `VICTORY_BVH_INPUT_SKIP`, from ZigZagBoi1/ScarlettPort #399.
- **Daniel** ([dfmbrollins](https://github.com/dfmbrollins/victory-linux-nvidia)): `VICTORY_WIDE_WORKERS`.
- **ryuki** ([YukiRyuu/RYUKI-7900XT](https://github.com/YukiRyuu/RYUKI-7900XT)), from Op-lite's OP-lite: the mimalloc build feature.
- **codec-d** (cool_fox fork): two presented planes composed into one image (`VICTORY_PLANES`).
- [PastiiJay/klbf-lab](https://github.com/PastiiJay/klbf-lab) (Op-lite's `VICTORY_PLANE_NOW`): the stale presented plane.
- **Ported from [lobomfz/VIctory-xmem](https://github.com/lobomfz/VIctory-xmem)** (2 Dec 2026), each under its author: **psy** (the BC7 table read as BCPack.dll reads it), an author committing as Unverified (`VICTORY_KEEP_GPU_WRITTEN`: a GPU copy's levels kept from later uploads), **ramc1312** (`VICTORY_QUAD_GUARD`), **TreXito** (warm leaves out only pipelines the compiler crashed or hung on), **coil111** (a stale frame number keeps the wait budget), **nullish-cat** (vkd3d: descriptor copies from sources with no cached tag), **itsachudknocklife** (`VICTORY_LOD_SCALE`, `VICTORY_SMALL_CULL`, `VICTORY_VEHICLE_LOD_BIAS`, from ToLIManl/VIctory-Hydra and American Victory through anoyarou/VIctory-RDNA4-linux), **Luniiya** (pipeline cache writes no longer wait on the disk during play), **Bushyon** (small device-local buffers placed together, `VICTORY_CARD_POOL`), **Spel0** (`VICTORY_AMBIENT_ALPHA`: the light of dust and smoke indoors bounded, after KyleS98/VIctory-Neo and ProjectLeonida/mandy), **Arvi23** (`VICTORY_AUDIO_RT`: the title's audio threads at real-time priority), **victorizando-byte** (a texture whose writes nothing watches is not read back from the card every frame), **eirik200** (texture copies let go by what they hold of the card, xmem #164), **kyle41313** (`VICTORY_KILL_CONTINUE`, `VICTORY_GLASS_DITHER_OFF`, `VICTORY_GLASS_DIRT_OPACITY`: the house windows' lines, stripes and drips), **Ekabusto** (the title's Opus packets decoded on a thread of their connection, as the console's decoder runs beside the CPU), **hnpf** (keyboard and mouse: the radial wheel with the mouse and the scroll wheel, R and F in the wheel, scope zoom, the plane's controls, the left trigger, the arrow keys as the D-pad), **Luniiya** (`VICTORY_LATE_FENCE`: a queue's wait on a fence whose signal is already in the line goes on behind it; the shadow, volumetric, foliage and world LOD switches), **Felipe Barbosa do Nascimento** (`VICTORY_WARM_JOBS`, and no disk sync per prepared pipeline), **Jojonobody2** (a log line for every frame of 50 ms or more; the legacy multiply in the form Mesa makes one instruction of), **Deyvide Guilherme** (staging pieces reused after 250 ms), **Tommie Hansen** (no texture read or hash for an upload earlier copies cover whole), **Erik** (directory and records loads marked pure for the translator's reuse), **goldfishdev** (a legacy mad's zero addend comes out +0).
- **Skrills68** ([Skrills68/Valhalla-xmem](https://github.com/Skrills68/Valhalla-xmem) 23c507b25): mouse look (`VICTORY_KBM_PC`), the pad dead zone and scripted keys in release builds.
- [fxceless/victory-fork](https://github.com/fxceless/victory-fork) c36971b2, [DexNom/VIctory](https://github.com/DexNom/VIctory) bc3cd4b0, [Belobug/VIctory-Belobug-AMD](https://github.com/Belobug/VIctory-Belobug-AMD) 18e57db8, victory-amd 4436f8f1: the fixes named after them in the code.
- [XCL](https://github.com/ivall/xcl) by **ivall**: emulation of the console CPU's instructions a PC may lack (`crates/victory-loader/src/console_insn*.rs`; see License).
- **zeex64** ([ReTerryDavis/ReVIctory](https://github.com/ReTerryDavis/ReVIctory) f165475, through VIctory-xmem PR #45): indirect mesh records run one-dimensional (black sand and terrain).
- **OliWoly** (VIctory-xmem PR #13, after VI-BR-PORT ed21d00d): early depth for the Series X cell-window prepass.
- **Xayia/cadyx** ([Xayia/VIctory-xmem-cadyx](https://github.com/Xayia/VIctory-xmem-cadyx) 4c358a1a8): waits after reads alone flush no cache (`VICTORY_SMART_BARRIERS`).
- [hotdaduska/hotscarlett](https://git.ctag-cf.com/hotdaduska/hotscarlett), [Neptune](https://github.com/zm0kiemedia/Neptune_VI) 25fbf69 and [myokex/victory-amd](https://github.com/myokex/victory-amd) c3723f3: `VICTORY_NAN_GUARD`, `VICTORY_EARLY_DEPTH` and DirectStorage worker tuning, through coasting; proneonn/Vertex: native keyboard and mouse, pool reclamation and VRAM tuning ideas, through coasting.
- Credited by the upstreams above: [avatarmanz](https://github.com/avatarmanz/VIctory-7900XTX), [fxceless](https://github.com/fxceless/victory-fork), [DexNom](https://github.com/DexNom/VIctory), [Belobug](https://github.com/Belobug/VIctory-Belobug-AMD), [FQY55kai](https://github.com/FQY55kai/ZJOU-VICTORY), [myokex](https://github.com/myokex/victory-amd), [triippywhale](https://github.com/triippywhale/VIctory-7900XTX), [trustno1-coder](https://github.com/trustno1-coder/VIctory-NVIDIA), [PastiiJay](https://github.com/PastiiJay/klbf-lab), SmokinDoinkV1, Geckomacabre and cxy0072019-sketch.

**This fork** (zocram4cc): descriptor records fixes (tables the card is not shown copied aside, reclaim and slot hold fixes, write-combined fences), stand-in views remade on RDNA 2, the PC FidelityFX upscaler for the title's own profile, card-copy switches (`VICTORY_GEOMETRY_COPIES`, `VICTORY_UM_BIG_ON_CARD`, `VICTORY_CARD_SEND_HASHED`), read counters, the card's side of lazy mapping shown eagerly, the legacy UI pool sized for the output and for Series S, the borderless window, `play.sh`, the merges and measurements above, and these docs.

## License

GPL-3.0-or-later. See [LICENSE](LICENSE). Exception: `crates/victory-loader/src/console_insn.rs` and `console_insn_decode.rs` are ported from XCL, which is GPL-2.0-only.
