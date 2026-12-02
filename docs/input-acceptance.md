# Input integration acceptance

## Candidate

- Branch: fix/input-complete-20261202
- Base integration: 4b74ad6
- Contextual input integration: 129a468
- Prompt-family selection: a528aa6
- Prompt-selection documentation: b746053
- Walk-modifier key-repeat guard: d187562

This candidate combines the current rendering integration with the later contextual keyboard, mouse, radial-scroll, controller-association, and prompt-selection work. It does not replace the ordinary key profile or enable live glyph switching.

## Automated verification

- Windows target test binaries compile with cargo xwin test --no-run --offline --locked --profile diag -p victory-hle -p victory-loader --target x86_64-pc-windows-msvc.
- victory-hle: 185 passed, 0 failed, 2 ignored. Two environment-specific tests were filtered:
  - modules::net::tests::only_loopback_is_reachable: the available Wine ws2_32.dll does not expose WSAConnectByList.
  - modules::xgamesave::tests::a_kept_blob_past_the_link_limit_is_copied: this test requires Windows NTFS hard-link-limit semantics; the available Linux NTFS driver does not enforce the same limit.
- victory-loader: 80 passed, 0 failed.
- Prompt-glyph Python tests: 31 passed.
- Profile validation: 120 binding entries; all 460 named title actions are covered; 2 runtime meta-actions; 25 primary binding priorities verified.
- Changed Rust files pass rustfmt --check; git diff --check passes.
- The HLE, loader, and Windows test-binary results above predate the WalkModifier implementation and its key-repeat guard. Rebuild the Windows test binaries and rerun both suites after the active gameplay session before promotion.

The two filtered tests are platform-environment limitations, not passing tests. They still require verification on native Windows/NTFS.

## Implemented and covered

- Context-specific key routing and stable ownership through key release.
- Release of the original translated pad source after a live binding removal or remap.
- Raw-key fallback when a mapped title action has no pad-source record.
- Mouse wheel de-duplication, high-resolution notch accumulation, discrete radial-sector scrolling, and context-aware scope/map zoom.
- Clearing menu and radial integrators when native mouse capture is lost.
- Physical controller association with the offline signed-in user.
- Initial prompt-family selection from meaningful keyboard, mouse, or controller activity before the first prompt movie is loaded. Releases, idle jitter, and simultaneous activity do not switch the selected family.

Prompt movies remain cached for the process lifetime. This is initial family selection, not live per-action glyph switching.

## Runtime acceptance still required

The full victory executable has not yet been rebuilt from this final branch, and the candidate has not been installed or deployed. Tachibana currently has an active GTA runtime, so it must not be hot-swapped or restarted during gameplay.

After the active session exits, build the full victory executable from this branch, deploy it through the normal isolated test path, then verify:

1. With a controller connected, press keyboard/mouse before the first prompt movie loads and confirm the PC family is selected. Repeat with controller-first input and explicit prompt overrides.
2. Hold movement, remove or remap its binding, reload the profile, release the key, and confirm the original axis returns to neutral.
3. Test discrete wheel notches in the weapon/radial wheel and map zoom, including high-resolution wheel packets and direction reversals.
4. Alt-Tab during menu, map, and radial input; confirm all latched input is neutral before refocus.
5. Check on-foot, vehicle, map, and pause-menu controls, then capture frame-time and input-latency measurements.

Do not promote the profile to the global default or describe physical gameplay acceptance as complete until these checks pass.

## Release ownership follow-up — 2026-12-02

The prior full supported-suite receipt (185 HLE and 80 loader passes, two ignored and two filtered HLE tests) predates the final release-path correction. Translated releases now run before interpretation of the current remapped action; walk-hold ownership is tracked per physical key, independently of the walk toggle. Releasing one hold no longer clears another hold or the toggle. Changed Rust files pass rustfmt and git diff --check.

Three host-native regression tests built from the actual extracted WalkModifier and held-source functions passed: original source neutralization after remap, independent walk holds/toggle, and overlapping movement axes. Receipt and source digest: diagnostics/render-correctness-20261201/input-release-proof/. This is a focused state-machine check, not a build of the full Windows runtime.

The live isolated latest launcher (not the older gta-vi-session.service) owns nov30-build/build.lock. The game volume is mounted, but home has less than the existing 12 GiB minimum build guard. Preserve the active runtime and do not bypass the lock or disk-space guard. Full candidate compile, checksum, complete regression run, deployment, independent review, and physical gameplay acceptance remain outstanding.
