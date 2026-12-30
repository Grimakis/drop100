mod replay;
mod audio;
use super::*;
use model100_core::{PortDirection, RamFile, RamFileKind, StopReason};

pub(super) fn install(m: &mut Machine, name: &str, kind: RamFileKind, data: &[u8]) {
    let start = m.cycles();
    while !m.at_ram_file_import_point() {
        assert!(m.cycles() - start < 5000000);
        m.step_instruction().unwrap();
    }
    m.import_ram_file(RamFile::new(name, kind, data).unwrap())
        .unwrap();
    advance(m, 14000);
}

fn word(m: &Machine, a: u16) -> u16 {
    u16::from_le_bytes([m.peek_memory(a), m.peek_memory(a + 1)])
}

fn disk() {
    let mut m = menu("100", Some(formatted()));
    install(
        &mut m,
        "DROP",
        RamFileKind::Basic,
        &fs::read("build/DROP.BA").unwrap(),
    );
    install(
        &mut m,
        "WRITE",
        RamFileKind::Basic,
        &fs::read("build/WRITE.BA").unwrap(),
    );
    enter_basic(&mut m);
    for s in ["SCREEN 1", "WIDTH 80", "LOAD\"DROP\""] {
        type_line(&mut m, s);
        advance(&mut m, 180);
        assert!(!text(&m).contains("Error"), "{}", text(&m));
    }
    // Catch missed shift/quote keystrokes before SAVE can write an empty program.
    let loader = fs::read("build/DROP.BA").unwrap();
    assert!(get(&m, word(&m, 0xf67c), loader.len() as u16) == loader);
    type_line(&mut m, "SAVE\"1:DROP\"");
    advance(&mut m, 16500);
    type_line(&mut m, "RUN\"WRITE\"");
    advance(&mut m, 52000);
    eprintln!("{}", text(&m));
    assert!(text(&m).contains("WRITTEN"));
    fs::write("build/PLAY.DAT", m.dvi().unwrap().disk_image(1).unwrap()).unwrap();
}

fn file(m: &Machine, name: &[u8; 8]) -> u16 {
    let slot = (0xf9ba..0xfa8b)
        .step_by(11)
        .find(|&p| m.peek_memory(p) & 128 != 0 && get(m, p + 3, 8) == name[..])
        .unwrap_or_else(|| panic!("missing {:?} {}", name, text(m)));
    word(m, slot + 1)
}

// Compare tokenized lines without absolute next-line pointers.
fn basic(m: &Machine, mut p: u16) -> Vec<u8> {
    let mut lines = Vec::new();
    while word(m, p) != 0 {
        let next = word(m, p);
        assert!(next > p + 4 && next < word(m, 0xfbae));
        lines.extend(get(m, p + 2, next - p - 2));
        p = next;
    }
    lines
}

// Count the tokenized program, every scalar and both integer arrays.
// The interpreter's pre-existing stack and string pool are unchanged.
fn allocation(m: &Machine) -> u64 {
    let size =
        fs::metadata("build/DROP.BA").unwrap().len() + u64::from(word(m, 0xfbb6) - word(m, 0xfbb2));
    assert!(size < 4096, "allocation {size}");
    size
}

// Monitor OUT 80h as well as video RAM. A clear followed by an identical
// redraw would pass a final screenshot comparison.
fn setting(m: &mut Machine, key: u16, at: usize, value: &[u8]) {
    let mut expected = m.dvi().unwrap().text();
    expected[at..at + value.len()].copy_from_slice(value);
    let mut wire = Vec::new();
    keys(m, key);
    for ms in 0..155 {
        if ms == 45 {
            keys(m, 0);
        }
        let end = m.cycles() + u128::from(CPU_CLOCK_HZ) / 1000;
        while m.cycles() < end {
            match m.run_until_port_access((end - m.cycles()) as u64).reason {
                StopReason::PortAccess(io) => {
                    if io.port == 0x80 && io.direction == PortDirection::Write {
                        wire.push(io.value);
                    }
                }
                StopReason::BudgetReached => break,
                reason => panic!("unexpected stop during menu update: {reason:?}"),
            }
        }
        let crt = m.dvi().unwrap().text();
        let after = at + value.len();
        assert!(crt[..at] == expected[..at] && crt[after..] == expected[after..],
                "unrelated change at {ms} ms, key {key}, {wire:?}");
    }
    assert!(m.dvi().unwrap().text() == expected, "key {key}, {wire:?}, {}", text(m));
    let mut expected_wire = vec![27, 89, 32 + (at / 80) as u8, 32 + (at % 80) as u8];
    expected_wire.extend_from_slice(value);
    expected_wire.extend_from_slice(&[27, 89, 53, 32]);
    assert_eq!(wire, expected_wire);
}

