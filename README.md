# Metro Exodus Ultimate

An add-on for [MetroExodusVR](https://github.com/RippeR37/MetroExodusVR), the VR mod for Metro Exodus by RippeR37. It adds climbing, vaulting, a knife at your belt, a virtual gunstock, bending elbows, ammunition from the backpack and more. **Every feature is optional** and can be tuned in a text file while the game runs.

## The mod is RippeR37's

The VR mod itself is RippeR37's work, and it is amazing work: the main campaign in full 6DoF, guns reloaded by hand, gear on your body, hands that stop on surfaces. All of this stands on it and is nothing without it. Mine is only a layer of tuning on top, to my personal preferences after years of playing VR. If you enjoy the game in VR, go and support RippeR37: [Buy Me a Coffee](https://buymeacoffee.com/RippeR37), [Ko-fi](https://ko-fi.com/RippeR37), [GitHub Sponsors](https://github.com/sponsors/RippeR37).

## What you need

- Metro Exodus, Standard Edition, **Steam build 1.0.0.7**.
- MetroExodusVR, version **exactly [0.9.4](https://github.com/RippeR37/MetroExodusVR/releases/tag/v0.9.4)**.
- Any OpenXR headset should do. I have tested only a Quest 3 through Virtual Desktop.

With any other version of the game or the mod (Epic and GOG included) the add-on stands down: it changes nothing and you play the plain mod. The log file says so.

## Install, start, switch off, remove

1. Install MetroExodusVR 0.9.4 and start it once the normal way, to see that it runs.
2. Unzip `Metro-Exodus-Ultimate-0.9.2.zip` into the folder that holds `MetroExodusVR.exe`. You get a folder `Metro Exodus Ultimate` there.
3. Start Steam and your VR software as usual, then start `Metro Exodus Ultimate.cmd` in that folder.

**Start file:** it finds the mod by itself, next to it or in your Steam libraries. `"Metro Exodus Ultimate.cmd" /find` only prints what it finds and starts nothing. It starts version 0.9.4 directly and so skips the mod's look for updates, because a newer mod would make the add-on stand down.

**Switch off:** start the mod the normal way, with `MetroExodusVR.exe`. The add-on is loaded only by its own start file.

**Remove:** delete the folder `Metro Exodus Ultimate`. No file of the game or the mod is changed. The extra quick saves stay in `Saved Games\Metro Exodus VR quick saves`; delete that folder too if you do not want them.

**Do not run it as administrator:** OpenXR ignores add-ons like this one then.

## Features and settings

All settings are in `MetroExodusUltimate.ini`, next to the start file, each with a comment. Change a number and save: the running game picks it up within a second. A wrong value is refused and the old one stays.

### These change the balance of the game

They are my taste, not a recommendation. Set them to the last column and the game is as hard as it was.

| What it does | Setting | Default | As in the plain game |
|---|---|---|---|
| More crafting materials and bullets to find | `loot` | 3 times | `1` |
| More ammunition of each kind can be carried, in any suit | `ammo_capacity` | 2 times | `1` |
| Ammunition is cheaper to make | `ammo_cost` | half (0.5) | `1` |
| Every kind of ammunition can be made in the backpack, not only steel balls and arrows | `craft_ammo` | 1 (on) | `0` |
| One craft makes more bolts for the Helsing, for the price of one | `bolt_batch` | 10 | `1` |
| Weapons can be cleaned in the backpack too (Weapons tab, CLEAN), for the workbench's cost in chemicals | `backpack_clean` | 1 (on) | `0` |
| Falls, fire, gas and your own grenades hurt you less | `damage_world` | half (0.5) | `1` |
| What creatures and people do to you | `damage_enemies` | 1 (off) | `1` |
| What you do to others | `damage_dealt` | 1 (off) | `1` |
| Mutants that take hold of you wait this many seconds after they have come near | `grab_wait` | 4 | `0` |
| The Stallion and Sammy at the Aurora's workbench, with their parts. See below | `extra_guns` | 0 (off) | `0` |
| Your bullets fly faster | `bullet_speed` | 3 times | `1` |
| Everybody else's bullets fly faster | `bullet_speed_others` | 1 (off) | `1` |
| Your gun is louder against everything else | `gun_volume` | 2.2 times | `1` |
| Everybody else's guns are louder | `gun_volume_others` | 1.5 times | `1` |
| You walk, sprint and crouch faster | `speed` | 1.3 times | `1` |
| Sprint by itself after this many seconds straight ahead, not while aiming | `auto_sprint_seconds` | 2 | `0` |
| A higher jump with a quicker fall | `jump_height` | 1.2 m | `0` |

For the balance of the plain game, with the rest of the add-on, put these lines in the ini in place of the ones there:

```ini
loot = 1
ammo_capacity = 1
ammo_cost = 1
craft_ammo = 0
bolt_batch = 1
backpack_clean = 0
damage_world = 1
grab_wait = 0
bullet_speed = 1
bullet_speed_others = 1
gun_volume = 1
gun_volume_others = 1
speed = 1
auto_sprint_seconds = 0
jump_height = 0
```

### Body, hands and guns

| What it does | Setting | Default | As in the plain mod |
|---|---|---|---|
| **Elbows.** The shoulders sit under your eyes, so the elbows bend and the watch comes to you | `body` | 1 (on) | `0` |
| The upper arm's length, times the body model's own. Less puts the elbow higher, if it hangs at your belt | `upper_arm` | 1 | `1` |
| **Climbing.** Hold grip and trigger on any solid surface with an empty hand and pull yourself along, hand over hand. Jump while holding: over an edge within reach, else a kick up the wall | `climb` | 1 (on) | `0` |
| **Ladders.** The grip alone climbs them, hand over hand like a wall. The game's own way up is on button X, as the sign beside the ladder says | `ladders` | 1 (on) | `0` |
| The arm stretches with a climbing hand, and the watch stays on it | `arm_stretch` | 2 (both arms) | `0` |
| **Vaulting.** Hold an edge and jump, or run at it and jump: you go over it or onto it. Only your body moves, without the game's hand animation. `vault_pull = 0.3` lets a pull of 30 cm on the edge do it too | `vault` | 1 (on) | `0` |
| **Knife.** It hangs at your belt, where the throwables were; those stay in the backpack. Grip takes it, with either hand, also beside a gun, when the hand is at the knife itself. It comes the way it hangs: thumb up, point down; the hand turned over, point up. A short press of the trigger turns it over. It cuts where the blade goes, and the other fist punches | `knife` | 1 (on) | `0` |
| **The knife's dash.** With the trigger held, a swing takes you a metre forward, a thrust two, toward the enemy ahead if there is one. Nothing hurts you on the way and for half a second after it, and there is a second between two | `knife_dash`, `knife_dash_thrust` | 1 m, 2 m | `0`, `0` |
| **Gunstock.** Let go with the main hand and a two-handed gun stays put, so that hand is free for the bolt | `gunstock` | 1 (on) | `0` |
| **Revolvers and the Ashot.** A click of the right stick opens the gun and the casings fall out, a light flick shuts it | `click_opens` | 1 (on) | `0` |
| **Medpen.** Left palm up and grip, and it is in your hand. The shoulder works as before | `medpen_palm` | 50 degrees | `0` |
| **Holster buzz.** Each holster gives one short buzz, then none until that hand was well away from your body | `holster_buzz` | 1 | `2` |
| **Hybrid turning.** A snap turn swings round and eases into place. Leave the mod's menu on SNAP; its angle is the step | `hybrid_turn` | 1 (on) | `0` |
| **Quick saves.** Each quick save is also kept as a file of its own, about 12 MB. The Load page shows the newest three | `quick_saves` | 1 (on) | `0`, then start again |
| **Crash guard.** See below | `mend_lists` | 1 (on) | `0` |

## The Stallion and Sammy

Both guns belong to the second expansion, Sam's Story. With `extra_guns = 1` the Aurora's workbench offers them in the main story too, with the parts that fit them. You need the expansion installed. Sammy goes in the place of the Helsing or the Tikhar, the Stallion in the place of one of the other two guns. They come without rounds in them, as every gun from the bench does.

This is the one setting that leaves something behind: a gun you have taken, and the stock of the bench, are in your saves from then on, also without the add-on. Keep an older save if you are not sure.

## The crash guard

Version 0.9.4 of the mod can crash at a door, a closing menu or a load, some time after a gun with a scope was used. It keeps a list of the textures each view draws to. The lists of the two eyes are emptied again and again as you play, the scope's list never is. So it grows for as long as you play with a scope, until it names a texture that was deleted long ago. The guard empties the scope's list together with the other two. It changes nothing else, and `mend_lists = 0` switches it off.

State of testing: without the guard the scope's list grew to about 400 entries within two minutes, with it the list stays empty. One dead entry put into the list by hand crashed the plain mod at the next menu, at the same address as my two real crashes, and did nothing with the guard on. The picture in the scope looked the same either way. I have not yet played for hours with it.

## Known limits

- While a revolver or the Ashot is in your hand, the click of the right stick opens the gun and is not the knife. `click_opens = 0` brings the mod's own way back.
- The mod can crash when you quit the game. It does that without the add-on as well, and I have not fixed it.
- Loose things under 1.1 m, such as crates and chairs, cannot be gripped for climbing (`climb_min_size`).
- With a far climbing grip the sleeve of the stretched arm covers part of the watch.
- The Load page has room for the newest three quick saves, fewer if you have quick saves in the DLCs. For an older one set `quick_saves_skip` and start again. Nothing deletes the old files for you.
- The extra quick saves need Steam running.

## Not tested

- Other headsets and other VR software than a Quest 3 through Virtual Desktop.
- The mod's left-handed mode. The medpen gesture is for the left hand and the opening click is on the right stick.
- The two DLCs.
- New in 0.9 and tried only with a scripted headset on the desk, not yet on my own head: the dash, the damage settings, and the Stallion and Sammy. The swap page of the Aurora's own bench I have not seen with those two on it.
- The knife against people. Only mutants have tasted it.
- New in 0.9.1: the hit sound (`knife_hit.wav`) has not played yet on my own head.
- Climbing on moving things.
- Whether faster bullets do more damage. I found nothing in the game that says so.
- What the plain game does with a save that holds more ammunition than it lets you carry.

## Building it

You need [Rust](https://rustup.rs) with the MSVC toolchain and the Visual Studio C++ build tools. I build with Rust 1.100.

```
powershell -NoProfile -ExecutionPolicy Bypass -File package.ps1
```

That builds the DLL and makes `dist\Metro-Exodus-Ultimate-0.9.2.zip`. `cargo build --release` alone builds only the DLL. The add-on is an OpenXR API layer: it sits between the mod and the VR software and hooks functions of the game and the mod in memory. The addresses are in `companion/src/game.rs`, and the version check that guards them is in the same file.

## Reporting a problem

Please try the same thing with the plain mod first. If it happens there too, it belongs to [RippeR37's issues](https://github.com/RippeR37/MetroExodusVR/issues). If it happens only with the add-on, open an issue [here](https://github.com/RCPrevidi/Metro-Exodus-Ultimate/issues), and please do not send RippeR37 reports of crashes that happened with it loaded.

Say what you did, which settings you changed and which headset you use, and attach `MetroExodusUltimate.log`. It is written anew at every start, so copy it before you start again. One line in it names your Windows user folder; take that out if you like.

## Licence and credits

Metro Exodus Ultimate is Copyright (c) 2026 Nishirasu (RCPrevidi). Use it, change it and build on it as you like. The licence is in [LICENSE](LICENSE).

The work of others that this stands on, contains or is modelled on (see also [NOTICE](NOTICE)):

- **[MetroExodusVR](https://github.com/RippeR37/MetroExodusVR)** by RippeR37, the mod all of this stands on. None of its code or files are in here.
- **[RDRVR](https://github.com/Disonomouss/RDRVR)** by Disonomouss and **[John Unchained](https://github.com/RCPrevidi/John-Unchained)**, my fork of it, both MIT. The climbing rules, the numbers of the jump, hybrid turning and opening guns by the stick are modelled on them.
- The knife's six sounds (`knife_*.wav`) are from Pixabay, under the Pixabay Content License. Their makers and pages are in [CREDITS.md](CREDITS.md). Your own 16 bit WAV files under the same names take their place.
- **[MinHook](https://github.com/TsudaKageyu/minhook)** by Tsuda Kageyu (BSD 2-Clause), with Hacker Disassembler Engine by Vyacheslav Patkov.
- The Rust crates **[openxr-sys](https://github.com/Ralith/openxrs)** (MIT or Apache 2.0), **[windows](https://github.com/microsoft/windows-rs)** (MIT or Apache 2.0) and **[minhook](https://github.com/Jakobzs/minhook)** (MIT). All licence texts are in [THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt).

This is an independent fan project. It is not affiliated with, endorsed by or supported by 4A Games, Deep Silver, Plaion or RippeR37.
