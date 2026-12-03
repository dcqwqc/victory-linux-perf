#!/usr/bin/env python3
# Adapted from ProjectLeonida/mandy (GPL-3.0-or-later), commit afb511541e902c9ed277d180f0b05faa5d9dcd9a.
"""Build Victory's PC and PlayStation prompt movies from the user's own GTA VI data.rpf.

The title has one Xbox Scaleform movie. Victory can serve an equivalent movie for
keyboard/mouse or PlayStation prompts when DirectStorage reads that movie. This
builder keeps the original movie's ActionScript, exports and class table, and
replaces only the 38 vector drawings.

Generated movies contain game-derived metadata and stay beside the local runtime.
They are deliberately not committed. The source data.rpf is opened read-only.

    python -I tools/prompt_glyph_movies.py --game /path/to/game --dest target/.../release
"""
import argparse
import glob
import hashlib
import json
import os
import sys

TOOLS = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(TOOLS)
sys.path.insert(0, TOOLS)
import pc_prompt_glyphs as pc  # noqa: E402
import ps_prompt_glyphs as ps  # noqa: E402

MOVIE_SIZE = 28148
MADE_BY = "tools/prompt_glyph_movies.py"
SETS = {
    "keyboard": ("pc_prompt_glyphs.gfx", "VICTORY_PC_GLYPHS"),
    "PlayStation": ("ps_prompt_glyphs.gfx", "VICTORY_PS_GLYPHS"),
}


def default_dest(repo=REPO):
    return os.path.join(repo, "target", "x86_64-pc-windows-msvc", "release")


def detect_pad_hint(pattern="/sys/class/input/js*/device/id/vendor"):
    """Identify a single Sony joystick, not a mixed or ambiguous device set."""
    paths = glob.glob(pattern)
    if len(paths) != 1:
        return ""
    try:
        with open(paths[0], encoding="ascii") as f:
            return "ps" if f.read().strip().lower() == "054c" else ""
    except (OSError, UnicodeError):
        return ""


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for block in iter(lambda: f.read(1 << 16), b""):
            h.update(block)
    return h.hexdigest()


def stamp_of(path):
    """The stamp left beside a movie we built, or None if absent or changed."""
    try:
        with open(path + ".stamp", encoding="utf-8") as f:
            stamp = json.load(f)
        if stamp.get("made_by") == MADE_BY and stamp.get("sha256") == sha256_file(path):
            return stamp
    except (OSError, ValueError, AttributeError):
        pass
    return None


def file_digest(h, path):
    """Adds a file's name, size and modification time to the build digest."""
    try:
        st = os.stat(path)
        h.update(("%s|%d|%d\n" % (os.path.abspath(path), st.st_size, st.st_mtime_ns)).encode("utf-8"))
    except OSError:
        h.update(("%s|missing\n" % os.path.abspath(path)).encode("utf-8"))


def inputs_digest(which, archive, pictures, style):
    h = hashlib.sha256((which + "|" + (style if which == "keyboard" else "") + "\n").encode("utf-8"))
    for name in ("pc_prompt_glyphs.py", "ps_prompt_glyphs.py", "prompt_glyph_movies.py"):
        with open(os.path.join(TOOLS, name), "rb") as f:
            h.update(hashlib.sha256(f.read()).digest())
    h.update(hashlib.sha256(ps.read_archive_movie(archive)).digest())
    if which == "keyboard" and pictures:
        h.update(b"pictures\n")
        for name in sorted(os.listdir(pictures)):
            if pc.NAME.search(name):
                file_digest(h, os.path.join(pictures, name))
    return h.hexdigest()


def build_keyboard(archive, pictures, style):
    base = ps.read_archive_movie(archive)
    pictures_by_slot = pc.read_folder(pictures) if pictures else pc.builtin(style=style)
    glyphs = pc.trace(pictures_by_slot)
    return pc.build_over(base, glyphs), "over the title's movie"


def build_playstation(archive, pictures=None, style="default"):
    return ps.build_over(ps.read_archive_movie(archive)), "over the title's movie"


def write_movie(path, data, stamp):
    """Atomically replace a generated movie and its provenance stamp."""
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path + ".tmp", "wb") as f:
        f.write(data)
    os.replace(path + ".tmp", path)
    with open(path + ".stamp.tmp", "w", encoding="utf-8", newline="\n") as f:
        json.dump(stamp, f, indent=1, sort_keys=True)
        f.write("\n")
    os.replace(path + ".stamp.tmp", path + ".stamp")


def remove_ours(path):
    for candidate in (path, path + ".stamp"):
        try:
            os.remove(candidate)
        except OSError:
            pass


