#!/usr/bin/env python3
"""Gate de design QC do Reborn 338 (item 8): contraste medido, alvo mínimo calculado
e screenshots em três tamanhos, sem display e sem hardware.

Uso:
    python3 tools/design_qc.py [--shots DIR] [--root DIR] [--json]

O que é medido a partir do código real (nada de número copiado à mão):
  * contraste WCAG 2.2 dos pares texto/fundo que as janelas usam, lidos de
    `crates/orb-ui/src/palette.rs` — texto exige >= 4.5:1 (AA);
  * o menor alvo interativo de `assets/ui/layout.tsv` (skin moderna), convertido
    para pontos na escala real do fit (`View::fit_size_margined`, app.rs) nos
    tamanhos menor (janela mínima), médio (nativo) e maior (2x);
  * com `--shots DIR`, os PNGs `menor.png`, `medio.png` e `maior.png` desse
    diretório: dimensão exata esperada e conteúdo não-branco (cores distintas).

Critério duro x medição: contraste de texto e integridade dos alvos/screenshots
reprovam (exit 1). O tamanho de alvo em pontos é REPORTADO contra a meta WCAG
de 24 pt (2.5.8) e travado por um piso (ratchet) igual ao menor alvo medido
hoje: o gate nasce verde sem normalizar defeito — se um alvo encolher abaixo
do piso, reprova; subir o piso é a correção, nunca baixar. Pares não-texto
(contorno/seleção) são medidos e reportados como aviso, sem reprovar.

Captura (precisa do binário; Xvfb basta, sem GPU física na maioria dos casos):
    scripts/design-qc-shots.sh [BINARIO] [DIR_SAIDA]
Sem binário ou sem display/Xvfb a captura sai 2 e o gate roda sem screenshots
dizendo que não validou; outra falha de captura sai 1 e reprova. Com `--json`
o stdout é só o JSON (veredito no stderr), p/ pipe direto p/ `json.tool`.
"""
import argparse
import csv
import json
import os
import re
import struct
import sys
import zlib

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

# Pares reais texto/fundo das janelas (palette.rs; uso em error_box.rs, info.rs,
# drum_editor.rs, editor_frame.rs): (frente, fundo, mínimo WCAG AA p/ texto).
TEXT_PAIRS = [
    ("INK", "BG", 4.5),
    ("INK_DIM", "BG", 4.5),
    ("INK", "SLATE_DARK", 4.5),
    ("INK_DIM", "SLATE_DARK", 4.5),
    ("AMBER", "BG", 4.5),
    ("AMBER", "SLATE_DARK", 4.5),
]
# Não-texto (contorno de caixa, seleção): medido e reportado; meta 3:1 (1.4.11).
NONTEXT_PAIRS = [("SLATE_LINE", "BG", 3.0), ("SLATE_LINE", "SLATE_DARK", 3.0)]

# Kinds que só indicam estado: não são alvo de toque. É exatamente o braço
# display-only de `control` (controller.rs; o mesmo em panel_input.rs), que
# devolve false sem registrar hit: area/steps/display/led/meter/modview/
# label/kit/lcd — `steps` (48 células dos passos 808/909/707) é só a figura
# do passo, quem recebe o clique é a strip por cima dela. Já `select` é
# geometria na tabela, mas é hit area de verdade: entra por célula (ver
# select_cells). `wind`/`chanled`/`sololed`/`stepled` têm cara de indicador,
# mas são clicáveis (controller.rs/panel_input.rs tratam o clique): contam
# como alvo — são 85 dos 662 em 2026-12-13. O teste trava este conjunto
# contra o braço display-only de controller.rs e a contagem por kind, p/
# nenhum kind display-only voltar a contar como alvo.
INDICATOR_KINDS = {"led", "meter", "label", "display", "lcd", "area", "kit",
                   "steps", "modview"}

# Piso do menor alvo interativo, em unidades do painel (medido em 2026-12-13:
# sololed de 7x7, toggles de 24x7). Ratchet: só sobe. A meta WCAG de 24 pt é
# reportada por tamanho; hoje nenhum tamanho a atinge para o menor alvo —
# ver docs/design-qc.md.
TARGET_FLOOR_UNITS = 7.0
WCAG_TARGET_PT = 24.0


def read(root, rel):
    with open(os.path.join(root, rel), encoding="utf-8") as f:
        return f.read()