fn check_title(m: &Machine) {
    let screen = text(m);
    assert!(screen.contains("By George M. Rimakis"), "{screen}");
    assert!(screen.contains(concat!("v", env!("CARGO_PKG_VERSION"))), "{screen}");
}

fn select_menu(m: &mut Machine, second: bool, level20: bool) {
    for _ in 0..440 {
        if text(m).contains("H TOP 10") {
            break;
        }
        advance(m, 50);
    }
    advance(m, 350);
    println!("Menu {} bytes, {}", allocation(m), text(m));
    assert!(text(m).contains("H TOP 10"), "CRT {} LCD {}", text(m),
            String::from_utf8_lossy(&get(m, 0xfe00, 320)));
    check_title(m);
    if second {
        tap(m, 256);
        advance(m, 900);
        assert!(text(m).contains("MUSIC B"));
    }
    if level20 {
        setting(m, 256, 764, b"B");
        setting(m, 256, 764, b"A");
        for i in 1..=21 {
            setting(m, 2, 605, format!("{:<2}", i % 21).as_bytes());
        }
        setting(m, 1, 605, b"20");
        println!("Menu verified: 9 bytes per music change, 10 per level, no other redraw");
        assert!(text(m).contains("LEVEL 20 MUSIC A"));
        fs::write("build/menu.raw", m.dvi().unwrap().framebuffer()).unwrap();
    }
    tap(m, 64);
}

fn wait_for_title(m: &mut Machine) -> Option<Machine> {
    let mut loaded = None;
    let initial_cycles = m.cycles();
    // F67A holds the executing BASIC line. Sample the first observed
    // transitions only, since reading MUSB.DO loops through lines 10-12.
    let mut last = 0;
    for tick in 0..25000 {
        let line = word(m, 0xf67a);
        if [1, 5, 10, 11, 13].contains(&line) && line > last {
            println!("line {line} at {} ms", tick);
            last = line;
            if line == 13 {
                // Capture after checksum verification but before the initial
                // screen hands its memory over to the rendering buffers.
                loaded = Some(m.clone());
            }
        }
        if tick % 10 == 0 && text(m).contains("SPACE TO START") {
            break;
        }
        advance(m, 1);
    }
    let wait = (m.cycles() - initial_cycles) * 1000 / u128::from(CPU_CLOCK_HZ);
    advance(m, 300);
    assert!(
        text(m).contains("SPACE TO START"),
        "{:?} {:?}",
        (text(m), String::from_utf8_lossy(&get(m, 0xfe00, 320))),
        m.registers()
    );
    check_title(m);
    println!(
        "title after ~{wait} ms from keyboard playback completion, game end {:04X} arrays+variables {}",
        word(m, 0xfbb6),
        word(m, 0xfbb6) - word(m, 0xfbb2)
    );
    loaded
}

fn exit_menu(m: &mut Machine) {
    assert!(text(m).contains("H TOP 10"), "{}", text(m));
    tap(m, 512);
    advance(m, 1400);
    assert!(!text(m).contains("H TOP 10"));
}

