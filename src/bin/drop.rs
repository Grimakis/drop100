use model100_core::{
    CPU_CLOCK_HZ, Dvi, Machine, MachineConfig, MatrixKey, RamSize, RomImage, debug,
};
use model100_session::{FileImport, Playback};
use std::{
    collections::HashMap,
    fs,
    io::{Read, Write},
};
const KEYS: [(u8, u8); 16] = [
    (1, 0), // A
    (1, 2), // D
    (2, 1), // W
    (1, 1), // S
    (0, 0),
    (0, 1),
    (6, 0),
    (3, 1),
    (0, 6), // M
    (2, 0),
    (2, 5),
    (0, 5),
    (0, 2), // C
    (1, 6), // J
    (1, 7), // K
    (6, 7), // Enter
];
fn keys(m: &mut Machine, k: u16) {
    for (i, (col, row)) in KEYS.into_iter().enumerate() {
        m.set_key(MatrixKey::new(col, row).unwrap(), k & (1 << i) != 0);
    }
}
fn advance(m: &mut Machine, ms: u64) {
    m.run_cycles(ms * u64::from(CPU_CLOCK_HZ) / 1000);
}
fn tap(m: &mut Machine, k: u16) {
    keys(m, k);
    advance(m, 45);
    keys(m, 0);
    advance(m, 110);
}
fn type_line(m: &mut Machine, s: &str) {
    let mut p = Playback::new(FileImport::text(format!("{s}\n").as_bytes()).unwrap(), m);
    while !p.update(m) {
        m.run_cycles((p.next_cycle() - m.rtc_cycles()) as u64);
    }
    advance(m, 250);
}
fn text(m: &Machine) -> String {
    String::from_utf8_lossy(&m.dvi().unwrap().text())
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}
#[path = "../../music/verify.rs"]
mod music;
#[path = "relocation/mod.rs"]
mod relocation;

