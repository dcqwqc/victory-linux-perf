# Input integration acceptance

## Candidate

- Branch: fix/input-complete-20261202
- Rendering integration base: 4b74ad6
- Contextual keyboard and mouse integration: 129a468
- Prompt-family selection: a528aa6
- Prompt-selection documentation: b746053
- Walk modifier and remap-release handling: 56224a6
- Walk-toggle key-repeat guard: d187562

The branch is pushed to the personal GitHub remote. It combines the current rendering integration with contextual keyboard ownership, mouse and radial scrolling, controller association, and activity-based initial prompt selection. It does not replace the ordinary key profile or enable live per-action glyph switching.

## Checks on the current branch

- Prompt generator self-tests pass for both PlayStation and PC assets.
- Prompt-glyph Python unit tests: 31 passed.
- Isolated glyph selection tests: 3 passed.
- Profile validation: 120 binding entries; all 460 named title actions covered; 2 runtime meta-actions; 25 primary binding priorities verified.
- Changed Rust files pass rustfmt --check; git diff --check passes.

## Previous Windows test baseline

These results were collected before the WalkModifier implementation and its final key-repeat guard. They are useful baseline evidence, not verification of the current HEAD.

- Windows test binaries compiled for x86_64-pc-windows-msvc.
- victory-hle: 185 passed, 0 failed, 2 ignored. Two environment-specific tests were filtered:
  - modules::net::tests::only_loopback_is_reachable: the available Wine ws2_32.dll does not expose WSAConnectByList.
  - modules::xgamesave::tests::a_kept_blob_past_the_link_limit_is_copied: this test requires Windows NTFS hard-link-limit semantics; the available Linux NTFS driver does not enforce the same limit.
- victory-loader: 80 passed, 0 failed.

Rebuild the Windows test binaries and rerun both suites after the active gameplay session before promotion. The two filtered tests still require native Windows/NTFS verification.

## Implemented

- Context-specific key routing and stable ownership through key release.
- Release of the original translated pad source after a live binding removal or remap.
- Raw-key fallback when a mapped title action has no pad-source record.
- Walk toggle and hold modifiers with independent ownership and repeat-safe key handling.
- Mouse wheel de-duplication, high-resolution notch accumulation, discrete radial-sector scrolling, and context-aware scope/map zoom.
- Clearing menu and radial integrators when native mouse capture is lost.
- Physical controller association with the offline signed-in user.
- Initial prompt-family selection from meaningful keyboard, mouse, or controller activity before the first prompt movie is loaded. Releases, idle jitter, and simultaneous activity do not switch the selected family.

Prompt movies remain cached for the process lifetime. This is initial family selection, not live per-action glyph switching.

## Runtime acceptance still required

The full victory executable has not yet been rebuilt from the current branch, and the candidate has not been installed or deployed. Tachibana currently has an active GTA runtime, so it must not be hot-swapped or restarted during gameplay.

After the active session exits, rebuild the full victory executable from this branch, rerun the Windows test suites, deploy through the normal isolated test path, then verify:

1. With a controller connected, press keyboard/mouse before the first prompt movie loads and confirm the PC family is selected. Repeat with controller-first input and explicit prompt overrides.
2. Hold movement, remove or remap its binding, reload the profile, release the key, and confirm the original axis returns to neutral.
3. Hold the walk-toggle key through key-repeat and confirm it toggles only once per physical press. Verify independent walk-hold keys.
4. Test discrete wheel notches in the weapon/radial wheel and map zoom, including high-resolution wheel packets and direction reversals.
5. Alt-Tab during menu, map, and radial input; confirm all latched input is neutral before refocus.
6. Check on-foot, vehicle, map, and pause-menu controls, then capture frame-time and input-latency measurements.

Do not promote the profile to the global default or describe physical gameplay acceptance as complete until these checks pass.

## Combined input-session candidate, 2026-12-02

Integrates the contextual input branch with direct mouse mode and optical-camera routing. Movement and held button sources now release when entering a menu, map, or radial wheel, preserving only the actual held wheel opener. Native Esc releases capture; window deactivation and cancellation also release it. Ctrl and RightCtrl use their existing foot-specific duck priority. Inactive actions no longer qualify for raw-key fallback.

The staged rockstar-tab-interaction.patch adds quick-equip and pickup fallbacks to the existing on-foot Tab binding without replacing the wheel opener. It is not applied to the live profile. The hammer prompt's exact active action is unverified, so the profile is a test candidate, not an accepted pickup fix.

Thirteen extracted keyboard helper tests and three extracted direct-motion tests passed. These include strict context routing, release ownership, radial/menu transition neutralization, and validation of the staged full key profile. The full Windows executable and physical gameplay have not been tested from this combined branch. No restart or hot swap was performed.

## Gameplay rejection and rollback — 2026-12-02

The deployed combined candidate 0254ef2 (SHA256 d751cc54df904fdca2061ac4ff43ea78c94a34531cc0b1bedfe20c6c21a97842) was rejected after the player reported no working keys. Passing helper tests and successful compilation did not establish runtime input acceptance. Exclusive keyboard ownership may swallow events when translation fails; the live logs lack the action-level evidence needed to establish the exact cause. Do not promote this candidate.

Restored the preceding 05e0138 executable (SHA256 476d8b9be522732912780687a332932897fe94ad436bc006cbf2aac6ab17c654) and its matching key profile. Confirmed running executable identity and mapped workspace 2. Gameplay confirmation remains pending. Save snapshots before and after stopping the rejected build passed integrity checks. No save rollback was performed. The binocular, menu, crouch, and interaction fixes from the rejected build are no longer deployed.