fn initials(m: &mut Machine) {
    advance(m, 11000);
    assert!(
        text(m).contains("INITIALS"),
        "{} line {}",
        text(m),
        word(m, 0xf67a)
    );
    println!("Initials {} bytes", allocation(m));
    for key in [1, 2, 4096] {
        tap(m, key);
    }
    advance(m, 6000);
}
fn play(m: &mut Machine, stock_model: Option<(&str, u16)>) -> u16 {
    select_menu(m, true, false);
    let menu_bytes = allocation(m);
    let loaded = wait_for_title(m);
    assert_eq!(allocation(loaded.as_ref().unwrap()), menu_bytes);
    assert_eq!(allocation(m), menu_bytes);
    let mut body = fs::read("build/bay.bin").unwrap();
    let pages: Vec<usize> = fs::read_to_string("build/bay.pages")
        .unwrap()
        .split_whitespace()
        .map(|s| s.parse().unwrap())
        .collect();
    let base = (0x80u16..=0xd8)
        .map(|p| p << 8)
        .find(|&p| {
            let mut signature = body[..16].to_vec();
            for &index in pages.iter().filter(|&&i| i < 16) {
                signature[index] += (p >> 8) as u8;
            }
            get(m, p, 16) == signature
        })
        .unwrap();
    for index in pages {
        body[index] += (base >> 8) as u8;
    }
    assert!(
        get(
            &loaded.expect("missed pre-entry image"),
            base,
            body.len() as u16
        ) == body
    );
    let symbols = fs::read_to_string("build/bay.map").unwrap();
    let a: Map<'_> = symbols
        .lines()
        .map(|line| {
            let (n, v) = line.split_once(' ').unwrap();
            (n, base + u16::from_str_radix(v, 16).unwrap())
        })
        .collect();
    let workspace = word(m, 0xfbb6) - word(m, 0xfbb2);
    let loader = fs::metadata("build/DROP.BA").unwrap().len();
    // Include the two eight-byte array headers and the 74-byte decoder.
    let overhead = word(m, 0xfbb4) - word(m, 0xfbb2) + 90;
    println!("Static BASIC overhead {overhead} bytes");
    assert_eq!(overhead, 199);
    assert!(loader + u64::from(overhead) + 0xb47 + 255 < 4096);
    assert!(loader + u64::from(workspace) < 4096);
    // The G array ends at the first word boundary after native state.
    assert!(word(m, 0xfbb6) - a["state_end"] <= 1);
    assert!(base >= word(m, 0xfbb4) && a["state_end"] <= word(m, 0xfbb6));
    if let Some((model, initial)) = stock_model {
        let growth = word(m, 0xfbb6) - initial;
        println!("BASIC allocation growth during play: {growth} bytes");
        assert!(growth < 4096);
        if model == "100" {
            fs::write("build/title.raw", m.dvi().unwrap().framebuffer()).unwrap();
        }
        let mut reference = boot(model, None);
        load(&mut reference);
        assert!(m.dvi().unwrap().framebuffer() == reference.dvi().unwrap().framebuffer());
        // The subroutine tests use scratch RAM in a disposable stock clone.
        audio::ending(m, model, 'B');
        let mut game = m.clone();
        tap(&mut game, 64);
        sync(&mut game, &a);
        audio::test(&game, &a, model);
        routines(&game, &a);
        check_tiles(&game, &a);
    }
    for key in [64, 1, 32, 64] {
        tap(m, key);
        check_board(m, &a);
    }
    assert_eq!(get(m, a["score"], 6), b"000010");
    tap(m, 512);
    tap(m, 1024);
    initials(m);
    exit_menu(m);
    assert_eq!(word(m, 0xfbb6), word(m, 0xfbb2));
    base
}

// Both music images start with identical instructions. Find the first
// cluster by name in the generated fixture, never by pattern matching.
fn payload_offset(image: &[u8], name: &[u8; 8], payload: &[u8]) -> usize {
    let dir = &image[0x16800..0x16e00];
    let entry = dir
        .chunks_exact(16)
        .find(|r| &r[..8] == name)
        .unwrap();
    let pos = usize::from(entry[10]) * 2304;
    assert!(image[pos..pos + 208] == payload[..208]);
    pos
}