fn menu(model: &str, disk: Option<Vec<u8>>) -> Machine {
    let read = |f: &str| fs::read(format!("../rust-m100-core/roms/dvi/{f}")).unwrap();
    let mut d = Dvi::new(read("m40.rom"), read("m17.rom")).unwrap();
    d.mount(0, Some(read("DVI.DAT"))).unwrap();
    d.mount(1, disk).unwrap();
    let rom =
        RomImage::system(fs::read(format!("../VirtualT/ROMs/M{model}rom.bin")).unwrap()).unwrap();
    let mut m = Machine::new(
        MachineConfig {
            ram_size: RamSize::KiB32,
        },
        rom,
    );
    m.set_dvi(Some(d));
    m.reset();
    m.run_cycles(40_000_000);
    m
}
fn enter_basic(m: &mut Machine) {
    m.set_key(MatrixKey::new(6, 7).unwrap(), true);
    advance(m, 70);
    m.release_keys();
    advance(m, 500);
}
fn boot(model: &str, disk: Option<Vec<u8>>) -> Machine {
    let mut m = menu(model, disk);
    enter_basic(&mut m);
    for s in ["CLEAR 256,49152", "SCREEN 1", "WIDTH 80"] {
        type_line(&mut m, s);
    }
    assert_eq!(m.peek_memory(0xf5f5), 192);
    assert_eq!(m.dvi().unwrap().columns(), 80);
    m
}
fn load(m: &mut Machine) {
    let co = fs::read("build/DROP.CO").unwrap();
    assert_eq!(co[0..2], [0, 192]);
    assert_eq!(co[4..6], [0, 192]);
    assert_eq!(
        co.len(),
        6 + usize::from(u16::from_le_bytes([co[2], co[3]]))
    );
    debug::load_ram(m, 0xc000, &co[6..]).unwrap();
    type_line(m, "CALL 49152");
    advance(m, 400);
    assert!(
        text(m).contains("SPACE TO START"),
        "{} {:?}",
        text(m),
        m.registers()
    );
}
fn formatted() -> Vec<u8> {
    let mut m = boot("100", Some(vec![0; 184320]));
    type_line(&mut m, "RUN\"0:FORMAT\"");
    advance(&mut m, 2300);
    type_line(&mut m, "1");
    type_line(&mut m, "");
    type_line(&mut m, "Y");
    advance(&mut m, 18000);
    eprintln!("{}", text(&m));
    assert!(text(&m).contains("FORMAT COMPLETE"));
    m.dvi().unwrap().disk_image(1).unwrap().to_vec()
}
fn disk() {
    let mut m = boot("100", Some(formatted()));
    let co = fs::read("build/DROP.CO").unwrap();
    debug::load_ram(&mut m, 49152, &co[6..]).unwrap();
    type_line(
        &mut m,
        &format!("SAVEM\"1:DROP\",49152,{},49152", 49152 + co.len() - 7),
    );
    advance(&mut m, 3000);
    type_line(&mut m, "LFILES 1");
    advance(&mut m, 4500);
    eprintln!("{}", text(&m));
    let image = m.dvi().unwrap().disk_image(1).unwrap().to_vec();
    let mut fresh = boot("100", Some(image.clone()));
    type_line(&mut fresh, "LOADM\"1:DROP\"");
    advance(&mut fresh, 11000);
    eprintln!("{}", text(&fresh));
    assert!(
        co[6..]
            .iter()
            .enumerate()
            .all(|(i, &c)| fresh.peek_memory(49152 + i as u16) == c)
    );
    type_line(&mut fresh, "CALL 49152");
    advance(&mut fresh, 500);
    assert!(text(&fresh).contains("SPACE TO START"));
    fs::write("build/DROP.DAT", image).unwrap();
}
fn main() {
    let args = std::env::args().collect::<Vec<_>>();
    if args[1] == "music" {
        return music::run();
    }
    if args[1] == "relocate" {
        return relocation::run();
    }
    if args[1] == "disk" {
        return disk();
    }
    let model = args.get(2).map(String::as_str).unwrap_or("100");
    let mut m = boot(model, None);
    load(&mut m);
    let symbols = fs::read_to_string("build/drop.map").unwrap();
    let a: HashMap<_, _> = symbols
        .lines()
        .map(|l| {
            let (n, v) = l.split_once(' ').unwrap();
            (n, u16::from_str_radix(v, 16).unwrap())
        })
        .collect();
    if args[1] == "play" {
        m.set_speaker_capture(true);
        let mut input = std::io::stdin().lock();
        let mut out = std::io::stdout().lock();
        let mut key = [0; 2];
        while input.read_exact(&mut key).is_ok() {
            keys(&mut m, u16::from_le_bytes(key));
            m.run_cycles(u64::from(CPU_CLOCK_HZ) / 60);
            if text(&m) == "Ok" {
                break;
            }
            out.write_all(&m.dvi().unwrap().framebuffer()).unwrap();
            let mut audio = [0f32; 800];
            m.read_speaker(&mut audio);
            let mut buf = [0u8; 3200];
            for (dst, v) in buf.chunks_exact_mut(4).zip(audio) {
                dst.copy_from_slice(&(v * 0.28).to_le_bytes());
            }
            out.write_all(&buf).unwrap();
            out.flush().unwrap();
        }
        return;
    }
    verify(m, &a, model);
}
type Map<'a> = HashMap<&'a str, u16>;
fn write(m: &mut Machine, addr: u16, buf: &[u8]) {
    debug::load_ram(m, addr, buf).unwrap();
}
fn get(m: &Machine, addr: u16, n: u16) -> Vec<u8> {
    (addr..addr + n).map(|p| m.peek_memory(p)).collect()
}
fn sync(m: &mut Machine, a: &Map) {
    for _ in 0..150_000 {
        if m.registers().pc == a["loop"] {
            return;
        }
        m.step_instruction().unwrap();
    }
    panic!("failed to reach main loop {:?}", m.registers())
}
// Isolate a native subroutine with a CALL in scratch RAM on a cloned guest.
fn call(m: &mut Machine, addr: u16) -> bool {
    let [lo, hi] = addr.to_le_bytes();
    write(m, 0xd800, &[0xcd, lo, hi]);
    debug::set_pc(m, 0xd800);
    for _ in 0..25000 {
        if m.registers().pc == 0xd803 {
            return m.registers().flags & 1 == 0;
        }
        m.step_instruction().unwrap();
    }
    panic!("routine {addr:x} timed out")
}
fn tile(m: &Machine, a: &Map) -> u8 {
    m.peek_memory(a["tiles"] + u16::from(m.peek_memory(a["piece"])))
}

