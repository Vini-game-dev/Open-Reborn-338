# Gate de design QC

Mede, a partir do código real, três coisas que antes só eram olhadas a olho:
contraste, tamanho de alvo e screenshots em três tamanhos. Roda no Linux e no
CI sem display e sem hardware; a captura de screenshot é a única parte que usa
o binário (Xvfb basta). Sem binário ou sem display/Xvfb a captura sai 2 e o
gate roda sem screenshots dizendo que não validou; qualquer outra falha de
captura (crash, PNG não escrito) sai 1 e reprova — nunca é mascarada como
"indisponível".

## Como rodar

```sh
python3 tools/design_qc.py                 # contraste + alvos (só stdlib)
python3 -m unittest tools/design_qc_test.py  # verde no repo, vermelho em fixture ruim
cargo build -p orb-ui --bin OpenRB-338     # p/ os screenshots
scripts/design-qc-shots.sh                 # captura menor/medio/maior em /tmp/design-qc-shots
python3 tools/design_qc.py --shots /tmp/design-qc-shots
python3 tools/design_qc.py --json          # relatório p/ máquina: stdout só JSON
python3 tools/design_qc.py --json | python3 -m json.tool  # o veredito vai p/ stderr
```

O gate também roda dentro de `scripts/qc.sh` (gate `design`) e no job
`design-qc` do CI (`.github/workflows/ci.yml`), onde os screenshots são
capturados sob Xvfb; lá o fallback sem screenshots vale só p/ o exit 2 da
captura (sem binário/display) — outro exit reprova o job.

## O que é medido

- **Contraste WCAG 2.2** dos pares texto/fundo que as janelas usam, lidos de
  `crates/orb-ui/src/palette.rs` (`INK`, `INK_DIM` e `AMBER` sobre `BG` e
  `SLATE_DARK`). Texto reprova abaixo de 4.5:1 (AA, critério 1.4.3). Os pares
  de não-texto (`SLATE_LINE` sobre `BG`/`SLATE_DARK`, contorno e seleção) são
  medidos contra a meta de 3:1 (1.4.11) e reportados como aviso.
- **Alvo mínimo calculado**: os controles interativos de
  `assets/ui/layout.tsv` (skin moderna; fora geometria e os kinds
  display-only do braço de `control` em `controller.rs` — `area`, `steps`
  (as 48 figuras de passo 808/909/707), `display`, `led`, `meter`,
  `modview`, `label`, `kit` e `lcd` devolvem `false` sem registrar hit;
  já `select`, que é geometria na tabela mas hit area de
  seleção de instrumento, entra **por célula**: 41 células em 2026-12-13 —
  808 legend 12 + upper 5, 909 legend 12 + names 12. `wind`, `chanled`,
  `sololed` e `stepled` têm cara de indicador, mas são clicáveis em
  `controller.rs`/`panel_input.rs` e contam: 4 + 5 + 44 + 32 = 85 alvos.
  Total: **662 alvos**
  em 2026-12-13, com a contagem por kind no relatório), convertidos para
  pontos pela escala real do fit (`View::fit_size_margined`) nos tamanhos
  **menor** (janela mínima 536×485), **médio** (nativo 624×762 com a barra de
  menu) e **maior** (1248×1502). O relatório diz o menor alvo e quantos ficam
  abaixo da meta WCAG de 24 pt (2.5.8) em cada tamanho: em 2026-12-13,
  **662/662** no menor, **645/662** no médio e **364/662** no maior.
- **Screenshots** (`--shots DIR`): `menor.png`, `medio.png` e `maior.png` com
  a dimensão exata da janela e conteúdo não-branco (cores distintas
  amostradas do PNG, decodificado só com a stdlib).

## Critério: verde sem normalizar defeito

O gate nasce verde no código atual sem baseline vermelho: nada é marcado como
"falha conhecida". O que reprova hoje é regressão — contraste de texto abaixo
de 4.5:1, alvo fora do painel ou com tamanho não-positivo, screenshot ausente,
de tamanho errado ou em branco, e o menor alvo encolhendo abaixo do piso
(`TARGET_FLOOR_UNITS` em `tools/design_qc.py`, o menor alvo medido em
2026-12-13: 7 unidades — `sololed` de 7×7 e toggles de 24×7). O piso é um
ratchet: só sobe, quando os alvos crescerem; baixar o piso para acomodar um
alvo menor é proibido — isso seria normalizar o defeito.

O que ainda **não** atinge a meta fica medido e visível no relatório, não
escondido: em 2026-12-13 o menor alvo vale 4.2 pt no tamanho menor, 6.8 pt no
médio e 13.8 pt no maior (meta: 24 pt; abaixo dela: 662/662, 645/662 e
364/662 alvos), e `SLATE_LINE` mede 2.69:1 sobre `BG`
e 2.06:1 sobre `SLATE_DARK` (meta de não-texto: 3:1). Fechar essas distâncias
é trabalho de design à parte; quando fechar, o piso sobe e os avisos somem
sozinhos.
