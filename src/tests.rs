//! The engine against xquest-sdl's own expectations.

use crate::assets::Assets;
use crate::demo::{self, Demo, replay};

/// xquest-sdl's tests/test_replay.c: the reference demo replays to exactly
/// the numbers it pins. Since 2026-10-20 (the level clock, time bonus,
/// extra ships, original speeds and lost-life restart from xquest.pas) the
/// old recording meets a faster game and ends in game over 846 frames early.
#[test]
fn reference_demo_replays_as_in_xquest_sdl() {
    let a = Assets::load();
    let d = Demo::parse(demo::BUILT_IN).unwrap();
    let (frames, levels, crystals, score, deaths, over) = replay(&a, &d);
    println!("{frames} frames, {levels} levels, {crystals} crystals, {score} points, {deaths} deaths");
    assert_eq!(frames, 11220);
    assert!(over);
    assert_eq!(levels, 6);
    assert_eq!(crystals, 124);
    assert_eq!(score, 39400);
    assert_eq!(deaths, 5);
}

#[test]
fn demo_round_trips_byte_for_byte() {
    let d = Demo::parse(demo::BUILT_IN).unwrap();
    assert_eq!(d.bytes(), demo::BUILT_IN);
}

#[test]
fn speeds_and_extra_ships_follow_xquest_pas() {
    use crate::game::Game;
    let speeds: Vec<i32> = (0..5).map(Game::base_speed).collect();
    assert_eq!(speeds, [45, 64, 64, 96, 128]);
    let a = Assets::load();
    let mut g = Game::new(&a, 1, 2);
    assert_eq!(g.new_man_score, 15000);
    let lives = g.lives;
    g.add_score(31000);
    // past 15,000 and 30,000: two ships
    assert_eq!(g.lives, lives + 2);
    assert_eq!(g.new_man_score, 45000);
    // under par: 500 a second left
    g.time_on_level = 5 * 67 + 10;
    assert_eq!(g.level_bonus(), (5, (20 - 5) * 500));
    g.time_on_level = 30 * 67;
    assert_eq!(g.level_bonus(), (30, 0));
}



/// CheckWallCollisions: the wall destroys the ship only when DiffLevel>1,
/// so Wimp and Timid bounce (xquest-sdl's test_rules).
#[test]
fn walls_bounce_on_wimp_and_timid() {
    use crate::game::{Game, MAX_SHIP_SPEED, SHIP_MIN_X};
    let a = Assets::load();
    for (diff, dies) in [(0, false), (1, false), (2, true), (4, true)] {
        let mut g = Game::new(&a, 1, diff);
        g.objects.clear();
        g.ship.x = SHIP_MIN_X + 2;
        g.ship.sx = g.ship.x * 64;
        g.ship.delx = -MAX_SHIP_SPEED;
        g.ship.dely = 0;
        g.tick_ship(&a, 0, 0, false);
        assert_eq!(g.ship_destroyed, dies, "difficulty {diff}");
        if !dies {
            assert!(g.ship.delx > 0, "difficulty {diff}: bounced ship heads right");
        }
    }
}

/// LevelOver leaves power-ups running; only NewLife clears them.
#[test]
fn power_ups_carry_into_the_next_level() {
    use crate::game::{Game, Outcome, PU_COUNT, PU_MULTI, PU_SHIELD};
    let a = Assets::load();
    let mut g = Game::new(&a, 7, 2);
    g.powerup_timer[PU_SHIELD] = 300;
    g.powerup_timer[PU_MULTI] = 2000;
    g.time_on_level = 10_000; // past par: no bonus to muddle anything
    assert!(matches!(g.finish_level(&a), Outcome::LevelDone));
    assert_eq!(g.level, 2);
    assert_eq!(g.powerup_timer[PU_SHIELD], 300);
    assert_eq!(g.powerup_timer[PU_MULTI], 2000);
    g.life_restart();
    assert_eq!(g.powerup_timer, [0; PU_COUNT]);
}

