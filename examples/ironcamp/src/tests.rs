use super::*;
use std::collections::VecDeque;

/// Starts stage `i` and skips the start light.
fn play(i: usize) -> Game {
    let mut g = Game { stage: i, ..Default::default() };
    g.new_game();
    for t in g.tanks.iter_mut() {
        t.spawn = 0;
    }
    g
}

fn me(g: &Game) -> &Tank {
    g.tanks.iter().find(|t| t.is_player()).unwrap()
}

fn me_mut(g: &mut Game) -> &mut Tank {
    g.tanks.iter_mut().find(|t| t.is_player()).unwrap()
}

/// Holds `bits` and runs `n` frames (it sets the keys again in each frame).
fn run(g: &mut Game, bits: u32, n: u32) {
    for _ in 0..n {
        g.keys.set(bits);
        g.step();
    }
}

/// Finds whether a tank can drive from `from` to `to` in steps of 8 pixels. Ignores bricks, because shots break them.
fn reach(g: &Game, from: (i32, i32), to: (i32, i32)) -> bool {
    let solid = |x: i32, y: i32| {
        if x < 0 || y < 0 || x + 16 > FIELD || y + 16 > FIELD {
            return true;
        }
        (y / CELL..=(y + 15) / CELL).any(|cy| (x / CELL..=(x + 15) / CELL).any(|cx| matches!(g.ground[cy as usize][cx as usize], Ground::Steel | Ground::Water)))
    };
    let mut seen = vec![false; 400];
    let mut q = VecDeque::from([from]);
    while let Some((x, y)) = q.pop_front() {
        if (x, y) == to {
            return true;
        }
        for (dx, dy) in [(8, 0), (-8, 0), (0, 8), (0, -8)] {
            let (nx, ny) = (x + dx, y + dy);
            if solid(nx, ny) {
                continue;
            }
            let k = (ny / 8 * 20 + nx / 8) as usize;
            if !seen[k] {
                seen[k] = true;
                q.push_back((nx, ny));
            }
        }
    }
    false
}

#[test]
fn every_level_loads_and_is_open() {
    for i in 0..LEVELS.len() {
        let mut g = Game::default();
        g.load_map(i);
        for row in LEVELS[i] {
            assert_eq!(row.chars().count(), 10, "stage {} has a row that is not 10 characters long", i + 1);
        }
        assert_eq!(MIXES[i].iter().map(|&n| n as usize).sum::<usize>(), PER_STAGE, "stage {} does not have twenty enemy tanks", i + 1);
        for &at in GATES.iter().chain(HOMES.iter()) {
            assert!(!g.blocked(at.0, at.1, 16, 16), "stage {}: {:?} is blocked", i + 1, at);
        }
        // Each gate has a path to the block just above the camp, and so does the player 1 start point.
        for &at in GATES.iter().chain(HOMES.iter()) {
            assert!(reach(&g, at, (72, 120)), "stage {}: no path from {:?} to the camp", i + 1, at);
        }
    }
}

#[test]
fn a_shot_takes_a_strip_off_a_brick() {
    let mut g = play(0);
    g.tanks.retain(|t| t.is_player());
    // In the first stage, the second column from the left is brick from row 1 to row 4 (rows count from 0):
    // pixels x 16..32, y 16..80. Put the tank below it and fire up.
    let t = me_mut(&mut g);
    (t.x, t.y, t.dir) = (16, 80, Dir::Up);
    assert!(g.bricks[19][4] && g.bricks[18][4]);
    g.fire(0);
    for _ in 0..30 {
        g.move_shots();
    }
    // The lowest row of small pieces (row 19) lost a strip 16 pixels wide. The row above it is still there.
    assert!((4..8).all(|mx| !g.bricks[19][mx]), "{:?}", &g.bricks[19][..10]);
    assert!((4..8).all(|mx| g.bricks[18][mx]));
}

