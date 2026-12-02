# Input prompt glyphs

Victory can replace the input-icon library with locally generated keyboard or
PlayStation-style vector icons. The game archive is never modified. The
generators preserve the original movie's class table, exports and ActionScript.
Generated movies contain game-derived data and must never be published.

Set VICTORY_PROMPTS=auto, pc, ps or xbox before launching. The standard Linux
run script defaults to auto. The executable itself defaults to xbox unless
explicitly configured. Auto uses the last meaningful input observed before the first
movie load: a new keyboard/mouse press or deliberate mouse motion selects PC,
even if a controller is connected. With no observed input, auto falls back
to device presence (PC without a pad, Xbox with a pad). A connected pad
uses PlayStation instead of Xbox when VICTORY_PROMPT_PAD=ps. Releases,
small analog jitter and simultaneous device activity do not switch family. On Linux the launcher sets this hint automatically when
exactly one joystick reports Sony vendor ID 054c. XInput does not expose the
real controller manufacturer; ambiguous or translated devices need a manual
ps override. The library is cached, so
changing devices or layout after the first movie load still requires restarting the game. This is not live glyph switching. Missing or invalid
movies, unknown modes and unmatched archive reads leave the original intact.

Run the generator manually with:

    python3 -I tools/prompt_glyph_movies.py --game /path/to/game --dest /path/to/executable-directory

Set VICTORY_NATIVE_INPUT=1 for the default native action bindings,
VICTORY_KBM_PC=1 for the PC stand-in table, or neither for keyboard-only
fallback. The PC glyphs represent fixed default bindings, not context-dependent
actions or live custom remapping. In the PC stand-in layout, the scroll wheel
also drives D-pad up/down; the arrow keys still work. The L-stick press glyph
shows Ctrl, and the B glyph shows R. Contextual actions that share one Xbox
button glyph cannot be distinguished by the fixed movie alone. VICTORY_PC_GLYPHS and VICTORY_PS_GLYPHS can
point to explicit movie files. Custom PNG sets can be passed via --pc-glyphs.
The builder preserves unstamped user movies.

The runtime checks the archive basename, source offset and size, inflated length,
GFX header and export marker before substituting. Other reads are unaffected.
This is experimental and tied to the supported archive layout.

## Tests

    python3 -m unittest discover -s tests -p 'test_*prompt_glyph*.py'
    cargo test -p victory-hle glyphs::tests
    cargo xtask policy

## Attribution

The Python geometry, vector tracing and rendering tools and their original tests
are adapted from [ProjectLeonida/mandy](https://github.com/ProjectLeonida/mandy),
commit afb511541e902c9ed277d180f0b05faa5d9dcd9a, under GPL-3.0. Victory-specific
changes include input layouts, build orchestration, runtime integration and
tests. See LICENSE. No game drawings or generated movies are included.

## Runtime verification

Use the native UI rather than a second desktop overlay. The current GFX
library contains cached one-frame sprites, so dynamic action-aware glyphs
require a verified UI integration point in the title, not a second archive
read. InputIconV2's initializePress/initializeHold paths and device suffix
selection are candidates, but no runtime hook is assumed here.

Before deploying input changes on a Linux test host, verify the following under both
Series S and Series X with identical output and runtime flags:

- Start with a connected pad, press a keyboard key before movie load, and
  check the selected family; repeat with controller input and explicit modes.
- Hold movement, edit/remove its binding, press another key to reload the
  configuration, release movement, and confirm the original axis clears.
- Scroll the map or weapon wheel, Alt-Tab, and confirm all wheel and cursor
  state is neutral before refocus. Test both mouse buttons and simultaneous
  keys. Do not compare screenshots from different render profiles.
- Capture actual HUD prompts in play, vehicle, map and pause contexts, and
  record frame times with the performance agent before and after the patch.

No archive writes, proprietary assets, new background input capture or
renderer settings are needed for these checks.
