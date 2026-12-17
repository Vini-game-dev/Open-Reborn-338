"""Tests for tools/design_qc.py: /usr/bin/python3 -m unittest tools/design_qc_test.py

The gate must stay green on the real repo and RED on a bad fixture: low text
contrast, a target shrunk below the floor, a target outside the panel and a
blank or wrong-size screenshot.
"""
import json
import os
import re
import shutil
import struct
import subprocess
import sys
import tempfile
import unittest
import zlib

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import design_qc  # noqa: E402

FILES = ["crates/orb-ui/src/palette.rs", "crates/orb-ui/src/layout.rs",
         "crates/orb-ui/src/menu.rs", "crates/orb-ui/src/app.rs",
         "crates/orb-ui/src/skin/table.rs", "assets/ui/layout.tsv"]


def write_png(path, w, h, rgb):
    def chunk(kind, data):
        c = kind + data
        return struct.pack(">I", len(data)) + c + struct.pack(">I", zlib.crc32(c))
    raw = b"".join(b"\x00" + bytes(rgb) * w for _ in range(h))
    with open(path, "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n")
        f.write(chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0)))
        f.write(chunk(b"IDAT", zlib.compress(raw)))
        f.write(chunk(b"IEND", b""))


class DesignQc(unittest.TestCase):
    def fixture(self):
        root = tempfile.mkdtemp(prefix="design-qc-fixture-")
        self.addCleanup(shutil.rmtree, root, True)
        for rel in FILES:
            dst = os.path.join(root, rel)
            os.makedirs(os.path.dirname(dst), exist_ok=True)
            shutil.copy(os.path.join(design_qc.ROOT, rel), dst)
        return root

    def edit(self, root, rel, old, new):
        path = os.path.join(root, rel)
        with open(path, encoding="utf-8") as f:
            src = f.read()
        self.assertIn(old, src)
        with open(path, "w", encoding="utf-8") as f:
            f.write(src.replace(old, new, 1))

    def test_repo_real_verde(self):
        _, failures = design_qc.check(design_qc.ROOT)
        self.assertEqual(failures, [])

    def test_contraste_baixo_reprova(self):
        root = self.fixture()
        # INK_DIM almost equal to BG: ratio near 1:1
        self.edit(root, "crates/orb-ui/src/palette.rs",
                  "INK_DIM: Color32 = Color32::from_rgb(0x9a, 0xa7, 0xb8)",
                  "INK_DIM: Color32 = Color32::from_rgb(0x22, 0x26, 0x2e)")
        _, failures = design_qc.check(root)
        self.assertTrue(any("INK_DIM" in f for f in failures), failures)

    def test_alvo_encolhido_reprova(self):
        root = self.fixture()
        with open(os.path.join(root, "assets/ui/layout.tsv"),
                  encoding="utf-8") as f:
            lines = f.readlines()
        for i, line in enumerate(lines):
            parts = line.rstrip("\n").split("\t")
            if len(parts) >= 8 and parts[2] == "toggle" and parts[7] == "7":
                parts[7] = "3"  # below the floor of 7 units
                lines[i] = "\t".join(parts) + "\n"
                break
        else:
            self.fail("no toggle of height 7 in the layout")
        with open(os.path.join(root, "assets/ui/layout.tsv"), "w",
                  encoding="utf-8") as f:
            f.writelines(lines)
        _, failures = design_qc.check(root)
        self.assertTrue(any("floor" in f for f in failures), failures)

    def test_alvo_fora_do_painel_reprova(self):
        root = self.fixture()
        path = os.path.join(root, "assets/ui/layout.tsv")
        with open(path, encoding="utf-8") as f:
            lines = f.readlines()
        for i, line in enumerate(lines):
            parts = line.rstrip("\n").split("\t")
            if len(parts) >= 8 and parts[2] == "toggle":
                parts[4] = "9999"  # x far beyond the panel width (624)
                lines[i] = "\t".join(parts) + "\n"
                break
        else:
            self.fail("no toggle in the layout")
        with open(path, "w", encoding="utf-8") as f:
            f.writelines(lines)
        _, failures = design_qc.check(root)
        self.assertTrue(any("outside the panel" in f for f in failures), failures)

    def test_contagem_kinds_display_only_select_e_clicaveis(self):
        # Kind-by-kind audit against the real input: INDICATOR_KINDS is
        # exactly the display-only arm of `control` in controller.rs
        # (area/steps/display/led/meter/modview/label/kit/lcd return
        # false with no hit) — `steps` (48) is only the step figure and
        # does not count. If a new display-only kind enters the layout or
        # leaves the arm, this test fails instead of the gate counting a
        # phantom target.
        with open(os.path.join(design_qc.ROOT,
                               "crates/orb-ui/src/controller.rs"),
                  encoding="utf-8") as f:
            src = f.read()
        m = re.search(r'((?:"\w+"\s*\|\s*)+"\w+")\s*=> false,', src)
        self.assertIsNotNone(m, "display-only arm not found in controller.rs")
        display_only = set(re.findall(r'"(\w+)"', m.group(1)))
        # kitstrip is in the display-only arm only as a fallback: the
        # kit_strip strip is clickable (the earlier arm, opens the kit
        # list) and counts as geometry in design_qc, not an indicator.
        self.assertEqual(design_qc.INDICATOR_KINDS,
                         display_only - {"kitstrip"})
        # select is a hit area and counts per cell: 808 legend 12 + upper 5
        # select é hit area e conta por célula: 808 legend 12 + upper 5
        # (slots 3..7) + 909 legend 12 + names 12 (open=1) = 41.
        # wind/chanled/sololed/stepled are clickable despite looking like
        # indicators: 4 + 5 + 44 + 32 = 85. The whole per-kind count is
        # locked (668): every counted kind has an input arm in
        # controller.rs (knob/lfoknob/slider/fader/repeat/wind/chanled/
        # ccompkey/sololed/lfomode/stepled/switch/toggle/radio/trigger/
        # grid/hswitch/vswitch) plus the select cells.
        esperado = {"ccompkey": 4, "chanled": 5, "fader": 14, "grid": 60,
                    "hswitch": 2, "knob": 189, "lfoknob": 20, "lfomode": 10,
                    "radio": 9, "repeat": 20, "select": 41, "slider": 12,
                    "sololed": 44, "stepled": 32, "switch": 1, "toggle": 136,
                    "trigger": 58, "vswitch": 7, "wind": 4}
        self.assertTrue(esperado.keys().isdisjoint(design_qc.INDICATOR_KINDS))
        report, failures = design_qc.check(design_qc.ROOT)
        self.assertEqual(failures, [])
        por_kind = report["alvos"]["por_kind"]
        self.assertEqual(por_kind, esperado)
        self.assertNotIn("steps", por_kind)
        self.assertEqual(report["alvos"]["interativos"], 668)
        self.assertEqual(sum(por_kind.values()),
                         report["alvos"]["interativos"])
        self.assertEqual([t["abaixo_de_24pt"] for t in report["tamanhos"]],
                         [668, 651, 368])
        self.assertEqual([t["total"] for t in report["tamanhos"]],
                         [668, 668, 668])

    def run_gate(self, *args):
        script = os.path.join(design_qc.ROOT, "tools", "design_qc.py")
        return subprocess.run([sys.executable, script, *args],
                              capture_output=True, text=True)

    def test_json_stdout_valido(self):
        # --json: stdout is only JSON (pipe into json.tool), verdict on stderr.
        proc = self.run_gate("--json")
        self.assertEqual(proc.returncode, 0, proc.stderr)
        self.assertNotIn("design-qc:", proc.stdout)
        self.assertIn("design-qc: green", proc.stderr)
        tool = subprocess.run([sys.executable, "-m", "json.tool"],
                              input=proc.stdout, capture_output=True,
                              text=True)
        self.assertEqual(tool.returncode, 0, tool.stderr)
        self.assertEqual(json.loads(proc.stdout)["falhas"], [])

    def test_json_com_falha_stdout_valido(self):
        root = self.fixture()
        self.edit(root, "crates/orb-ui/src/palette.rs",
                  "INK_DIM: Color32 = Color32::from_rgb(0x9a, 0xa7, 0xb8)",
                  "INK_DIM: Color32 = Color32::from_rgb(0x22, 0x26, 0x2e)")
        proc = self.run_gate("--root", root, "--json")
        self.assertEqual(proc.returncode, 1)
        self.assertNotIn("design-qc:", proc.stdout)
        self.assertIn("FAILED", proc.stderr)
        self.assertTrue(json.loads(proc.stdout)["falhas"])

    def test_screenshot_branco_e_tamanho_errado_reprovam(self):
        shots = tempfile.mkdtemp(prefix="design-qc-shots-")
        self.addCleanup(shutil.rmtree, shots, True)
        write_png(os.path.join(shots, "menor.png"), 536, 485, (255, 255, 255))
        write_png(os.path.join(shots, "medio.png"), 100, 100, (255, 255, 255))
        # maior.png missing on purpose
        _, failures = design_qc.check(design_qc.ROOT, shots)
        text = " | ".join(failures)
        self.assertIn("blank", text)
        self.assertIn("expected 624x798", text)
        self.assertIn("missing", text)


if __name__ == "__main__":
    unittest.main()