fn scenario(model: &str, top: u16, n: u16, ram: bool, refusal: &str) {
    let mut disk = fs::read("build/PLAY.DAT").unwrap();
    if refusal == "CHECK DISK" {
        let first = fs::read("build/musb.raw").unwrap();
        let pos = payload_offset(&disk, b"MUSB  DO", &first);
        disk[pos + 4] ^= 1;
    }
    let mut m = menu(model, Some(disk.clone()));
    let ba = fs::read("build/DROP.BA").unwrap();
    if ram {
        install(&mut m, "DROP", RamFileKind::Basic, &ba);
    }
    install(&mut m, "NOTES", RamFileKind::Text, &vec![65; n as usize]);
    enter_basic(&mut m);
    // Only the test fixture reserves memory. DROP itself never sets HIMEM.
    type_line(&mut m, &format!("CLEAR 256,{top}"));
    assert_eq!(word(&m, 0xf5f4), top);
    let mut resident = vec![0xa5; usize::from(0xe397 - top)];
    let fixed = fs::read("build/DROP.CO").unwrap();
    let offset = usize::from(0xc000 - top);
    resident[offset..offset + fixed.len() - 6].copy_from_slice(&fixed[6..]);
    write(&mut m, top, &resident);
    if !ram {
        type_line(&mut m, "SCREEN 1");
        type_line(&mut m, "WIDTH 80");
    }
    for line in [
        "10 PRINT 321",
        if ram { "SAVE\"KEEP\"" } else { "SAVE\"DROP\"" },
        "NEW",
        "SAVEM\"TOOL\",49152,49215,49152",
        if ram { "10 PRINT 555" } else { "NEW" },
        "FILES",
    ] {
        type_line(&mut m, line);
        advance(&mut m, 1100);
    }
    if refusal.contains("HOOKS") {
        write(&mut m, 0xf600, &[1]);
    }
    // BASIC can defer updating directory addresses until MENU. The fixture
    // contains just one DO before the sole CO, so anchor both at the CO section.
    let files = |m: &Machine| {
        (
            basic(m, file(m, if ram { b"KEEP  BA" } else { b"DROP  BA" })),
            get(m, word(m, 0xfbb0) - n - 1, n + 1),
            get(m, word(m, 0xfbb0), 70),
        )
    };

    let saved = files(&m);
    assert!(!saved.0.is_empty());
    assert_eq!(saved.1[..n as usize], vec![65; n as usize]);
    assert_eq!(saved.1[n as usize], 26);
    assert_eq!(saved.2[6..], fixed[6..70]);
    let draft = basic(&m, word(&m, 0xf67c));
    assert_eq!(!draft.is_empty(), ram);
    let before = word(&m, 0xfbb6);
    let check_cleanup = |m: &Machine| {
        assert_eq!(word(m, 0xfbb6), before, "BASIC allocation changed");
        assert_eq!(basic(m, word(m, 0xf99a)), draft);
        if ram {
            assert_eq!(get(m, file(m, b"DROP  BA"), ba.len() as u16), ba);
        } else {
            assert_eq!(word(m, 0xf67c), word(m, 0xf99a));
        }
        assert!(files(m) == saved);
    };
    let settings = |m: &Machine| (get(m, 0xf5f4, 17), get(m, 0xfada, 96), get(m, 0xf63b, 2));
    let original = settings(&m);
    let command = if ram { "RUN\"DROP\"" } else { "RUN\"1:DROP\"" };

    // On disk launches also try the case where an unrelated, named RAM
    // program with the same stem is the active BASIC program at launch.
    if !ram && top == 0xc000 && refusal.is_empty() {
        type_line(&mut m, "LOAD\"DROP\"");
        assert_eq!(word(&m, 0xf67c), file(&m, b"DROP  BA"));
    }
    type_line(&mut m, command);
    if refusal.is_empty() {
        let base = play(&mut m, None);
        assert!(get(&m, top, 0xe397 - top) == resident);
        assert_eq!(settings(&m), original);
        check_cleanup(&m);
        // Stagger Shift and the letter/punctuation key on relaunch. When
        // both change in the same scan the ROM can read a quote as an apostrophe.
        let shift = MatrixKey::new(8, 0).unwrap();
        for ch in command.chars().chain(['\n']) {
            let (key, shifted, graph) = FileImport::text_key(ch).unwrap();
            assert!(!graph);
            m.set_key(shift, shifted);
            advance(&mut m, 30);
            m.set_key(key, true);
            advance(&mut m, 55);
            m.set_key(key, false);
            advance(&mut m, 55);
        }
        advance(&mut m, 450);
        assert_eq!(play(&mut m, None), base);
        println!("M{model} {command} HIMEM {top:04X} base {base:04X}");
    } else {
        if refusal == "CHECK DISK" {
            select_menu(&mut m, true, false);
        }
        advance(&mut m, 22000);
        assert!(text(&m).contains(refusal), "{}", text(&m));
        println!("M{model} HIMEM {top:04X} refused: {refusal}");
    }
    assert_eq!(settings(&m), original);
    assert!(get(&m, top, 0xe397 - top) == resident);
    assert!(files(&m) == saved);
    let result = m.dvi().unwrap().disk_image(1).unwrap();
    if refusal.is_empty() {
        assert!(result.windows(13).any(|w| w == b"D100000010ADC"));
    } else {
        assert!(result == disk);
    }
    check_cleanup(&m);
    if !ram {
        type_line(&mut m, "SCREEN 0");
    }
    type_line(&mut m, "MENU");
    advance(&mut m, 1100);
    assert_eq!(file(&m, b"NOTES DO"), word(&m, 0xfbb0) - n - 1);
    assert_eq!(file(&m, b"TOOL  CO"), word(&m, 0xfbb0));
    assert!(files(&m) == saved);
    assert!(get(&m, top, 0xe397 - top) == resident);
}

