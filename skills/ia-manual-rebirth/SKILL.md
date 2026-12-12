# ia-manual-rebirth — Manual of the original ReBirth RB-338 (Reborn AI)

How the original ReBirth RB-338 works, based on Propellerhead's official manual (Owner's Manual 2.0.1, 1998, © Propellerhead Software), converted from the archive.org copy.

## What it is

- ReBirth RB-338: two TB-303s, one TR-808 and one TR-909 (the 909 arrived in v2.0), mixer, PCF, Delay, Distortion, Compressor and Master — a digital simulation made with Roland's written permission.

## Song Mode vs Pattern Mode

- **Pattern Mode:** plays the selected pattern in a loop; pattern changes take effect immediately.
- **Song Mode:** plays the song — a sequence of patterns per bar, with Record (records pattern changes and knob movements).
- Focus (Focus Bar): the focused row receives the computer keyboard and the controls.

## Programming patterns

- **Rhythm (808/909):** a 16-step grid per instrument; clicking toggles the step; tap recording; the 909 has flam (a double hit with a short interval).
- **Synth (303):** pitch per step + gate, accent and slide; step programming, not live keyboard playing.
- **Mixer:** 4 channels (303, 303, 808, 909) + sampler, with level, pan and sends (DLY/DIST/PCF/COMP) per channel.

## Effects

- **PCF (Pattern Controlled Filter):** a filter with its own pattern (frequency, resonance, amount, decay, LP/BP mode).
- **Delay:** length in sixteenths, pan and feedback; triplet or sixteenth.
- **Distortion:** makes the sound dirtier and heavier (amount = intensity, shape = clipping type).
- **Compressor:** ratio and threshold on the bus.
- **Master:** overall volume and meters.

## MIDI, Mods and ReWire

- **MIDI:** two things — playing/remote control (knobs by CC, pattern selection by note) and syncing (clock).
- **Mods (`.rbm`):** swap samples and the panel look; they live in the Mods folder, "Scan for New Mods" in the Mods menu; you can create your own mod.
- **ReWire:** ReBirth as an instrument in Cubase VST (audio over ReWire, synced transport).

## For the engine (`skills/ia-patterns/SKILL.md`)

- The generator respects this manual: 16 steps, one pattern per instrument, song = a sequence of patterns, effects with the parameters above.
- Nothing outside the manual counts as "original behavior" — the rest is a Reborn extension, marked as such.