/// LevelOver past level 50: round again from level 1 with a rank, faster
/// (GameClockedSpeedUp), the attractor, level 50's extra-ship step; the
/// same checks as xquest-sdl's test_rules, and the same run as its engine
/// (`round_again_matches_xquest_sdl`).
#[test]
fn the_game_goes_round_after_level_50() {
    use crate::game::{Game, MAX_LEVELS, Outcome, RANK_NAMES, SHIP_START_X, SHIP_START_Y, WORLD_H, WORLD_W};
    let a = Assets::load();
    let mut g = Game::new(&a, 11, 2);
    g.level = MAX_LEVELS as i32 - 1;
    g.total_level = MAX_LEVELS as i32 - 1;
    g.time_on_level = 1_000_000;
    assert_eq!(g.finish_level(&a), Outcome::LevelDone);
    assert_eq!((g.level, g.total_level, g.game_clocked), (50, 50, 0));
    g.time_on_level = 1_000_000;
    assert_eq!(g.finish_level(&a), Outcome::Ranked);
    assert_eq!((g.level, g.total_level, g.game_clocked), (1, 51, 1));
    assert_eq!(g.gamespeed, 77);
    assert_eq!(RANK_NAMES[(g.game_clocked - 1) as usize], "XQUEST WARRIOR");
    assert_eq!(g.new_man_score - g.last_new_man_score, crate::game::LEVELS[MAX_LEVELS - 1].newman as i64);
    let (ax, ay) = (g.attractor_x, g.attractor_y);
    assert!((ax - SHIP_START_X).abs() + (ay - SHIP_START_Y).abs() > 60);
    assert!((60..WORLD_W - 60).contains(&ax) && (60..WORLD_H - 60).contains(&ay));
    for o in &g.objects {
        assert!(!(o.xbr + 8 >= ax && o.ybr + 8 >= ay && o.x <= ax + 21 && o.y <= ay + 21), "object on the attractor");
    }
    // the pull
    g.ship.x = ax + 30;
    g.ship.y = ay;
    g.ship.sx = g.ship.x * 64;
    g.ship.sy = g.ship.y * 64;
    g.ship.delx = 0;
    g.ship.dely = 0;
    g.tick_ship(&a, 0, 0, false);
    assert!(g.ship.delx < 0);
    g.life_restart();
    assert_eq!(g.gamespeed, 77);
    let expect = [64, 77, 96, 128, 160, 192];
    for round in 2..=6 {
        g.level = MAX_LEVELS as i32;
        g.time_on_level = 1_000_000;
        assert_eq!(g.finish_level(&a), Outcome::Ranked);
        let c = round.min(5);
        assert_eq!(g.game_clocked, c);
        assert_eq!(g.gamespeed, expect[c as usize]);
    }
    assert_eq!(RANK_NAMES[(g.game_clocked - 1) as usize], "XQUEST GOD");
    let mut w = Game::new(&a, 3, 0);
    w.level = MAX_LEVELS as i32;
    w.finish_level(&a);
    assert_eq!(w.gamespeed, 58);
}

/// The same second round as xquest-sdl's engine plays it: a Wimp game from
/// seed 11 taken from level 49 past level 50, then 400 ticks of flying
/// about with the attractor pulling. The figures are what xquest-sdl's
/// level_advance and game_tick give for the same run.
#[test]
fn round_again_matches_xquest_sdl() {
    use crate::game::{Game, Outcome};
    let a = Assets::load();
    let mut g = Game::new(&a, 11, 0);
    g.level = 49;
    g.total_level = 49;
    g.finish_level(&a);
    assert_eq!(g.finish_level(&a), Outcome::Ranked);
    assert_eq!((g.level, g.total_level, g.game_clocked, g.gamespeed), (1, 51, 1, 58));
    assert_eq!((g.attractor_x, g.attractor_y, g.objects.len()), (184, 84, 15));
    let sum: i64 = g.objects.iter().map(|o| o.x as i64 * 7 + o.y as i64 * 13).sum();
    assert_eq!(sum, 46563);
    for t in 0..400 {
        let dx = if t % 50 < 25 { 10 } else { -10 };
        let dy = if t % 70 < 35 { 10 } else { -10 };
        g.tick_ship(&a, dx, dy, t % 9 == 0);
        assert!(!g.ship_destroyed);
    }
    let s = &g.ship;
    assert_eq!((s.x, s.y, s.sx, s.sy, s.delx, s.dely, s.dir), (287, 230, 18404, 14782, -118, -6, 18));
}
