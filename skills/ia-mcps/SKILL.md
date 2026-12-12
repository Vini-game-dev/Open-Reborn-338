# ia-mcps — MCPs integrated into the AI engine (Reborn AI)

Which MCPs the engine uses and how. The engine is offline-first (`skills/ia-patterns/SKILL.md`); MCPs extend what it can reach, they are never mandatory.

## The engine as an MCP server (to build)

- The engine exposes MCP tools: `generate_pattern`, `generate_arrangement`, `alter_pattern`, `shift_pattern`, `list_styles`.
- The host (Muse) calls the engine over MCP; the engine replies with valid patterns/arrangements (same format as `skills/ia-patterns/SKILL.md`).

## The engine as an MCP client (the ones that exist)

- **GitHub MCP (exists):** fetch skills from the skills repository (`skills/ia-arquitetura/SKILL.md`) and reference code (ORB-338X, Acid-Recall, upstream) — read-only, only with a network.
- **Files (exists):** read the song library (`.rbs`/`.rbse`) to train the Markov chain and write the generated patterns.
- **Memory (exists):** user preferences (styles, BPM, artists) for the `.exe` prompts.

## Rules

- Without MCP, the engine works: the local generator + the skill cache are enough.
- New MCPs (e.g. an MCP server for collection patterns) enter as new tools, without changing the engine.
- No MCP receives an API key; keys stay in the vault (`skills/ia-apis-opcionais/SKILL.md`).