fn stock(model: &str, image: &str) {
    let mut m = menu(model, Some(fs::read(image).unwrap()));
    enter_basic(&mut m);
    let top = word(&m, 0xf5f4);
    let initial = word(&m, 0xfbb6);
    type_line(&mut m, "RUN\"1:DROP\"");
    let base = play(&mut m, Some((model, initial)));
    assert_eq!(word(&m, 0xfbb6), initial);
    assert_eq!(word(&m, word(&m, 0xf67c)), 0);
    println!("BASIC growth after exit: 0 bytes");
    assert_eq!(word(&m, 0xf5f4), top);
    println!("M{model} initial {initial:04X} stock HIMEM {top:04X} base {base:04X}");
}

fn menu_tests(model: &str, disk: Vec<u8>) {
    let mut m = menu(model, Some(disk.clone()));
    enter_basic(&mut m);
    let initial = word(&m, 0xfbb6);
    type_line(&mut m, "RUN\"1:DROP\"");
    select_menu(&mut m, false, true);
    let snapshot = wait_for_title(&mut m).unwrap();
    let mut alt = fs::read("build/alt.bin").unwrap();
    let base = (word(&m, 0xfbb6) - 0xb47) & 0xff00;
    for i in fs::read_to_string("build/bay.pages")
        .unwrap()
        .split_whitespace()
    {
        alt[i.parse::<usize>().unwrap()] += (base >> 8) as u8;
    }
    let captured = get(&snapshot, base, alt.len() as u16);
    assert!(captured == alt);
    tap(&mut m, 64);
    assert_eq!(m.peek_memory(base + 0xb33), 20);
    assert_eq!(m.peek_memory(base + 0xb32), 13);
    tap(&mut m, 64);
    tap(&mut m, 512);
    tap(&mut m, 1024);
    initials(&mut m);
    exit_menu(&mut m);
    assert_eq!(word(&m, 0xfbb6), initial);
    let saved = m.dvi().unwrap().disk_image(1).unwrap().to_vec();
    assert!(saved.windows(13).any(|w| w == b"D100000010ADC"));
    let mut fresh = menu(model, Some(saved));
    enter_basic(&mut fresh);
    type_line(&mut fresh, "RUN\"1:DROP\"");
    select_menu(&mut fresh, false, false);
    wait_for_title(&mut fresh);
    audio::ending(&fresh, model, 'A');
    fresh.set_speaker_capture(true);
    keys(&mut fresh, 64);
    let mut raw = Vec::new();
    let mut phases = Vec::new();
    let mut loop_ms = 0;
    for i in 0..1950 {
        if i == 50 {
            assert_eq!(&fresh.dvi().unwrap().text()[652..658], b"000010");
        }
        if i == 2 {
            keys(&mut fresh, 0);
        }
        advance(&mut fresh, 20);
        let part = fresh.peek_memory(((word(&fresh, 0xfbb6) - 0xb47) & 0xff00) + 0xb45);
        if phases.last() != Some(&part) {
            if part == 0 && phases.last() == Some(&11) {
                loop_ms = i * 20;
            }
            phases.push(part);
        }
        let mut buf = [0f32; 2048];
        let n = fresh.read_speaker(&mut buf);
        raw.extend(buf[..n].iter().map(|v| (v * 31000.) as i16));
    }
    println!("M{model} A wraps at {loop_ms} ms after Space");
    assert!((38100..38500).contains(&loop_ms));
    assert_eq!(phases, (0..12).chain([0]).collect::<Vec<_>>());

    assert!(
        raw.chunks_exact(48000)
            .all(|c| c.iter().any(|v| v.abs() > 2000))
    );
    if model == "100" {
        fs::write(
            "build/koro.pcm",
            raw.into_iter()
                .flat_map(i16::to_le_bytes)
                .collect::<Vec<_>>(),
        )
        .unwrap();
    }
    println!("M{model} A image, level 20, saved best on cold boot, audio OK");
}