#[test]
fn steel_and_water_stop_a_tank_and_steel_stops_a_shot() {
    let mut g = play(2);
    g.tanks.retain(|t| t.is_player());
    // In the third stage, the fourth row is water: y 48..64.
    assert_eq!(g.ground[6][0], Ground::Water);
    let t = me_mut(&mut g);
    (t.x, t.y, t.dir) = (0, 72, Dir::Up);
    for _ in 0..40 {
        g.drive(0, Dir::Up, 16);
    }
    assert_eq!(me(&g).y, 64, "the tank went into the water");
    // The steel in the middle of the first stage: a shot does not break it.
    let mut g = play(0);
    g.tanks.retain(|t| t.is_player());
    assert_eq!(g.ground[6][8], Ground::Steel);
    let t = me_mut(&mut g);
    (t.x, t.y, t.dir) = (64, 64, Dir::Up);
    g.fire(0);
    for _ in 0..30 {
        g.move_shots();
    }
    assert_eq!(g.ground[6][8], Ground::Steel);
    assert!(g.shots.is_empty());
    // At full power, a shot breaks it.
    me_mut(&mut g).level = 3;
    g.fire(0);
    for _ in 0..30 {
        g.move_shots();
    }
    assert_eq!(g.ground[7][8], Ground::Open);
}

#[test]
fn turning_snaps_to_the_grid() {
    let mut g = play(0);
    g.tanks.retain(|t| t.is_player());
    // In the first stage, row 0 is empty. At y = 3, turn right: the tank aligns to y = 0. Then turn down at x = 5.
    let t = me_mut(&mut g);
    (t.x, t.y, t.dir) = (0, 3, Dir::Up);
    g.drive(0, Dir::Right, 16);
    assert_eq!(me(&g).y, 0);
    let t = me_mut(&mut g);
    (t.x, t.y, t.dir) = (5, 0, Dir::Right);
    g.drive(0, Dir::Down, 16);
    assert_eq!(me(&g).x, 8, "5 is nearer to 8");
}

#[test]
fn shield_saves_the_player_and_base_hit_ends_the_game() {
    let mut g = play(0);
    let lives = g.lives[0];
    let (x, y) = (me(&g).x, me(&g).y);
    // A new tank has a shield: an enemy shot does nothing.
    assert!(me(&g).shield > 0);
    g.shots.push(Shot { x: x + 6, y: y + 2, dir: Dir::Down, owner: 99, from_player: false, speed: 3, pierce: false, alive: true });
    g.move_shots();
    g.move_shots();
    assert!(g.tanks.iter().any(|t| t.is_player()));
    // Without a shield: a hit costs one life.
    me_mut(&mut g).shield = 0;
    g.shots.push(Shot { x: x + 6, y: y + 2, dir: Dir::Down, owner: 99, from_player: false, speed: 3, pierce: false, alive: true });
    g.move_shots();
    g.move_shots();
    assert!(!g.tanks.iter().any(|t| t.is_player()));
    assert_eq!(g.lives[0], lives - 1);
    assert!(g.over.is_none());
    // A shot hits the camp: the game is lost.
    g.shots.push(Shot { x: BASE.0 + 6, y: BASE.1 - 6, dir: Dir::Down, owner: 99, from_player: false, speed: 3, pierce: false, alive: true });
    // The brick ring above the camp is in the way: remove it.
    for &(cx, cy) in &RING {
        g.set_brick_cell(cx, cy, false);
    }
    for _ in 0..5 {
        g.move_shots();
    }
    assert!(!g.base_alive);
    assert!(g.over.is_some());
}

#[test]
fn shovel_turns_the_ring_to_steel_and_back() {
    let mut g = play(0);
    g.apply(Bonus::Shovel, 0);
    for &(cx, cy) in &RING {
        assert_eq!(g.ground[cy][cx], Ground::Steel);
    }
    g.tanks.retain(|t| t.is_player());
    g.queue.clear();
    for _ in 0..900 {
        g.keys.set(0);
        g.step();
    }
    for &(cx, cy) in &RING {
        assert_eq!(g.ground[cy][cx], Ground::Open);
        assert!(g.bricks[cy * 2][cx * 2]);
    }
}