fn check_tiles(base: &Machine, a: &Map) {
    let mut seen = std::collections::HashSet::new();
    for id in 0..7 {
        let mut m = base.clone();
        write(&mut m, a["upcoming"], &[id]);
        call(&mut m, a["instruments"]);
        call(&mut m, a["fence"]);
        let video = m.dvi().unwrap().text();
        let ink = video[541..549]
            .iter()
            .chain(&video[621..629])
            .copied()
            .filter(|&c| c != 32)
            .collect::<Vec<_>>();
        assert_eq!(ink.len(), 8);
        assert!(seen.insert(ink[0]));
        assert!(ink.iter().all(|&c| c == ink[0]));
        debug::set_pc(&mut m, a["spawn"]);
        advance(&mut m, 120);
        assert_eq!(tile(&m, a), ink[0]);
        check_board(&m, a);
        tap(&mut m, 32);
        check_board(&m, a);
        tap(&mut m, 64);
        check_board(&m, a);
        let locked = get(&m, a["desired"], 228)
            .into_iter()
            .filter(|&c| c != 32)
            .collect::<Vec<_>>();
        assert_eq!(locked, vec![ink[0]; 4]);
    }
}

fn check_hold(game: &Machine, a: &Map) {
    let mut m = game.clone();
    let first = m.peek_memory(a["piece"]);
    let next = m.peek_memory(a["upcoming"]);
    assert_eq!(m.peek_memory(a["reserve"]), 7);
    tap(&mut m, 4096); // C remains available for initials only.
    assert_eq!(m.peek_memory(a["reserve"]), 7);
    assert_eq!(m.peek_memory(a["piece"]), first);
    assert_eq!(m.peek_memory(a["upcoming"]), next);
    tap(&mut m, 16384);
    assert_eq!(m.peek_memory(a["turn"]), 1);
    tap(&mut m, 8192);
    assert_eq!(m.peek_memory(a["turn"]), 0);
    tap(&mut m, 32768);
    assert_eq!(m.peek_memory(a["piece"]), next);
    assert_eq!(m.peek_memory(a["reserve"]), first);
    let queue = m.peek_memory(a["upcoming"]);
    tap(&mut m, 32768);
    assert_eq!(m.peek_memory(a["piece"]), next);
    assert_eq!(m.peek_memory(a["upcoming"]), queue);
    check_board(&m, a);
    tap(&mut m, 64);
    let after = m.peek_memory(a["upcoming"]);
    let count = m.peek_memory(a["count"]);
    tap(&mut m, 32768);
    assert_eq!(m.peek_memory(a["piece"]), first);
    assert_eq!(m.peek_memory(a["reserve"]), queue);
    assert_eq!(m.peek_memory(a["upcoming"]), after);
    assert_eq!(m.peek_memory(a["count"]), count);
    assert_eq!(get(&m, a["x"], 3), [4, 0, 0]);
    check_board(&m, a);
    println!("Enter hold, repeat rejection, swap, queue and C ignored OK");
    // Disk games initialize through the actual menu in standings().
    if !a.contains_key("startspeed") {
        return;
    }
    debug::set_pc(&mut m, a["newgame"]);
    advance(&mut m, 250);
    assert_eq!(get(&m, a["reserve"], 2), [7, 0]);
    check_board(&m, a);
    println!("J/K turns, hold, repeat rejection, swap, queue and restart OK");
}

