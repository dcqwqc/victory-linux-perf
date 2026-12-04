#!/bin/bash
# play.sh: ./run.sh play with the settings measured best on Linux (AMD, Proton). ./play.sh --help explains them.
root=$(dirname "$(readlink -f "$0")")
settings=(
  "CONSOLE=series-s|Series S: about 47 ms median in the camera sweep below"
  "VICTORY_OUTPUT=2560x1440|output size: the 1440p screen, upscaled by FidelityFX"
  "VICTORY_FFX_SCALE=0.5|render 1280x720 (the size Series S's memory pools hold)"
  "VICTORY_LEGACY_UI=1|menus laid out on the 4K stage and scaled to the output"
  "VICTORY_FIDELITYFX_HOST=1|PC FidelityFX upscaler (FSR 4.1 after ./setup.sh fsr4)"
  "VICTORY_UNIFIED_VRAM_MB=10240|MiB of title memory in VRAM (ReBAR)"
  "VICTORY_PHYSICAL_TO_CARD=1|card-only physical pages in VRAM (-1.8 ms)"
  "VICTORY_EARLY_ALL=1|pipelines prepared at creation: fewer hitches"
  "VICTORY_WINDOW=borderless|frameless, covers the primary screen"
  "VICTORY_KBM_PC=1|mouse look: the mouse turns the camera as in a PC game"
  "VICTORY_NATIVE_INPUT=0|run.sh's native keyboard and mouse mode off (mouse look needs it off)"
  "VICTORY_ONE_PAD=1|keyboard, mouse and any pad act as one pad (run.sh: one device each)"
  "VICTORY_ASK_AHEAD_SCOPED=1|an asking ahead about written pages holds only its own pages"
)
# DETAIL=<preset>: the title's detail switches (#211 and the LOD switches), from the
# measured stacks of pull request #211 (RX 7800 XT, 1080p, outdoor spawn):
#   high   ~31 ms a frame there (stock ~49 with ray tracing), fewer distant models
#   medium its "balanced engine stack": the best 1% lows there
#   low    its "max engine stack"
#   lowest every switch at its minimum (26 ms against 46 here, distant detail gone)
detail() {
  case "$1" in
    ''|stock) ;;
    high) printf '%s\n' VICTORY_LOD_SCALE=0.35 VICTORY_SMALL_CULL=2.5 VICTORY_VEHICLE_LOD_BIAS=0.5;;
    medium) printf '%s\n' VICTORY_LOD_SCALE=0.10 VICTORY_SMALL_CULL=12 VICTORY_VEHICLE_LOD_BIAS=2.5 \
      VICTORY_LOW_SHADOWS=1024 VICTORY_SHADOW_CASCADES=2 VICTORY_WORLD_DIST_SCALE=0.45;;
    low) printf '%s\n' VICTORY_LOD_SCALE=0.05 VICTORY_SMALL_CULL=16 VICTORY_VEHICLE_LOD_BIAS=4 \
      VICTORY_LOW_SHADOWS=512 VICTORY_SHADOW_CASCADES=1 VICTORY_WORLD_DIST_SCALE=0.25;;
    lowest) printf '%s\n' VICTORY_LOD_SCALE=0.05 VICTORY_SMALL_CULL=128 VICTORY_VEHICLE_LOD_BIAS=4 \
      VICTORY_LOW_SHADOWS=512 VICTORY_SHADOW_CASCADES=1 VICTORY_SHADOW_DIST=low VICTORY_GRASS_SHADOWS=0 \
      VICTORY_SHADOW_EXTRAS=0 VICTORY_LOW_VOLUMETRIC=1 VICTORY_VOLUMETRIC_QUALITY=0 VICTORY_TREE_TESS=0 \
      VICTORY_TREE_QUALITY=0 VICTORY_FOLIAGE_TIER=0 VICTORY_TESS_LOW=1 VICTORY_ITER_TIER=0 \
      VICTORY_WORLD_DIST_SCALE=0.05;;
    *) return 1;;
  esac
}
# PROFILE=<name>: a console and upscaler in one word, over the settings above.
#   x  Series X rendering 1280x720, FSR 4 Performance to 2560x1440 (needs ./setup.sh fsr4;
#      on Series X the title picks its own upscaler unless VICTORY_UPSCALER=7), with the two
#      switches it was measured with: 47.6 ms mean in the camera sweep (p99 97.6), against
#      59.3 with its own upscaler at the same size and 69.7 native.
profile() {
  case "$1" in
    '') ;;
    x) printf '%s\n' CONSOLE=series-x VICTORY_UPSCALER=7 VICTORY_PRELUDE_THREADS=4 VICTORY_TEXTURE_FENCE_REST=128;;
    *) return 1;;
  esac
}
usage() {
  cat <<'EOF'
Usage: ./play.sh [-h | --help] [VAR=value ...]

Starts the title with ./run.sh play and the settings below. Each VAR=value
argument is passed on after them, so it overrides a setting or adds one.
run.conf is read as for ./run.sh; the arguments win over it.

Options:
  -h, --help    print this help and exit
  DETAIL=<preset>  the title's detail: stock (the default), high, medium, low
                or lowest (the presets at the top of play.sh); a VAR=value
                argument still overrides one switch of it
  PROFILE=x     Series X, FSR 4 Performance to 2560x1440 (1280x720 render)

Settings:
EOF
  local s
  for s in "${settings[@]}"; do printf '  %-31s %s\n' "${s%%|*}" "${s#*|}"; done
  cat <<'EOF'

  VICTORY_FIDELITYFX_HOST needs ./setup.sh fsr4 once: FSR 4.1 then serves
  the title on RDNA 2 and newer; without it the console's upscaler runs
  translated.
  VICTORY_UNIFIED_VRAM_MB is sized for a 16 GB card; give less on smaller ones.

On by default in the runtime; =0 turns each off:
  VICTORY_QUAD_BRANCHES           quad-wide pixel shader branches under WQM
  VICTORY_PORT_HEAP               mimalloc heap above the title's addresses
  VICTORY_LAZY                    lazy mapping of the title's memory

Playing on a 2560x1440 screen:
  ./play.sh
      Series S rendering 1280x720, FSR 4 Performance to 2560x1440: about
      47 ms median while the camera turns through the open world, about
      the same as Series S at 1080p scaled by the window, sharper.
  ./play.sh VICTORY_OUTPUT=1920x1080 VICTORY_FFX_SCALE= VICTORY_LEGACY_UI=0
      Series S at 1080p (render 1280x720), scaled to the screen by the window.
  ./play.sh CONSOLE=series-x VICTORY_FFX_SCALE=
      Series X rendering 1706x960, its own upscaler to 1440p: about 60 ms
      median in the same sweep, the most detail (VICTORY_RENDER_SCALE=1.0:
      native 1440p, hardly slower; the frame waits on the title's processor
      work and on memory, not on pixels).
  Series S renders at most 1280x720 at 2560x1440: larger renders run a title
  memory pool sized for Series S out at load.

Frame times: RX 6900 XT, PCIe 3.0, Ryzen 7 5800X3D, open world, uncapped.

Examples:
  ./play.sh                               play with the settings above
  ./play.sh VICTORY_FRAME_INTERVAL_MS=33  30 fps cap, even pacing
  ./play.sh VICTORY_WINDOW=               framed window

The first start after a new build or driver checks the shader translations
and makes the pipelines again (a few minutes) before the menus.
EOF
}
preset=${DETAIL:-}
name=${PROFILE:-}
for a in "$@"; do
  case "$a" in
    -h|--help) usage; exit 0;;
    DETAIL=*) preset=${a#DETAIL=};;
    PROFILE=*) name=${a#PROFILE=};;
    *=*) ;;
    *) echo "play.sh: not VAR=value: $a (./play.sh --help)" >&2; exit 2;;
  esac
done
detail "$preset" >/dev/null || { echo "play.sh: DETAIL=$preset: stock, high, medium, low or lowest" >&2; exit 2; }
profile "$name" >/dev/null || { echo "play.sh: PROFILE=$name: x" >&2; exit 2; }
mapfile -t details < <(profile "$name"; detail "$preset")
exec "$root/run.sh" play "${settings[@]%%|*}" "${details[@]}" "$@"