#[test]
fn clock_freezes_enemies() {
    let mut g = play(0);
    run(&mut g, 0, 120);
    let e = g.tanks.iter().find(|t| !t.is_player() && t.active()).cloned().expect("an enemy tank came out");
    let i = g.tanks.iter().position(|t| t.is_player()).unwrap();
    g.apply(Bonus::Clock, i);
    run(&mut g, 0, 100);
    let now = g.tanks.iter().find(|t| t.id == e.id).unwrap();
    assert_eq!((now.x, now.y), (e.x, e.y));
}

#[test]
fn bomb_and_power_up() {
    let mut g = play(0);
    run(&mut g, 0, 200);
    assert!(g.enemies_alive() > 0);
    let i = g.tanks.iter().position(|t| t.is_player()).unwrap();
    g.apply(Bonus::Power, i);
    g.apply(Bonus::Power, i);
    assert_eq!(me(&g).level, 2);
    let i = g.tanks.iter().position(|t| t.is_player()).unwrap();
    g.apply(Bonus::Bomb, i);
    assert_eq!(g.tanks.iter().filter(|t| !t.is_player() && t.active()).count(), 0);
    // Power 2 can fire two shots at one time.
    let i = g.tanks.iter().position(|t| t.is_player()).unwrap();
    me_mut(&mut g).spawn = 0;
    g.fire(i);
    g.fire(i);
    g.fire(i);
    assert_eq!(g.shots.iter().filter(|s| s.from_player).count(), 2);
}

#[test]
fn armor_takes_four_hits() {
    let mut g = play(0);
    let mut t = Tank::new(500, Kind::Armor, (64, 0));
    t.spawn = 0;
    g.tanks.push(t);
    let i = g.tanks.len() - 1;
    for n in 0..3 {
        g.damage(i);
        assert_eq!(g.tanks[i].hp, 3 - n);
    }
    g.damage(i);
    assert!(!g.tanks.iter().any(|t| t.id == 500));
    assert_eq!(g.killed[3], 1);
    assert_eq!(g.score[0], 400);
}

#[test]
fn clearing_a_stage_goes_to_the_tally_and_the_next_stage() {
    let mut g = play(0);
    g.queue.clear();
    g.tanks.retain(|t| t.is_player());
    run(&mut g, 0, 160);
    assert_eq!(g.mode, Mode::Tally);
    run(&mut g, 0, 200);
    run(&mut g, key::A, 1);
    assert_eq!(g.mode, Mode::Play);
    assert_eq!(g.stage, 1);
    assert_eq!(g.unlocked, 1);
}

#[test]
fn twenty_enemies_with_three_carriers() {
    let mut g = play(0);
    assert_eq!(g.queue.len(), PER_STAGE);
    let mut carriers = 0;
    let mut seen = 0;
    // Remove each tank that comes out, until all twenty are out.
    for _ in 0..20000 {
        g.keys.set(0);
        g.step();
        let fresh: Vec<_> = g.tanks.iter().filter(|t| !t.is_player() && t.spawn == 47).map(|t| t.carrier).collect();
        seen += fresh.len();
        carriers += fresh.iter().filter(|c| **c).count();
        g.tanks.retain(|t| t.is_player() || t.spawn > 0);
        g.base_alive = true;
        g.over = None;
        if let Some(i) = g.tanks.iter().position(|t| t.is_player()) {
            g.tanks[i].shield = 10;
        }
        if g.queue.is_empty() {
            break;
        }
    }
    assert_eq!(seen, PER_STAGE);
    assert_eq!(carriers, 3);
}

#[test]
fn title_follows_the_system_language() {
    use vibeplay::full::native::set_lang;
    let mut g = Game::default();
    g.draw();
    let en = g.frame.pixels.clone();
    set_lang(Lang::Zh);
    g.draw();
    let zh = g.frame.pixels.clone();
    set_lang(Lang::En);
    assert_ne!(en, zh);
}