def valid_movie(data):
    if len(data) != MOVIE_SIZE:
        raise ValueError("movie is %d bytes, not %d" % (len(data), MOVIE_SIZE))
    if not data.startswith(b"GFX*"):
        raise ValueError("movie has no GFX version 42 signature")
    if int.from_bytes(data[4:8], "little") != MOVIE_SIZE:
        raise ValueError("movie header does not declare %d bytes" % MOVIE_SIZE)
    if sorted(ps.exports_of(ps.read_tags(data)[0]).values()) != sorted(ps.GLYPHS):
        raise ValueError("movie does not export the expected glyph slots")


def build_one(which, game, dest, pictures, dirs, env, style):
    file, variable = SETS[which]
    if env.get(variable):
        return "left alone: %s is set" % variable
    target = os.path.join(dest, file)
    ours = stamp_of(target) if os.path.isfile(target) else None
    looked = [os.path.join(d, file) for d in dirs]
    theirs = [p for p in dict.fromkeys(looked + [target]) if os.path.isfile(p) and stamp_of(p) is None]
    if theirs:
        if ours is not None:
            remove_ours(target)
        return "left alone: an unstamped movie exists at %s" % theirs[0]
    if not game:
        raise ValueError("--game must name the folder containing data.rpf")
    archive = os.path.join(game, "data.rpf")
    if not os.path.isfile(archive):
        raise ValueError("%s does not exist" % archive)
    digest = inputs_digest(which, archive, pictures, style)
    if ours is not None and ours.get("inputs") == digest:
        return "up to date"
    if which == "keyboard":
        data, how = build_keyboard(archive, pictures, style)
    else:
        data, how = build_playstation(archive)
    valid_movie(data)
    write_movie(target, data, {
        "made_by": MADE_BY,
        "sha256": hashlib.sha256(data).hexdigest(),
        "inputs": digest,
        "built": how,
        "style": style if which == "keyboard" else "original PlayStation-style set",
        "pictures": "user-supplied" if which == "keyboard" and pictures else "built-in",
    })
    return "built (%s)" % how


def build_movies(game, dest=None, pc_pictures=None, dirs=None, env=None, log=print):
    """Build only the prompt sets requested by VICTORY_PROMPTS; never overwrite user movies."""
    dest = os.path.abspath(dest or default_dest())
    dirs = [dest] if dirs is None else dirs
    env = os.environ if env is None else env
    if pc_pictures and not os.path.isdir(pc_pictures):
        raise ValueError("%s is not a folder of pictures" % pc_pictures)
    mode = env.get("VICTORY_PROMPTS", "auto").strip().lower()
    if mode in ("xbox", "off", "none", "original"):
        selected = set()
    elif mode in ("pc", "keyboard", "mouse"):
        selected = {"keyboard"}
    elif mode in ("ps", "playstation", "dualsense", "dualshock"):
        selected = {"PlayStation"}
    elif mode == "auto":
        selected = set(SETS)
    else:
        selected = set()
    enabled = lambda name: env.get(name, "0").strip().lower() in ("1", "true", "yes", "on")
    style = "native" if enabled("VICTORY_NATIVE_INPUT") else "pc" if enabled("VICTORY_KBM_PC") or enabled("VICTORY_PC_CONTROLS") else "default"
    done = {}
    for which in SETS:
        if which not in selected:
            done[which] = "not requested"
            continue
        try:
            done[which] = build_one(which, game, dest, pc_pictures, dirs, env, style)
        except Exception as error:  # noqa: BLE001 - report one set without preventing the other
            # Do not let a stale generated movie survive a failed rebuild.
            target = os.path.join(dest, SETS[which][0])
            if stamp_of(target) is not None:
                remove_ours(target)
            done[which] = "failed: %s" % error
    built = [which for which, result in done.items() if result.startswith("built")]
    if built:
        log("prompt glyphs: %s in %s" % ("; ".join("%s movie %s" % (w, done[w]) for w in built), dest))
    for which, result in done.items():
        if result.startswith("failed"):
            log("prompt glyphs: %s was not built (%s); original Xbox prompts remain" %
                (which, result[len("failed: "):]))
    return done


def main(argv):
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--game", help="the game folder containing data.rpf")
    ap.add_argument("--detect-pad", action="store_true", help="print a Sony joystick hint, if unambiguous")
    ap.add_argument("--pc-glyphs", help="a folder of your own pictures for the keyboard set")
    ap.add_argument("--dest", help="where to write the movies (default: target/x86_64-pc-windows-msvc/release)")
    ap.add_argument("--verbose", action="store_true", help="also say what was left unchanged")
    args = ap.parse_args(argv)
    if args.detect_pad:
        print(detect_pad_hint())
        return 0
    if not args.game:
        ap.error("--game is required to build movies")
    done = build_movies(args.game, args.dest, args.pc_glyphs)
    if args.verbose:
        for which, result in done.items():
            print("%s: %s" % (which, result))
    return 1 if any(result.startswith("failed") for result in done.values()) else 0


if __name__ == "__main__":
    sys.stdout.reconfigure(errors="replace")
    sys.exit(main(sys.argv[1:]))