fn check_board(m: &Machine, a: &Map) {
    let mut plane = get(m, a["desired"], 228);
    if m.peek_memory(a["mode"]) == 0 {
        for i in get(m, a["cells"], 4) {
            assert_eq!(plane[i as usize], 32);
            plane[i as usize] = tile(m, a);
        }
    }
    assert_eq!(plane, get(m, a["shadow"], 228));
    let text = m.dvi().unwrap().text();
    for (i, c) in plane.iter().enumerate() {
        let at = (i / 12 + 3) * 80 + 28 + (i % 12) * 2;
        assert_eq!(text[at..at + 2], [*c, *c], "screen cell {i}");
    }
    assert_eq!(text[412..418], get(m, a["score"], 6));
    assert_eq!(text[972..975], get(m, a["lines"], 3));
    for (field, start) in [("upcoming", 541), ("reserve", 941)] {
        let id = u16::from(m.peek_memory(a[field]));
        assert!(id <= 7);
        let glyph = m.peek_memory(a["tiles"] + id);
        for row in 0..2 {
            let mask = m.peek_memory(a["previews"] + id * 2 + row);
            for col in 0..8 {
                let expected = if mask & (128 >> col) != 0 { glyph } else { 32 };
                assert_eq!(text[start + usize::from(row) * 80 + col], expected);
            }
        }
    }
}
// Exercise the native scoring routine one row at a time, including
// further clears after the cap. Check the actual DVI digits at every level.
fn progression(base: &Machine, a: &Map) {
    let mut m = base.clone();
    for rows in 0..=210u16 {
        if rows != 0 {
            write(&mut m, a["removed"], &[1]);
            call(&mut m, a["account"]);
        }
        let level = (rows / 10).min(20) as u8;
        let ticks = [
            227, 210, 193, 176, 159, 141, 120, 94, 73, 47, 43, 39, 34, 30, 26, 26, 21, 21, 17, 17,
            13,
        ][level as usize];
        assert_eq!(m.peek_memory(a["level"]), level);
        assert_eq!(m.peek_memory(a["speed"]), ticks);
        assert_eq!(m.peek_memory(a["quota"]), 10 - (rows % 10) as u8);
        if rows % 10 == 0 {
            call(&mut m, a["timer"]);
            assert_eq!(m.peek_memory(a["gravity"]), ticks);
            call(&mut m, a["instruments"]);
            call(&mut m, a["fence"]);
            assert_eq!(
                &m.dvi().unwrap().text()[1212..1214],
                format!("{level:02}").as_bytes()
            );
        }
    }
    let mut crossing = base.clone();
    for n in [4, 4, 4] {
        dispatch(&mut crossing, a, n);
    }
    assert_eq!(crossing.peek_memory(a["level"]), 1);
    assert_eq!(crossing.peek_memory(a["quota"]), 8);
    assert_eq!(crossing.peek_memory(a["speed"]), 210);
    println!("Enter hold, repeat rejection, swap, queue and C ignored OK");
    // Disk games initialize through the actual menu in standings().
    if !a.contains_key("startspeed") {
        return;
    }
    debug::set_pc(&mut m, a["newgame"]);
    advance(&mut m, 250);
    assert_eq!(m.peek_memory(a["speed"]), 227);
    assert_eq!(m.peek_memory(a["level"]), 0);
    assert_eq!(&m.dvi().unwrap().text()[1212..1214], b"00");
    println!("21 gravity levels, CRT digits, cap and restart OK");
}

// Run on clones of both the fixed and disk games. 8 = S, 1 = A, 2 = D.
fn check_lock_timing(base: &Machine, a: &Map) {
    let mut m = base.clone();
    sync(&mut m, a);
    write(&mut m, a["gravity"], &[80]);
    let y = m.peek_memory(a["y"]);
    keys(&mut m, 8);
    let mut steps = vec![];
    for ms in 1..=180 {
        advance(&mut m, 1);
        if m.peek_memory(a["y"]) > y + steps.len() as u8 {
            steps.push(ms);
        }
    }
    assert_eq!(steps.len(), 4, "{steps:?}");
    assert!(steps[0] <= 10);
    assert!(steps.windows(2).all(|s| (47..=55).contains(&(s[1]-s[0]))));
    let frozen = m.peek_memory(a["gravity"]);
    assert!((78..=80).contains(&frozen), "{frozen}");
    for direction in [1, 2, 3] {
        let mut slide = m.clone();
        keys(&mut slide, 8 | direction);
        advance(&mut slide, 120);
        sync(&mut slide, a);
        assert_eq!(slide.peek_memory(a["y"]), y+4);
        assert_eq!(slide.peek_memory(a["x"]), [0,3,5,4][direction as usize]);
        assert!((42..=53).contains(&slide.peek_memory(a["gravity"])));
        check_board(&slide, a);
        keys(&mut slide, 8);
        advance(&mut slide, 35);
        assert_eq!(slide.peek_memory(a["y"]), y+5);
    }
    keys(&mut m, 0);
    advance(&mut m, 260);
    assert_eq!(m.peek_memory(a["y"]), y+4);
    advance(&mut m, 90);
    assert_eq!(m.peek_memory(a["y"]), y+5);

    // Land an O on the floor or stack with a nearly expired gravity clock.
    for row in [12u8, 17] {
        let mut m = base.clone();
        sync(&mut m, a);
        if row == 12 {
            write(&mut m, a["desired"] + 14*12 + 3, b"####");
        }
        let p = (row-1)*12 + 4;
        write(&mut m, a["piece"], &[1, 2, 4, row-1, 0]);
        write(&mut m, a["cells"], &[p, p+1, p+12, p+13]);
        write(&mut m, a["gravity"], &[50]);
        keys(&mut m, 8);
        advance(&mut m, 30);
        assert_eq!(m.peek_memory(a["y"]), row);
        let mut natural = m.clone();
        keys(&mut natural, 8 | 1 | 32);
        advance(&mut natural, 110);
        assert_eq!(natural.peek_memory(a["x"]), 3);
        assert_eq!(natural.peek_memory(a["turn"]), 1);
        assert_eq!(get(&natural, a["score"], 6), b"000000");
        keys(&mut natural, 0);
        advance(&mut natural, 175);
        assert_eq!(get(&natural, a["score"], 6), b"000010");

        // A fresh S press grounded with a ready soft timer should lock now.
        let mut tap_down = m.clone();
        keys(&mut tap_down, 0);
        advance(&mut tap_down, 65);
        keys(&mut tap_down, 8);
        advance(&mut tap_down, 35);
        assert_eq!(get(&tap_down, a["score"], 6), b"000010");

        // Held S locks at the next soft step and cannot run into the next piece.
        advance(&mut m, 350);
        assert_eq!(get(&m, a["score"], 6), b"000010");
        assert_eq!(m.peek_memory(a["y"]), 0);
        check_board(&m, a);
        keys(&mut m, 0);
        advance(&mut m, 35);
        keys(&mut m, 8);
        advance(&mut m, 30);
        assert_eq!(m.peek_memory(a["y"]), 1);
    }
    println!("Soft steps at {steps:?} ms, gravity retention, slides, floor/stack locks and re-arm OK");
}

