#!/usr/bin/env python3
"""Testes do CLI uiux (stdlib unittest, sem dependências)."""
import importlib.machinery
import importlib.util
import json
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
SCRIPT = HERE / "uiux"
loader = importlib.machinery.SourceFileLoader("uiux_cli", str(SCRIPT))
spec = importlib.util.spec_from_loader("uiux_cli", loader)
uiux = importlib.util.module_from_spec(spec)
loader.exec_module(uiux)


class ColorContrastTests(unittest.TestCase):
    def test_hex_and_ratio(self):
        self.assertAlmostEqual(uiux.contrast_ratio("#000000", "#ffffff"), 21.0, places=2)
        self.assertAlmostEqual(uiux.contrast_ratio("#ffffff", "#000000"), 21.0, places=2)

    def test_gray_777_on_white_borderline(self):
        r = uiux.contrast_ratio("#777777", "#ffffff")
        self.assertAlmostEqual(r, 4.48, places=2)
        self.assertLess(r, 4.5)

    def test_rgb_hsl_and_alpha(self):
        self.assertAlmostEqual(uiux.contrast_ratio("rgb(0,0,0)", "rgb(255,255,255)"), 21.0, places=1)
        self.assertAlmostEqual(uiux.contrast_ratio("hsl(0, 0%, 0%)", "#fff"), 21.0, places=1)
        # preto 50% sobre branco -> cinza ~127.5
        blended = uiux.contrast_ratio("rgba(0,0,0,0.5)", "#ffffff")
        self.assertGreater(blended, 3.5)
        self.assertLess(blended, 6.0)

    def test_invalid_color(self):
        self.assertIsNone(uiux.parse_color("nao-e-cor"))
        with self.assertRaises(ValueError):
            uiux.contrast_ratio("bad", "#fff")

    def test_named(self):
        self.assertAlmostEqual(uiux.contrast_ratio("black", "white"), 21.0, places=1)


class TokenTests(unittest.TestCase):
    def test_simple_tokens(self):
        data = {
            "colors": {"bg": "#101215", "text": "#eef1f5", "text-muted": "#a6afbc"},
            "spacing": {"s": 8, "odd": 5},
            "dimensions": {"target-min": 24, "control-small-height": 20},
            "contrastPairs": [{"fg": "text", "bg": "bg", "min": 4.5},
                              {"fg": "text-muted", "bg": "bg", "min": 4.5}],
        }
        tk = uiux.extract_tokens(data)
        self.assertIn("text", tk["color_map"])
        self.assertIn("bg", tk["color_map"])
        results, errors = uiux.evaluate_pairs(uiux.normalize_pairs(tk["pairs"]), tk["colors"], tk["color_map"])
        self.assertEqual(errors, [])
        self.assertEqual(len(results), 2)
        self.assertTrue(all(r["pass"] for r in results))

    def test_dtcg_tokens(self):
        data = {
            "color": {
                "bg": {"$type": "color", "$value": "#000000"},
                "text": {"$type": "color", "$value": "#ffffff"},
            },
            "contrastPairs": [{"fg": "text", "bg": "bg"}],
        }
        tk = uiux.extract_tokens(data)
        self.assertIn("text", tk["color_map"])
        results, errors = uiux.evaluate_pairs(uiux.normalize_pairs(tk["pairs"]), tk["colors"], tk["color_map"])
        self.assertEqual(errors, [])
        self.assertAlmostEqual(results[0]["ratio"], 21.0, places=1)

    def test_unresolved_pair(self):
        tk = uiux.extract_tokens({"colors": {"bg": "#000"}})
        results, errors = uiux.evaluate_pairs([{"fg": "text", "bg": "bg"}], tk["colors"], tk["color_map"])
        self.assertEqual(results, [])
        self.assertEqual(len(errors), 1)

    def test_auto_pairs(self):
        tk = uiux.extract_tokens({"colors": {"bg": "#000", "text": "#fff", "surface": "#111", "accent": "#888"}})
        pairs = uiux.auto_pairs(tk["colors"], tk["color_map"])
        names = {(p["fg"], p["bg"]) for p in pairs}
        self.assertIn(("text", "bg"), names)
        self.assertIn(("text", "surface"), names)
        self.assertNotIn(("bg", "bg"), names)


class ScanTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)
        (self.root / "src").mkdir()
        (self.root / "src" / "view.rs").write_text("\n".join([
            'let c = "#ff00aa";',
            'let ok = "Texto com ...";',
            'let err = "Something went wrong";',
            'let p = px(13.0);',
            'let okp = px(12.0);',
            'let d = Duration::from_millis(700); // animation',
            'let e = "🚀";',
            'let body = "ok";',
        ]) + "\n", encoding="utf-8")
        (self.root / "src" / "theme.rs").write_text('const BG: &str = "#101010";\n', encoding="utf-8")
        cfg = uiux.default_config()
        cfg["scan"]["ignoreFiles"] = ["**/theme.rs"]
        self.cfg = cfg

    def tearDown(self):
        self.tmp.cleanup()

    def test_scan_checks(self):
        files = [self.root / "src" / "view.rs", self.root / "src" / "theme.rs"]
        findings, stats = uiux.scan_source(files, self.cfg, self.root,
                                           {"color", "px", "duration", "emoji", "copy"})
        rules = {f["rule"] for f in findings}
        self.assertIn("color-hardcoded", rules)
        self.assertIn("copy-ellipsis", rules)
        self.assertIn("copy-generic", rules)
        self.assertIn("px-off-grid", rules)
        self.assertIn("duration-long", rules)
        self.assertIn("emoji-icon", rules)
        # theme.rs ignorado para cor hardcoded
        color_files = {f["file"] for f in findings if f["rule"] == "color-hardcoded"}
        self.assertEqual(color_files, {"src/view.rs"})
        # px(12.0) não aparece
        px_vals = [f["value"] for f in findings if f["rule"] == "px-off-grid"]
        self.assertEqual(px_vals, ["px(13.0)"])

    def test_scan_json_and_cli(self):
        cfg_path = self.root / ".uiux.json"
        cfg_path.write_text(json.dumps(self.cfg), encoding="utf-8")
        import io
        from contextlib import redirect_stdout
        old_cwd = Path.cwd()
        try:
            import os
            os.chdir(self.root)
            out = io.StringIO()
            with redirect_stdout(out):
                code = uiux.main(["scan", "--json", "src"])
            self.assertEqual(code, 2)
            payload = json.loads(out.getvalue())
            self.assertGreater(payload["summary"]["total"], 0)
            self.assertEqual(payload["command"], "scan")
            out = io.StringIO()
            with redirect_stdout(out):
                code = uiux.main(["inventory", "--json", "src"])
            self.assertEqual(code, 0)
            inv = json.loads(out.getvalue())
            self.assertIn("font_families", inv)
            self.assertEqual(inv["command"], "inventory")
        finally:
            os.chdir(old_cwd)

    def test_contrast_cli_pair(self):
        import io
        from contextlib import redirect_stdout
        out = io.StringIO()
        with redirect_stdout(out):
            code = uiux.main(["contrast", "--fg", "#000", "--bg", "#fff", "--json"])
        self.assertEqual(code, 0)
        payload = json.loads(out.getvalue())
        self.assertTrue(payload["results"][0]["pass"])
        out = io.StringIO()
        with redirect_stdout(out):
            code = uiux.main(["contrast", "--fg", "#777", "--bg", "#fff"])
        self.assertEqual(code, 1)

    def test_tokens_cli_warnings_and_contrast(self):
        import io
        from contextlib import redirect_stdout
        tok = self.root / "tokens.json"
        tok.write_text(json.dumps({
            "colors": {"bg": "#000000", "text": "#ffffff", "muted": "#666666"},
            "spacing": {"s": 8, "odd": 5},
            "dimensions": {"target-min": 16},
            "contrastPairs": [{"fg": "text", "bg": "bg", "min": 4.5},
                              {"fg": "muted", "bg": "bg", "min": 4.5}],
        }), encoding="utf-8")
        out = io.StringIO()
        with redirect_stdout(out):
            code = uiux.main(["tokens", "--file", str(tok), "--json"])
        self.assertEqual(code, 1)  # muted falha contraste
        payload = json.loads(out.getvalue())
        self.assertTrue(any("spacing" in w for w in payload["warnings"]))
        self.assertTrue(any("abaixo de 24" in w for w in payload["warnings"]))
        self.assertTrue(any("contraste" in e for e in payload["errors"]))


if __name__ == "__main__":
    unittest.main()