def parse_palette(root):
    src = read(root, "crates/orb-ui/src/palette.rs")
    colors = {}
    for name, r, g, b in re.findall(
            r"pub const (\w+): Color32 = Color32::from_rgb\(0x([0-9a-fA-F]+),"
            r" 0x([0-9a-fA-F]+), 0x([0-9a-fA-F]+)\)", src):
        colors[name] = (int(r, 16), int(g, 16), int(b, 16))
    return colors


def parse_const(root, rel, name):
    m = re.search(rf"pub const {name}: f32 = ([\d.]+);", read(root, rel))
    if not m:
        raise ValueError(f"constante {name} não achada em {rel}")
    return float(m.group(1))


def luminance(rgb):
    def lin(v):
        v = v / 255.0
        return v / 12.92 if v <= 0.03928 else ((v + 0.055) / 1.055) ** 2.4
    r, g, b = rgb
    return 0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b)


def contrast(a, b):
    la, lb = luminance(a), luminance(b)
    return (max(la, lb) + 0.05) / (min(la, lb) + 0.05)


def geometry_kinds(root):
    src = read(root, "crates/orb-ui/src/skin/table.rs")
    m = re.search(r"GEOMETRY_KINDS: \[&str; \d+\] = \[(.*?)\];", src, re.S)
    if not m:
        raise ValueError("GEOMETRY_KINDS não achado em skin/table.rs")
    return set(re.findall(r'"(\w+)"', m.group(1)))


def select_cells(row):
    """As células-alvo de uma linha `select`: [(índice, x, largura)].

    Espelha `Ctl::segments`/`select_area` (skin/table.rs) e `select_hit`
    (behavior.rs): `cells=x0:w:first,...` define segmentos de células de
    largura w a partir do índice first, `count` é o total de instrumentos.
    Só conta célula cujo início cai dentro da linha — a linha `upper` do 808
    cobre os slots 3..7, não os 12 do count. Exceção `open=1` (909): a célula
    0 se estende à esquerda da linha e continua clicável (`open_left`).
    """
    params = dict(kv.split("=", 1) for kv in (row.get("params") or "").split()
                  if "=" in kv)
    segments = []
    for part in params.get("cells", "").split(","):
        fields = part.split(":")
        if len(fields) == 3:
            segments.append((float(fields[0]), float(fields[1]), int(fields[2])))
    count = int(float(params.get("count", "12")))
    row_x, row_w = float(row["x"]), float(row["w"])
    cells = []
    for i in range(count):
        seg = [s for s in segments if s[2] <= i]
        if not seg:
            continue
        x0, w, first = seg[-1]
        x = x0 + (i - first) * w
        if x < row_x + row_w - 0.01 and (x >= row_x - 0.01
                                         or params.get("open") == "1"):
            cells.append((i, x, w))
    return cells


def layout_rows(root):
    path = os.path.join(root, "assets/ui/layout.tsv")
    with open(path, encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f, delimiter="\t"))


def fit_scale(win_w, win_h, menu_h, panel_w, panel_h, margin):
    """A escala de View::fit_size_margined (app.rs): margem proporcional em
    área pequena, painel inteiro dentro da área, mesma escala nos dois eixos."""
    avail_w, avail_h = win_w, win_h - menu_h
    m = max(0.0, min(margin, avail_w / 8.0, avail_h / 8.0))
    return min((avail_w - 2 * m) / panel_w, (avail_h - 2 * m) / panel_h)


