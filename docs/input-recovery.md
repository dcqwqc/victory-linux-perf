# Input recovery — 2026-12-02

The combined candidate 0254ef2 was rejected after the player reported no working keys. The recovery branch starts from 61704e3, which retains the preceding renderer, GameInput and user-association behavior. It preserves raw event forwarding, adds contextual bindings, releases held translated sources before new context lookup, resets held movement at menu/map/wheel entry, and requests focus-loss neutralization. Direct mouse mode and optical context classification remain present.

The exclusive route is not used in this branch. Its suppression of raw events is a plausible contributor to the regression, not a confirmed sole cause. The larger user/device-association changes from the rejected branch are deliberately excluded.

Eleven tests ran successfully on the exact extracted keyboard implementation, including its relay and translate functions, with a synthetic event buffer and tracing disabled. This proves raw press and release delivery when no image is available, not actual game input acceptance. Windows-target build and deployment are not verified. The current running rollback executable is unchanged.

The optional bounded input audit requires VICTORY_INPUT_AUDIT to identify a writable session-local file; it is not enabled in the current runtime. The Tab profile patch is staged for separate evaluation. Hammer interaction remains unverified and the live profile is unchanged.