fn standings() {
    let disk = fs::read("build/DROP100.m100dvi.img").unwrap();
    // Only change disposable fixtures. The game uses Disk BASIC for all I/O.
    for (name, path) in [(b"MUSA  DO", "build/musa.raw"), (b"MUSB  DO", "build/musb.raw")] {
        payload_offset(&disk, name, &fs::read(path).unwrap());
    }
    let dir = 0x16800
        + disk[0x16800..0x16e00]
            .chunks_exact(16)
            .position(|r| &r[..8] == b"D100HIDO")
            .unwrap()
            * 16;
    let pos = usize::from(disk[dir + 10]) * 2304;
    assert_eq!(&disk[pos..pos + 13], b"D100000000---");
    let launch = |image: Vec<u8>| {
        let mut m = menu("100", Some(image));
        enter_basic(&mut m);
        type_line(&mut m, "RUN\"1:DROP\"");
        advance(&mut m, 21000);
        assert!(text(&m).contains("H TOP 10"), "{}", text(&m));
        m
    };
    for missing in [false, true] {
        let mut bad = disk.clone();
        if missing {
            bad[dir] = b'X';
        } else {
            bad[pos + 8] = b'!';
        }
        let mut m = launch(bad.clone());
        assert!(text(&m).contains("SCORES UNAVAILABLE"), "{}", text(&m));
        setting(&mut m, 1, 605, b"20");
        setting(&mut m, 2, 605, b"0 ");
        tap(&mut m, 64);
        wait_for_title(&mut m);
        for key in [64, 64, 512, 1024] {
            tap(&mut m, key);
        }
        advance(&mut m, 14000);
        exit_menu(&mut m);
        assert_eq!(word(&m, 0xfbb6), 0x8004);
        assert!(m.dvi().unwrap().disk_image(1).unwrap() == bad);
    }
    let mut full = disk;
    for i in 0..10 {
        let start = pos + 4 + 9 * i;
        full[start..start + 9].copy_from_slice(format!("{:06}AAA", 100 - 10 * i).as_bytes());
    }
    let mut m = launch(full.clone());
    tap(&mut m, 64);
    wait_for_title(&mut m);
    tap(&mut m, 64);
    let base = (word(&m, 0xfbb6) - 0xb47) & 0xff00;
    let mut last = m.clone();
    for key in [64, 512, 1024] {
        tap(&mut last, key);
    }
    advance(&mut last, 15000);
    exit_menu(&mut last);
    assert_eq!(word(&last, 0xfbb6), 0x8004);
    assert!(last.dvi().unwrap().disk_image(1).unwrap() == full);
    // Simulate a finished game tied with rank 5. Play the actual Space path.
    write(&mut m, base + 0xb3a, b"000060");
    write(&mut m, base + 0xb15, &[3]);
    tap(&mut m, 64);
    initials(&mut m);
    advance(&mut m, 2000);
    let updated = m.dvi().unwrap().disk_image(1).unwrap();
    let expected=b"D100000100AAA000090AAA000080AAA000070AAA000060AAA000060ADC000050AAA000040AAA000030AAA000020AAA";
    assert!(updated.windows(expected.len()).any(|w| w == expected));
    assert!(text(&m).contains("H TOP 10"), "{}", text(&m));
    type_line(&mut m, "H");
    advance(&mut m, 1500);
    assert!(text(&m).contains("6 ADC 000060"), "{}", text(&m));
    fs::write("build/scores.raw", m.dvi().unwrap().framebuffer()).unwrap();
    tap(&mut m, 64);
    advance(&mut m, 1100);
    tap(&mut m, 64);
    wait_for_title(&mut m);
    tap(&mut m, 64);
    assert_eq!(get(&m, base + 0x9e4, 2), [7, 0]);
    assert_eq!(get(&m, base + 0xb32, 3), [227, 0, 10]);
    assert_eq!(get(&m, base + 0xb3a, 6), b"000000");
    assert_eq!(&m.dvi().unwrap().text()[1212..1214], b"00");
    println!("Missing and corrupt tables, ties, cutoff, insertion, menu and replay OK");
}