fn routines(base: &Machine, a: &Map) {
    check_lock_timing(base, a);
    check_hold(base, a);
    progression(base, a);
    let mut m = base.clone();
    // Independent clockwise coordinate transform, including occupied-cell rejection.
    for (piece, shape) in [
        "1111", "11/11", "010/111", "100/111", "001/111", "011/110", "110/011",
    ]
    .iter()
    .enumerate()
    {
        let mut points: Vec<(u8, u8)> = shape
            .split('/')
            .enumerate()
            .flat_map(|(y, row)| {
                row.bytes()
                    .enumerate()
                    .filter(|&(_, c)| c == 49)
                    .map(move |(x, _)| (x as u8, y as u8))
            })
            .collect();
        write(&mut m, a["piece"], &[piece as u8]);
        for r in 0..4 {
            let w = points.iter().map(|p| p.0).max().unwrap() + 1;
            let h = points.iter().map(|p| p.1).max().unwrap() + 1;
            for (x, y, ok) in [
                (0, 0, true),
                (12 - w, 19 - h, true),
                (255, 0, false),
                (13 - w, 0, false),
                (0, 20 - h, false),
            ] {
                write(&mut m, a["tx"], &[x, y, r]);
                assert_eq!(call(&mut m, a["attempt"]), ok, "{piece} {r} {x} {y}");
                if ok {
                    let mut indices: Vec<_> = points
                        .iter()
                        .map(|&(dx, dy)| (dy + y) * 12 + dx + x)
                        .collect();
                    indices.sort();
                    assert_eq!(indices, get(&m, a["cells"], 4));
                    for i in indices {
                        let pos = a["desired"] + u16::from(i);
                        write(&mut m, pos, b"#");
                        assert!(!call(&mut m, a["attempt"]));
                        write(&mut m, pos, b" ");
                    }
                }
            }
            for (x, y) in &mut points {
                (*x, *y) = (h - 1 - *y, *x)
            }
        }
    }
    write(&mut m, a["count"], &[0]);
    for _ in 0..100 {
        let mut bag = Vec::new();
        for _ in 0..7 {
            call(&mut m, a["draw"]);
            bag.push(m.registers().a);
        }
        bag.sort();
        assert_eq!(bag, [0, 1, 2, 3, 4, 5, 6]);
    }
    let mut seed = 271828u32;
    for _ in 0..200 {
        let mut board = [32u8; 228];
        for row in board.chunks_mut(12) {
            for c in row {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                if seed >> 28 > 1 {
                    *c = b'A' + (seed % 20) as u8
                }
            }
        }
        let mut expected: Vec<_> = board
            .chunks(12)
            .filter(|r| r.contains(&32))
            .flatten()
            .copied()
            .collect();
        let n = 228 - expected.len();
        expected.splice(..0, vec![32; n]);
        write(&mut m, a["desired"], &board);
        call(&mut m, a["compact"]);
        assert_eq!(expected, get(&m, a["desired"], 228));
        assert_eq!(n / 12, m.peek_memory(a["removed"]) as usize);
    }
}
// Fill the bottom rows except for a vertical I. Use real key input to lock it.
fn prepare_clear(m: &mut Machine, a: &Map, n: u8) {
    sync(m, a);
    let mut board = [32; 228];
    for i in 0..n as usize {
        let start = 216 - 12 * i;
        board[start..start + 12].fill(b'#');
        board[start + 4] = 32;
    }
    write(m, a["desired"], &board);
    write(m, a["piece"], &[0, 2, 4, 0, 1]);
    write(m, a["cells"], &[4, 16, 28, 40]);
    write(m, a["gravity"], &[180]);
}
fn dispatch(m: &mut Machine, a: &Map, n: u8) {
    prepare_clear(m,a,n);
    tap(m, 64);
    check_board(m, a);
    assert_eq!(m.peek_memory(a["removed"]), n);
}
fn verify(mut m: Machine, a: &Map, model: &str) {
    // Reject invalid launch conditions before touching the game workspace.
    for (address, bad) in [(0xf5f4, 1), (0xf5f5, 0xb0), (0xf63c, 40)] {
        let mut invalid = m.clone();
        sync(&mut invalid, a);
        let workspace = get(&invalid, a["desired"], a["state_end"] - a["desired"]);
        write(&mut invalid, address, &[bad]);
        call(&mut invalid, a["entry"]);
        assert_eq!(
            workspace,
            get(&invalid, a["desired"], a["state_end"] - a["desired"])
        );
    }
    let vectors = get(&m, 0xf5f9, 12);
    let boot_disk = m.dvi().unwrap().disk_image(0).unwrap().to_vec();
    let before = get(
        &m,
        0xc000,
        fs::metadata("build/DROP.CO").unwrap().len() as u16 - 6,
    );
    tap(&mut m, 64);
    sync(&mut m, a);
    check_board(&m, a);
    measure(&m, a, model);
    routines(&m, a);
    check_tiles(&m, a);
    let base = m.clone();
    // Release and re-press faster than gravity, then hold rotation for 300 ms.
    for _ in 0..3 {
        keys(&mut m, 32);
        advance(&mut m, 17);
        keys(&mut m, 0);
        advance(&mut m, 30);
    }
    assert_eq!(m.peek_memory(a["turn"]), 3);
    keys(&mut m, 32);
    advance(&mut m, 300);
    assert_eq!(m.peek_memory(a["turn"]), 0);
    m = base.clone();
    for n in 1..=4 {
        let mut fixture = base.clone();
        dispatch(&mut fixture, a, n);
        assert_eq!(
            get(&fixture, a["score"], 6),
            format!("{:06}", 10 + 100 * u32::from(n).pow(2)).as_bytes()
        );
    }
    dispatch(&mut m, a, 4);
    dispatch(&mut m, a, 1);
    assert_eq!(get(&m, a["score"], 6), b"001770");
    assert_eq!(m.peek_memory(a["level"]), 0);
    assert_eq!(m.peek_memory(a["chain"]), 2);
    assert_eq!(m.peek_memory(a["speed"]), 227);
    m = base.clone();
    tap(&mut m, 1 | 4 | 8); // A + W + S
    assert_eq!(m.peek_memory(a["sound"]), 1);
    assert_eq!(m.peek_memory(a["x"]), 3);
    assert_eq!(m.peek_memory(a["turn"]), 1);
    assert_eq!(m.peek_memory(a["y"]), 0);
    tap(&mut m, 16);
    assert_eq!(m.peek_memory(a["turn"]), 0);
    tap(&mut m, 4);
    assert_eq!(m.peek_memory(a["turn"]), 1);
    keys(&mut m, 2);
    advance(&mut m, 130);
    assert_eq!(m.peek_memory(a["x"]), 4);
    advance(&mut m, 300);
    assert!(m.peek_memory(a["x"]) >= 7);
    keys(&mut m, 0);
    advance(&mut m, 100);
    tap(&mut m, 128);
    assert_eq!(m.peek_memory(a["mode"]), 1);
    let paused = get(&m, a["x"], 3);
    advance(&mut m, 2200);
    tap(&mut m, 64);
    assert_eq!(paused, get(&m, a["x"], 3));
    tap(&mut m, 128);
    advance(&mut m, 950);
    assert!(m.peek_memory(a["y"]) > paused[1]);
    tap(&mut m, 256);
    assert_eq!(m.peek_memory(a["sound"]), 0);
    tap(&mut m, 512);
    tap(&mut m, 2048);
    assert_eq!(m.peek_memory(a["mode"]), 0);
    let mut games = 0;
    let mut drops = 0;
    let mut seed = 123u32;
    for i in 0..240 {
        seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
        let dir = if seed & 0x1000 == 0 { 1 } else { 2 };
        for _ in 0..((seed >> 24) % 5) {
            tap(&mut m, dir);
        }
        if seed & 0x100 != 0 {
            tap(&mut m, 32);
        }
        sync(&mut m, a);
        if m.peek_memory(a["mode"]) == 0 {
            let next = m.peek_memory(a["upcoming"]);
            let before = get(&m, a["gravity"], 24);
            tap(&mut m, 64);
            assert_eq!(
                m.peek_memory(a["piece"]),
                next,
                "{i} {before:?} -> {:?} {:?}",
                get(&m, a["gravity"], 24),
                m.registers()
            );
            drops += 1;
        }
        check_board(&m, a);
        if i == 7 && model == "100" {
            let mut capture = m.clone();
            tap(&mut capture, 32768);
            check_board(&capture, a);
            fs::write("build/game.raw", capture.dvi().unwrap().framebuffer()).unwrap();
        }
        if m.peek_memory(a["mode"]) == 3 {
            let high = get(&m, a["best"], 6);
            tap(&mut m, 64);
            assert_eq!(get(&m, a["best"], 6), high);
            assert_eq!(get(&m, a["score"], 6), b"000000");
            check_board(&m, a);
            games += 1;
        }
    }
    assert!(games > 0);
    for _ in 0..2 {
        tap(&mut m, 512);
        tap(&mut m, 1024);
        advance(&mut m, 600);
        assert_eq!(text(&m), "Ok");
        assert_eq!(vectors, get(&m, 0xf5f9, 12));
        assert_eq!(before, get(&m, 0xc000, before.len() as u16));
        assert_eq!(boot_disk, m.dvi().unwrap().disk_image(0).unwrap());
        type_line(&mut m, "CALL 49152");
        advance(&mut m, 400);
        assert!(text(&m).contains("SPACE TO START"));
        tap(&mut m, 64);
    }
    println!(
        "{model}: 28 orientations, 100 bags, 200 randomized compactions, input, combo, level, {drops} drops, {games} restarts, 2 exits OK"
    );
}

