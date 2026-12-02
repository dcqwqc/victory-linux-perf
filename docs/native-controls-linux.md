# Native controls on Linux

This optional profile combines contextual keyboard routing, raw mouse capture, ordered scrolling, controller association and startup prompt selection. It is an experimental community profile, not an official PC control scheme or completed gameplay acceptance.

## Start

Complete the normal [Linux setup](INSTALL-linux.md), then run:

    tools/play-native.sh

For an 8 GiB RDNA 2 card, an experimental starting point is:

    tools/play-native.sh --rdna2-8gb

The preset in config/native-rdna2-8gb.txt preserves the development profile’s rendering and memory flags without machine-specific paths. Command-line overrides are applied last. Rebuild shader translations after changing NAN_GUARD. Adjust output and memory budget for your hardware. This is not a measured performance guarantee. The wrapper does not change standard launcher defaults or install binaries.

## Bindings

Edit config/native-keys.contextual.txt. A plain key has gameplay actions before the vertical bar and menu actions after it. KEY@foot and KEY@vehicle override the gameplay route. Exclusive input validates live reloads and retains the last valid map.

WASD: movement or driving; Shift: sprint; Space: jump or handbrake; F: enter/exit; R: reload; Tab: radial menu; wheel: radial slots and contextual zoom; M: map; V: camera; Escape: menu/release; N: walk toggle; Right Alt: walk hold. The complete file is authoritative. Some title actions share underlying pad sources; presence in the map is not proof of in-game reachability.

The profile covers all 460 named actions in the recorded registry, two runtime meta-actions and 25 binding priorities. Unknown action IDs, action isolation and physical gameplay remain open. Run python3 tools/verify-native-profile.py to verify the checked-in map.

## Optional nested Weston compositor

For Wayland desktops, the Weston 15.0.1 patch adds relative-pointer transport, focus handling, a fixed nested canvas, cursor-shape protocol support, guest cursor hiding and host cursor restoration on release. This is optional; do not replace the system compositor.

Obtain pristine Weston 15.0.1 source from the upstream project. Install its build dependencies, Meson, Ninja, wayland-scanner and current wayland-protocols including cursor-shape-v1. Prepare and build a separate copy:

    tools/prepare-weston.sh /path/to/weston-15.0.1
    cd /path/to/weston-15.0.1
    meson setup build --prefix="$HOME/.local/opt/victory-weston" -Dbackend-wayland=true -Dbackend-drm=false -Dbackend-x11=false -Dbackend-headless=false -Drenderer-gl=true -Dxwayland=false -Dshell-desktop=true -Dshell-kiosk=false -Ddemo-clients=false -Dsimple-clients= -Dtools= -Dtests=false -Dpipewire=false -Dremoting=false
    meson compile -C build
    meson install -C build

From an existing Wayland session, start the installed Weston binary with LAB_NATIVE_POINTER=1 and LAB_FIXED_OUTPUT=1920x1080 and arguments --backend=wayland --renderer=gl --shell=desktop --width=1920 --height=1080 --socket=victory-nested --idle-time=0. In a separate terminal, set WAYLAND_DISPLAY=victory-nested for the native Wayland client and use its normal isolated launch path. Use the host cursor theme; no specific theme or machine path is required. Native Wine Wayland support and compositor integration are prerequisites. This is not a validated end-to-end installation.

The patch was checked against pristine Weston source and compared to the development source. The public integration has not completed physical input, cursor or gameplay acceptance. Prompt movies are selected initially and cached; they do not dynamically change for every action.

## Privacy and safety

Bring your own lawfully obtained files. No game assets, saves, generated glyph movies, runtime binaries, credentials, private paths or machine-specific service configuration are added by this integration. Keep the existing isolation and read-only source-data protections. Do not weaken them to work around an installation error. See [input acceptance](input-acceptance.md) for remaining tests.