pub(super) fn run() {
    if std::env::args().nth(2).as_deref() == Some("scores") {
        return standings();
    }
    if std::env::args().nth(2).as_deref() == Some("gotek") {
        standings();
        for model in ["100", "102"] {
            menu_tests(model, fs::read("build/DROP100.m100dvi.img").unwrap());
            for drive in 0..=1 {
                let disk = fs::read("build/DROP100.m100dvi.img").unwrap();
                // A matching directory on the other drive must never redirect MUSB.DO.
                let mut other = disk.clone();
                let data = fs::read("build/musb.raw").unwrap();
                let offset = payload_offset(&other, b"MUSB  DO", &data);
                other[offset + 4] ^= 1;
                let mut m = menu(model, None);
                enter_basic(&mut m);
                m.dvi_mut().unwrap().mount(1 - drive, Some(other)).unwrap();
                m.dvi_mut().unwrap().mount(drive, Some(disk)).unwrap();
                let initial = word(&m, 0xfbb6);
                type_line(&mut m, &format!("RUN\"{drive}:DROP\""));
                play(&mut m, None);
                assert_eq!(word(&m, 0xfbb6), initial);
                println!("M{model} drive {drive} launch, play and exit OK");
            }
        }
        return;
    }
    if std::env::args().nth(2).as_deref() == Some("profile") {
        let path = std::env::args()
            .nth(3)
            .unwrap_or_else(|| "build/PLAY.DAT".to_owned());
        for model in ["100", "102"] {
            // Older images have different maps. Time them without loading
            // symbols or comparing code against the current build.
            let mut m = menu(model, Some(fs::read(&path).unwrap()));
            enter_basic(&mut m);
            let initial = word(&m, 0xfbb6);
            type_line(&mut m, "RUN\"1:DROP\"");
            select_menu(&mut m, true, false);
            wait_for_title(&mut m);
            println!("M{model} growth {} bytes", word(&m, 0xfbb6) - initial);
            tap(&mut m, 512);
            tap(&mut m, 1024);
            advance(&mut m, 13000);
            if text(&m).contains("H TOP 10") { exit_menu(&mut m); }
            assert_eq!(word(&m, 0xfbb6), initial);
        }
        return;
    }
    if std::env::args().nth(2).as_deref() != Some("reuse") {
        disk();
    }
    for model in ["100", "102"] {
        replay::run(model);
        stock(model, "build/PLAY.DAT");
        scenario(model, 0xc000, 1300, false, "");
        scenario(model, 0xbb53, 260, true, "");
    }
    scenario("100", 0xc000, 1295, false, "");
    scenario("100", 0x9600, 100, false, "");
    scenario("100", 0xc000, 100, false, "CHECK DISK");
    scenario("100", 0x9000, 100, false, "LOW RAM");
    scenario("102", 0xc000, 400, false, "BAD HOOKS");
}
