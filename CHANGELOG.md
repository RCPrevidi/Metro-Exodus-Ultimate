# Changelog

## 0.9.5

Named after the mod version it now also works with.

- **Every setting that changes the game is now at the game's own value**, in this release and the ones after it. That was the feedback, and it's fair: my own taste in loot, ammunition, speed, jump, bullet speed and gunshot loudness was in the defaults. They are all still there to tune in the ini, set to `1` (or `0`) so you start from the plain game. **One exception:** `damage_world = 0.5` stays. With the new climbing a slip can drop you further than the plain game ever lets you fall, and half damage keeps that from killing you by accident while a fall still costs a medpen. Set it to `1` for the plain game.
- **MetroExodusVR 0.9.5 as well as 0.9.4.** The start file takes whichever of the two it finds (`MODS.txt` lists them), the newer one first.
- **Our own updater.** At each start, `MetroExodusUltimate-updater.exe` looks for a newer Metro Exodus Ultimate on GitHub and installs it only if the zip's checksum matches GitHub's and the new release works with the mod version you have. It keeps your ini, moves the old files to `older\<version>\`, and never touches RippeR37's mod. `auto_update = 0` switches it off.
- **The right stick's click drops the magazine** (clip, box, drum) of every gun that doesn't open, as a release lever would (`click_drops`). The mod's melee on that click is off (`click_melee = 0` keeps it off; fists, the knife and gun bashing still work).
- **Throwables at the left hip.** Only the knife hangs at the belt now. The right hand takes the throwable you chose from the left hip, where the left hand takes masks and filters (`throwables_at_hip`). The left stick's press no longer throws it by itself (`click_throw = 0`).
- **The knife on mod 0.9.5:** Artyom's trench knife at the belt and in the hand, sized and placed by eye in the headset.
- **Recoil** (`recoil`): the kick of every shot of yours, times the game's own. 1 = the game's.
- **Draw distance** (`draw_distance`): models switch to their simpler versions this many times farther away. 1 = the game's.
- **More kept saves:** the newest 25 autosaves (`autosaves_kept`) and 5 quick saves (`quick_saves_kept`) are kept as files of their own. On the Load page, hold X for a second (within a minute of opening it) to page through them two at a time.
- The source is published without its comments, and now the start file, the ini and `package.ps1` are too.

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
