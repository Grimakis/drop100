use super::*;
use model100_core::{RamFile, RamFileKind};

fn install(m: &mut Machine, name: &str, kind: RamFileKind, data: &[u8]) {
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
        advance(&mut m, 150);
        assert!(!text(&m).contains("Error"), "{}", text(&m));
    }
    // Catch missed shift/quote keystrokes before SAVE can write an empty program.
    let loader = fs::read("build/DROP.BA").unwrap();
    assert!(get(&m, word(&m, 0xf67c), loader.len() as u16) == loader);
    type_line(&mut m, "SAVE\"1:DROP\"");
    advance(&mut m, 16000);
    type_line(&mut m, "RUN\"WRITE\"");
    advance(&mut m, 18000);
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

fn wait_for_title(m: &mut Machine) -> Option<Machine> {
    let mut loaded = None;
    let initial_cycles = m.cycles();
    // F67A holds the executing BASIC line. Sample the first observed
    // transitions only, since reading CARGO loops through lines 10-12.
    let mut last = 0;
    for tick in 0..2500 {
        let line = word(m, 0xf67a);
        if [1, 5, 10, 11, 13].contains(&line) && line > last {
            println!("line {line} at {} ms", tick * 10);
            last = line;
            if line == 13 {
                // Capture after checksum verification but before the initial
                // screen hands its memory over to the rendering buffers.
                loaded = Some(m.clone());
            }
        }
        if text(m).contains("SPACE TO START") {
            break;
        }
        advance(m, 10);
    }
    let wait = (m.cycles() - initial_cycles) * 1000 / u128::from(CPU_CLOCK_HZ);
    advance(m, 300);
    assert!(
        text(m).contains("SPACE TO START"),
        "{:?} {:?}",
        (text(m), String::from_utf8_lossy(&get(m, 0xfe00, 320))),
        m.registers()
    );
    println!(
        "title after ~{wait} ms from keyboard playback completion, game end {:04X} arrays+variables {}",
        word(m, 0xfbb6),
        word(m, 0xfbb6) - word(m, 0xfbb2)
    );
    loaded
}

fn play(m: &mut Machine, stock_model: Option<(&str, u16)>) -> u16 {
    let loaded = wait_for_title(m);
    let mut body = fs::read("build/bay.bin").unwrap();
    let base = (0x80u16..=0xd8)
        .map(|p| p << 8)
        .find(|&p| get(m, p, 8) == body[..8])
        .unwrap();
    for index in fs::read_to_string("build/bay.pages")
        .unwrap()
        .split_whitespace()
    {
        body[index.parse::<usize>().unwrap()] += (base >> 8) as u8;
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
    assert!(loader + u64::from(workspace) < 4096);
    // The G array ends at the first word boundary after native state.
    assert!(word(m, 0xfbb6) - a["state_end"] <= 1);
    assert!(base >= word(m, 0xfbb4) && a["state_end"] <= word(m, 0xfbb6));
    if let Some((model, initial)) = stock_model {
        let growth = word(m, 0xfbb6) - initial;
        println!("BASIC allocation growth during play: {growth} bytes");
        assert!(growth < 4096);
        let mut reference = boot(model, None);
        load(&mut reference);
        assert!(m.dvi().unwrap().framebuffer() == reference.dvi().unwrap().framebuffer());
        // The subroutine tests use scratch RAM in a disposable stock clone.
        let mut game = m.clone();
        tap(&mut game, 64);
        sync(&mut game, &a);
        routines(&game, &a);
        check_tiles(&game, &a);
        for n in 1..=4 {
            dispatch(&mut game.clone(), &a, n);
        }
    }
    for key in [64, 1, 32, 64] {
        tap(m, key);
        check_board(m, &a);
    }
    assert_eq!(get(m, a["score"], 6), b"000010");
    tap(m, 512);
    tap(m, 1024);
    advance(m, 600);
    assert_eq!(word(m, 0xfbb6), word(m, 0xfbb2));
    base
}

fn scenario(model: &str, top: u16, n: u16, ram: bool, refusal: &str) {
    let mut disk = fs::read("build/PLAY.DAT").unwrap();
    if refusal == "CHECK CARGO" {
        let first = fs::read("build/cargo.raw").unwrap();
        let pos = disk.windows(24).position(|b| b == &first[..24]).unwrap();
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
        type_line(&mut m, command);

        assert_eq!(play(&mut m, None), base);
        println!("M{model} {command} HIMEM {top:04X} base {base:04X}");
    } else {
        advance(&mut m, 22000);
        assert!(text(&m).contains(refusal), "{}", text(&m));
        println!("M{model} HIMEM {top:04X} refused: {refusal}");
    }
    assert_eq!(settings(&m), original);
    assert!(get(&m, top, 0xe397 - top) == resident);
    assert!(files(&m) == saved);
    assert!(m.dvi().unwrap().disk_image(1).unwrap() == disk);
    check_cleanup(&m);
    if !ram {
        type_line(&mut m, "SCREEN 0");
    }
    type_line(&mut m, "MENU");
    advance(&mut m, 500);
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

pub(super) fn run() {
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
            wait_for_title(&mut m);
            println!("M{model} growth {} bytes", word(&m, 0xfbb6) - initial);
            tap(&mut m, 512);
            tap(&mut m, 1024);
            advance(&mut m, 600);
            assert_eq!(word(&m, 0xfbb6), initial);
        }
        return;
    }
    disk();
    for model in ["100", "102"] {
        stock(model, "build/PLAY.DAT");
        scenario(model, 0xc000, 1300, false, "");
        scenario(model, 0xbb53, 260, true, "");
    }
    scenario("100", 0xc000, 1295, false, "");
    scenario("100", 0x9600, 100, false, "");
    scenario("100", 0xc000, 100, false, "CHECK CARGO");
    scenario("100", 0x9200, 100, false, "LOW RAM");
    scenario("102", 0xc000, 400, false, "CHECK HOOKS");
}
