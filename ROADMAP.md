# Roadmap

AQuest is at 1.1.0 (2026-11-28): the whole game as the 1994 original
plays it, from Mark Mackey's data, frame for frame with xquest-sdl.

## 1.0.8: built

- [x] xquest-sdl's game logic translated line by line; replays give the
  same frames, crystals, points and deaths in both
- [x] Mark's graphics, sounds, fonts and levels, unchanged
- [x] Braille field with line-character walls; Mark's pixel status bar on
  big terminals
- [x] Keyboard, mouse and gamepad

## 1.0.9: built

- [x] Gamepads work on Windows: gilrs reads them through XInput, since its
  default (Windows Gaming Input) only reports to a program with a focused
  window of its own, which a terminal game never has

## 1.1.0: as the 1994 game played (built, not tagged)

The three differences from the original found on 2026-10-20 (see
`CLAUDE.md`). Each is fixed in xquest-sdl first, then carried over here,
with the replay test passing or re-recorded with the reason.

- [x] Timid: walls bounce the ship, as the original does on Wimp and
  Timid (xquest-sdl only does it on Wimp)
- [x] Power-ups kept from level to level, cleared only on a lost life
- [x] After level 50 the game goes round again, faster each time, with the
  "rank" message (it ends there now)
