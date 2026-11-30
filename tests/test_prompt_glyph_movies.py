"""Game-free integration tests for the local prompt generator."""
import hashlib
from pathlib import Path
import sys
import tempfile
import unittest
import zlib

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools"))
import prompt_glyph_movies as movies
import ps_prompt_glyphs as ps


class Generator(unittest.TestCase):
    def test_build_cache_overrides_and_invalid_archive(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            game, dest = root / "game", root / "output"
            game.mkdir()
            archive = game / "data.rpf"
            # Original synthetic geometry and class table, no game data.
            base = ps.pad_movie(ps.build(), movies.MOVIE_SIZE)
            packed = zlib.compress(base)
            with archive.open("wb") as f:
                f.seek(0x117d7000)
                f.write(packed)
            env = {"VICTORY_PROMPTS": "auto", "VICTORY_NATIVE_INPUT": "1"}
            first = movies.build_movies(str(game), str(dest), env=env, log=lambda _: None)
            self.assertTrue(all(v.startswith("built") for v in first.values()), first)
            keyboard = dest / "pc_prompt_glyphs.gfx"
            playstation = dest / "ps_prompt_glyphs.gfx"
            for path in (keyboard, playstation):
                movies.valid_movie(path.read_bytes())
                stamp = movies.stamp_of(str(path))
                self.assertEqual(stamp["sha256"], hashlib.sha256(path.read_bytes()).hexdigest())
            self.assertEqual(ps.read_archive_movie(str(archive)), base)
            second = movies.build_movies(str(game), str(dest), env=env, log=lambda _: None)
            self.assertEqual(set(second.values()), {"up to date"})
            self.assertEqual(movies.stamp_of(str(keyboard))["style"], "native")
            # Switch to a distinct layout and preserve the PlayStation cache.
            third = movies.build_movies(str(game), str(dest), env={"VICTORY_PROMPTS": "auto", "VICTORY_KBM_PC": "1"}, log=lambda _: None)
            self.assertTrue(third["keyboard"].startswith("built"), third)
            self.assertEqual(third["PlayStation"], "up to date")
            self.assertEqual(movies.stamp_of(str(keyboard))["style"], "pc")
            # A user-supplied movie is not overwritten or removed.
            keyboard.write_bytes(b"user movie")
            archive.write_bytes(b"invalid")
            last = movies.build_movies(str(game), str(dest), env=env, log=lambda _: None)
            self.assertTrue(last["keyboard"].startswith("left alone"), last)
            self.assertEqual(keyboard.read_bytes(), b"user movie")
            self.assertTrue(last["PlayStation"].startswith("failed"), last)
            self.assertFalse(playstation.exists())

    def test_sony_hint(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            pattern = str(root / "js*" / "vendor")
            self.assertEqual(movies.detect_pad_hint(pattern), "")
            one = root / "js0"
            one.mkdir()
            (one / "vendor").write_text("054C\n")
            self.assertEqual(movies.detect_pad_hint(pattern), "ps")
            two = root / "js1"
            two.mkdir()
            (two / "vendor").write_text("045e")
            self.assertEqual(movies.detect_pad_hint(pattern), "")
            (one / "vendor").unlink()
            self.assertEqual(movies.detect_pad_hint(pattern), "")


if __name__ == "__main__":
    unittest.main()
