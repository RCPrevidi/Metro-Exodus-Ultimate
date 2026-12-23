# Changelog

## 0.9.2

- The knife's six sounds come with the add-on now: `knife_swing.wav`, `knife_thrust.wav`, `knife_pull.wav`, `knife_draw.wav`, `knife_flip.wav` and `knife_hit.wav`, from Pixabay. Their makers and pages are in CREDITS.md. Your own WAV files under the same names take their place; unzipping 0.9.2 over an older folder replaces files with those names, so keep a copy of your own first.
- The source is published without its comments. The code is the same as in 0.9.1.

## 0.9.1

- The knife is taken only with the hand at the knife itself (`knife_reach`, now 7 cm round it from the handle to the point), not near the belt: it was taken by accident too often.
- It comes the way it hangs: a hand that takes it thumb up has the point down, a hand turned over has it up. A short press of the trigger turns it over.
- The dash only while the trigger is held, so a cut alone stays where you are.
- Your own sounds for the knife: `knife_hit.wav` (a cut into somebody), `knife_draw.wav` (taking it), `knife_flip.wav` (turning it over), `knife_pull.wav` (the hand drawn back quickly after a thrust), beside `knife_swing.wav` and `knife_thrust.wav`. 16 bit WAV files in the add-on's folder. None come with the add-on. `knife_draw_sound` sets the draw sound's loudness.
- Weapons can be cleaned in the backpack (`backpack_clean = 1`), for the workbench's cost in chemicals.
- `upper_arm`: the upper arm's length, times the body model's own. Less puts the elbow higher.
- Vaulting over an edge you hold is now only with the jump (`vault_pull = 0`), so stairs no longer take you over their rail by accident. `vault_pull = 0.3` is the old pull.
- With `log_knife = 1` the log names each sound as it plays.

## 0.9

- A knife at the belt, where the throwables were. Either hand takes it, also beside a gun, and the trigger turns it round. The other fist punches.
- The knife's dash: a swing takes you a metre toward the enemy, a thrust two. Nothing hurts you on the way and half a second after it.
- Ladders by hand, with the grip alone. The game's own way up is on button X.
- Damage settings: what you do, what enemies do to you, and the rest. Falls, fire and gas take half by default.
- Mutants that take hold of you wait 4 seconds after they have come near.
- One craft makes ten bolts for the Helsing.
- The Stallion and Sammy at the Aurora's workbench, if Sam's Story is installed. Off by default.
- `log_faults = 1` writes the place of a crash into the log.

Your old `MetroExodusUltimate.ini` still works. What is not in it has the default value.

## 0.8.1

New licence, see `LICENSE`.

The DLL is the same file as in 0.8, so nothing changes in the game.

## 0.8

First public version. For MetroExodusVR 0.9.4 on Metro Exodus, Steam build 1.0.0.7.

- Body: bending elbows, climbing, vaulting without the hand animation, a higher and quicker jump, walking speed, a sprint that comes by itself, hybrid turning.
- Guns: a virtual gunstock, revolvers and the Ashot opened by the right stick's click, gun volume, bullet speed.
- Gear: the medpen by the left palm, one buzz for each holster, ammunition made in the backpack, ammunition cost and capacity, loot.
- Saves: every quick save is also kept as a file of its own.
- Stability: a guard against a crash of mod version 0.9.4 some time after a gun with a scope was used.

Every one of them is a setting in `MetroExodusUltimate.ini`.
