# ia-apis-opcionais — Optional free APIs (Reborn AI)

The user's option to include free APIs in the AI engine. The engine stays offline-first and works with no key at all.

## Rules

- **Optional, with the user's own key:** the user may register free API keys (e.g. an OpenAI free tier, Pollinations text with no key) in an option that is off by default.
- **Works with no key:** with no key registered, the engine generates everything locally (`skills/ia-patterns/SKILL.md`) — no feature disappears.
- **Keys in the vault, never in a file:** keys go in the credential vault, never in code, `SKILL.md`, logs or backups. No key value is ever written into this repository.
- **Suggestion only:** the API only gives suggestions (pattern/arrangement ideas); the local generator is what writes the final pattern. With no network or on error, it falls back to local without error.
- **No mandatory login:** the engine never requires a login; the API is only called if the user turned it on and registered a key.

## Acceptance

- With the option off (default), no network call happens.
- With a key registered and a network, the suggestion arrives and the final pattern stays local.