// Measure through the machine's own input and display paths. Sample the
// character plane every ~0.1 ms, outside the instruction loop being tested.
fn measure(base: &Machine, a: &Map, model: &str) {
    let mut csv = String::from("path,offset_cycles,sample_cycles,visible_cycles\n");
    for busy in [false, true] {
        for i in 0..32 {
            let mut m = base.clone();
            if busy {
                keys(&mut m, 32);
                for _ in 0..50000 {
                    if m.registers().pc == a["render"] {
                        break;
                    }
                    m.step_instruction().unwrap();
                }
                assert_eq!(m.registers().pc, a["render"]);
                keys(&mut m, 0);
            }
            let delay = i * 317;
            m.run_cycles(delay);
            let start = m.cycles();
            keys(&mut m, 1);
            while m.peek_memory(a["held"]) & 16 == 0 {
                assert!(m.cycles() - start < 100000);
                m.step_instruction().unwrap();
            }
            let sample = m.cycles() - start;
            loop {
                m.run_cycles(240);
                assert!(m.cycles() - start < 300000);
                if m.peek_memory(a["x"]) != 3 {
                    continue;
                }
                let cells = get(&m, a["cells"], 4);
                let video = m.dvi().unwrap().text();
                if (0..228usize).all(|i| {
                    let pos = (i / 12 + 3) * 80 + 28 + i % 12 * 2;
                    let ink = if cells.contains(&(i as u8)) {
                        tile(&m, a)
                    } else {
                        32
                    };
                    video[pos..pos + 2] == [ink, ink]
                }) {
                    break;
                }
            }
            csv += &format!(
                "{},{delay},{sample},{}\n",
                if busy { "turn" } else { "idle" },
                m.cycles() - start
            );
        }
    }
    fs::write(format!("docs/input-{model}.csv"), csv).unwrap();
}