def png_info(path):
    """(largura, altura, cores distintas amostradas) de um PNG, só stdlib."""
    with open(path, "rb") as f:
        data = f.read()
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        raise ValueError(f"{path}: não é PNG")
    pos, idat, w = 8, b"", None
    h = depth = ctype = None
    while pos < len(data):
        (length,) = struct.unpack(">I", data[pos:pos + 4])
        kind = data[pos + 4:pos + 8]
        chunk = data[pos + 8:pos + 8 + length]
        if kind == b"IHDR":
            w, h, depth, ctype = struct.unpack(">IIBB", chunk[:10])
        elif kind == b"IDAT":
            idat += chunk
        pos += 12 + length
    if w is None or depth != 8 or ctype not in (2, 6):
        raise ValueError(f"{path}: PNG fora do esperado (depth={depth} type={ctype})")
    bpp = 3 if ctype == 2 else 4
    raw = zlib.decompress(idat)
    stride = w * bpp + 1
    if len(raw) < stride * h:
        raise ValueError(f"{path}: PNG truncado")
    colors, prev = set(), bytearray(w * bpp)
    for y in range(h):
        line = bytearray(raw[y * stride + 1:(y + 1) * stride])
        filt = raw[y * stride]
        for i in range(len(line)):
            a = line[i - bpp] if i >= bpp else 0
            b = prev[i]
            c = prev[i - bpp] if i >= bpp else 0
            if filt == 1:
                line[i] = (line[i] + a) & 0xFF
            elif filt == 2:
                line[i] = (line[i] + b) & 0xFF
            elif filt == 3:
                line[i] = (line[i] + (a + b) // 2) & 0xFF
            elif filt == 4:
                p = a + b - c
                pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
                pred = a if pa <= pb and pa <= pc else b if pb <= pc else c
                line[i] = (line[i] + pred) & 0xFF
        if y % 7 == 0:  # amostra: basta p/ provar que não é tela em branco
            for x in range(0, w, 5):
                colors.add(bytes(line[x * bpp:x * bpp + 3]))
        prev = line
    return w, h, len(colors)


def check(root, shots_dir=None):
    """Roda o gate; devolve (relatório dict, lista de falhas duras)."""
    failures, warnings = [], []
    report = {"contraste": [], "tamanhos": [], "screenshots": []}

    colors = parse_palette(root)
    for pairs, hard in ((TEXT_PAIRS, True), (NONTEXT_PAIRS, False)):
        for fg, bg, minimum in pairs:
            if fg not in colors or bg not in colors:
                failures.append(f"cor {fg}/{bg} sumiu de palette.rs")
                continue
            ratio = contrast(colors[fg], colors[bg])
            ok = ratio >= minimum
            report["contraste"].append(
                {"par": f"{fg} sobre {bg}", "razao": round(ratio, 2),
                 "minimo": minimum, "ok": ok, "texto": hard})
            if not ok:
                msg = (f"contraste {fg} sobre {bg}: {ratio:.2f}:1 < {minimum}:1")
                (failures if hard else warnings).append(msg)

    panel_w = parse_const(root, "crates/orb-ui/src/layout.rs", "PANEL_W")
    panel_h = parse_const(root, "crates/orb-ui/src/layout.rs", "PANEL_H")
    min_w = parse_const(root, "crates/orb-ui/src/layout.rs", "MIN_WINDOW_W")
    min_h = parse_const(root, "crates/orb-ui/src/layout.rs", "MIN_WINDOW_H")
    menu_h = parse_const(root, "crates/orb-ui/src/menu.rs", "MENU_H")
    margin = parse_const(root, "crates/orb-ui/src/app.rs", "PANEL_MARGIN")

    geo = geometry_kinds(root)
    targets = []

    def add_target(tid, kind, x, y, w, h):
        if w <= 0 or h <= 0:
            failures.append(f"alvo {tid} com tamanho {w}x{h}")
        if x < 0 or y < 0 or x + w > panel_w + 0.01 or y + h > panel_h + 0.01:
            failures.append(f"alvo {tid} fora do painel ({x},{y} {w}x{h})")
        targets.append((min(w, h), tid, kind, w, h))

    for row in layout_rows(root):
        if row["kind"] == "select":
            # Hit area de seleção de instrumento: um alvo por célula, não a
            # linha inteira (433 de largura não é um alvo só).
            cells = select_cells(row)
            if not cells:
                failures.append(f"select {row['id']} sem células em layout.tsv")
            for i, x, w in cells:
                add_target(f"{row['id']}[{i}]", "select", x, float(row["y"]),
                           w, float(row["h"]))
            continue
        if row["kind"] in geo or row["kind"] in INDICATOR_KINDS:
            continue
        add_target(row["id"], row["kind"], float(row["x"]), float(row["y"]),
                   float(row["w"]), float(row["h"]))
    if not targets:
        failures.append("nenhum alvo interativo em layout.tsv")
        return report, failures
    smallest = min(targets)
    por_kind = {}
    for t in targets:
        por_kind[t[2]] = por_kind.get(t[2], 0) + 1
    report["alvos"] = {"interativos": len(targets),
                       "por_kind": dict(sorted(por_kind.items())),
                       "menor": {"id": smallest[1], "kind": smallest[2],
                                 "w": smallest[3], "h": smallest[4]}}
    if smallest[0] < TARGET_FLOOR_UNITS:
        failures.append(
            f"menor alvo {smallest[1]} ({smallest[3]}x{smallest[4]}) abaixo do "
            f"piso de {TARGET_FLOOR_UNITS} unidades — alvo encolheu")

    sizes = [("menor", min_w, min_h),
             ("medio", panel_w, panel_h + menu_h),
             ("maior", panel_w * 2, panel_h * 2 + menu_h)]
    for name, win_w, win_h in sizes:
        scale = fit_scale(win_w, win_h, menu_h, panel_w, panel_h, margin)
        if scale <= 0:
            failures.append(f"tamanho {name}: escala do fit não-positiva")
        below = sum(1 for t in targets if t[0] * scale < WCAG_TARGET_PT)
        report["tamanhos"].append(
            {"nome": name, "janela": [win_w, win_h], "escala": round(scale, 3),
             "menor_alvo_pt": round(smallest[0] * scale, 1),
             "abaixo_de_24pt": below, "total": len(targets)})

    if shots_dir:
        for name, win_w, win_h in sizes:
            path = os.path.join(shots_dir, f"{name}.png")
            if not os.path.isfile(path):
                failures.append(f"screenshot {name}.png ausente em {shots_dir}")
                continue
            try:
                w, h, distinct = png_info(path)
            except (ValueError, zlib.error) as e:
                failures.append(str(e))
                continue
            entry = {"nome": name, "dimensao": [w, h],
                     "esperado": [int(win_w), int(win_h)],
                     "cores_amostradas": distinct}
            report["screenshots"].append(entry)
            if (w, h) != (int(win_w), int(win_h)):
                failures.append(
                    f"screenshot {name}: {w}x{h}, esperado {int(win_w)}x{int(win_h)}")
            if distinct < 16:
                failures.append(
                    f"screenshot {name}: só {distinct} cores — tela em branco?")
    report["avisos"] = warnings
    return report, failures


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--root", default=ROOT, help="raiz do repo (fixture nos testes)")
    ap.add_argument("--shots", help="diretório com menor.png/medio.png/maior.png")
    ap.add_argument("--json", action="store_true", help="relatório em JSON")
    args = ap.parse_args(argv)
    # Com --json o stdout é SÓ o JSON (pipe p/ json.tool); o veredito humano
    # vai p/ stderr. Sem --json, tudo no stdout como antes.
    status_out = sys.stderr if args.json else sys.stdout
    try:
        report, failures = check(args.root, args.shots)
    except (OSError, ValueError) as e:
        if args.json:
            print(json.dumps({"falhas": [str(e)]}, ensure_ascii=False, indent=1))
        print(f"design-qc: FALHOU — {e}", file=status_out)
        return 1
    if args.json:
        print(json.dumps({**report, "falhas": failures}, ensure_ascii=False, indent=1))
    else:
        for c in report["contraste"]:
            tag = "ok  " if c["ok"] else ("FALHA" if c["texto"] else "aviso")
            print(f"[{tag}] contraste {c['par']}: {c['razao']}:1 (mín {c['minimo']}:1)")
        a = report.get("alvos", {})
        if a:
            m = a["menor"]
            print(f"alvos interativos: {a['interativos']}; menor: {m['id']} "
                  f"({m['kind']}) {m['w']}x{m['h']} unidades (piso {TARGET_FLOOR_UNITS})")
        for t in report["tamanhos"]:
            print(f"tamanho {t['nome']}: janela {t['janela'][0]:.0f}x{t['janela'][1]:.0f} "
                  f"escala {t['escala']} menor alvo {t['menor_alvo_pt']} pt; "
                  f"{t['abaixo_de_24pt']}/{t['total']} abaixo da meta WCAG de 24 pt")
        for s in report["screenshots"]:
            print(f"screenshot {s['nome']}: {s['dimensao'][0]}x{s['dimensao'][1]} "
                  f"({s['cores_amostradas']} cores amostradas)")
        if not args.shots:
            print("screenshots: não validados (sem --shots; ver scripts/design-qc-shots.sh)")
        for w in report["avisos"]:
            print(f"[aviso] {w} (não-texto, meta 3:1 — não reprova)")
    if failures:
        for f in failures:
            print(f"design-qc: FALHOU — {f}", file=status_out)
        return 1
    print("design-qc: verde", file=status_out)
    return 0


if __name__ == "__main__":
    sys.exit(main())
