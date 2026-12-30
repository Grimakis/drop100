use model100_core::{
    CPU_CLOCK_HZ, Dvi, Machine, MachineConfig, MatrixKey, RamSize, RomImage, debug,
};
use model100_session::{FileImport, Playback};
use std::{collections::HashMap, fs};

fn line(m: &mut Machine, s: &str) {
    let mut p = Playback::new(FileImport::text(format!("{s}\n").as_bytes()).unwrap(), m);
    while !p.update(m) {
        m.run_cycles((p.next_cycle() - m.rtc_cycles()) as u64);
    }
}
fn boot(model: &str) -> Machine {
    let read = |f: &str| fs::read(format!("../rust-m100-core/roms/dvi/{f}")).unwrap();
    let mut d = Dvi::new(read("m40.rom"), read("m17.rom")).unwrap();
    d.mount(0, Some(read("DVI.DAT"))).unwrap();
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
    m.set_key(MatrixKey::new(6, 7).unwrap(), true);
    m.run_cycles(150_000);
    m.release_keys();
    m.run_cycles(1_000_000);
    for cmd in ["CLEAR 256,49152", "SCREEN 1", "WIDTH 80"] {
        line(&mut m, cmd);
        m.run_cycles(500000);
    }
    let himem = u16::from_le_bytes([m.peek_memory(0xf5f4), m.peek_memory(0xf5f5)]);
    eprintln!(
        "{model} {:?} HIMEM {himem:x}, {}",
        m.registers(),
        String::from_utf8_lossy(&m.dvi().unwrap().text()).trim()
    );
    assert_eq!(m.dvi().unwrap().columns(), 80);
    assert_eq!(himem, 0xc000);
    let co = fs::read("build/PROBE.CO").unwrap();
    assert_eq!(&co[0..2], &co[4..6]);
    assert_eq!(
        co.len(),
        6 + usize::from(u16::from_le_bytes([co[2], co[3]]))
    );
    debug::load_ram(&mut m, 0xc000, &co[6..]).unwrap();
    m
}
fn main() {
    let model = std::env::args().nth(1).unwrap_or("100".into());
    let tag = std::env::args().nth(2).unwrap_or(model.clone());
    assert!(matches!(tag.as_str(), "100" | "102" | "stress"));
    let mut m = boot(&model);
    let symbols = fs::read_to_string("build/probe.map").unwrap();
    let a: HashMap<_, _> = symbols
        .lines()
        .map(|l| {
            let (n, v) = l.split_once(' ').unwrap();
            (n, u16::from_str_radix(v, 16).unwrap())
        })
        .collect();
    let mut p = Playback::new(FileImport::text(b"CALL 49152\n").unwrap(), &mut m);
    let mut typing = true;
    let start = m.cycles();
    let names = [
        "baseline",
        "single",
        "position",
        "switches",
        "inverse",
        "solid",
        "span24",
        "sequential",
        "rom64",
        "clear",
        "full",
        "extended",
        "panel",
        "animate",
    ];
    let mut marks = HashMap::new();
    for name in names {
        marks.insert(a[name], (name, false));
        marks.insert(
            a[if name == "animate" {
                "submitted".into()
            } else {
                format!("{name}_end")
            }
            .as_str()],
            (name, true),
        );
    }
    let mut active = None;
    let mut sent = 0;
    let mut frame = 0;
    let mut last_poll = 0;
    let mut gap = 0;
    let mut worst = HashMap::new();
    let mut wire = Vec::new();
    let mut run_start = 0;
    let mut samples = String::from("test,start,submit,ack,max_poll_gap\n");
    let mut finished = false;
    let mut key_trials = vec![];
    let mut trials = HashMap::new();
    let mut interrupted = None;
    while m.cycles() - start < CPU_CLOCK_HZ as u128 * 20 {
        if typing && m.rtc_cycles() >= p.next_cycle() {
            typing = !p.update(&mut m);
        }
        let pc = m.registers().pc;
        // A pending interrupt consumes a step without retiring the opcode.
        // Charge its time to the operation, recording its PC only once.
        if interrupted == Some(pc) {
            if matches!(
                m.step_instruction().unwrap(),
                model100_core::Step::Executed { .. }
            ) {
                interrupted = None;
            }
            continue;
        }
        let now = m.cycles();
        if pc == a["abort"] {
            panic!("DVI timeout at frame {frame}");
        }
        if pc == a["finish"] {
            finished = true;
            break;
        }
        if let Some(&(name, end)) = marks.get(&pc) {
            if end {
                sent = now;
                gap = gap.max(now - last_poll);
            } else {
                assert!(active.is_none(), "{name} {active:?} {now}");
                active = Some((name, now));
                if name == "full" || (name == "animate" && frame == 0) {
                    run_start = now;
                }
                gap = 0;
                last_poll = now;
                sent = 0;
                if matches!(name, "full" | "animate" | "sequential" | "rom64")
                    && !trials.contains_key(name)
                {
                    trials.insert(name, m.clone());
                }
            }
        }
        if pc == a["transmit"] && matches!(active, Some(("animate", _))) {
            wire.push(m.registers().a);
        }
        if pc == a["sample"] && sent == 0 {
            if let Some((name @ ("animate" | "full"), _)) = active {
                let record = worst.entry(name).or_insert((0, 0));
                if now - last_poll > record.0 && last_poll > run_start {
                    *record = (now - last_poll, last_poll - run_start);
                }
            }
            gap = gap.max(now - last_poll);
            last_poll = now;
        }
        if pc == a["ack"] && m.dvi().unwrap().columns() == 40 {
            let d = m.dvi().unwrap();
            assert_eq!(d.text()[..128], (128..=255).collect::<Vec<u8>>());
            fs::write("build/narrow.raw", d.framebuffer()).unwrap();
        }
        if pc == a["ack"]
            && let Some((name, t)) = active.take()
        {
            samples += &format!("{name},{t},{},{},{gap}\n", sent - t, now - t);
            let d = m.dvi().unwrap();
            if name == "rom64" {
                assert!(d.text().windows(64).any(|w| w == [82; 64]));
            }
            if name == "full" {
                assert_eq!(d.text().iter().filter(|&&v| v == 70).count(), 2000);
            }
            if name == "extended" {
                assert_eq!(d.text()[..128], (128..=255).collect::<Vec<u8>>());
                fs::write("build/extended.raw", d.framebuffer()).unwrap();
            }
            if name == "animate" {
                fs::write(format!("build/{frame}.raw"), d.framebuffer()).unwrap();
                fs::write(format!("build/{frame}.wire"), &wire).unwrap();
                wire.clear();
                frame += 1;
            }
        }
        if matches!(
            m.step_instruction().unwrap(),
            model100_core::Step::Interrupt { .. }
        ) && (0xc000..0xc900).contains(&pc)
        {
            interrupted = Some(pc);
        }
    }
    eprintln!("frames {frame}, end {:?}", m.registers());
    assert!(finished && frame == 84);
    m.run_cycles(2_000_000);
    let text = m.dvi().unwrap().text();
    eprintln!("exit {}", String::from_utf8_lossy(&text).trim());
    assert_eq!(String::from_utf8_lossy(&text).trim(), "Ok");
    assert_eq!(
        m.dvi().unwrap().disk_image(0).unwrap(),
        fs::read("../rust-m100-core/roms/dvi/DVI.DAT").unwrap()
    );
    fs::write(format!("docs/{tag}.csv"), samples).unwrap();
    for (name, base) in trials {
        let mut delays = vec![0, 250, 1000, 5000, 12000, 20000];
        if let Some(&(_, offset)) = worst.get(name) {
            delays.push(offset as u64 + 1);
        }
        for (i, delay) in delays.into_iter().enumerate() {
            let mut test = base.clone();
            test.run_cycles(delay);
            test.set_key(MatrixKey::new(6, 0).unwrap(), true);
            debug::load_ram(&mut test, a["keys"], &[0]).unwrap();
            let t = test.cycles();
            while test.peek_memory(a["keys"]) & 1 == 0 {
                assert!(test.cycles() - t < 1_000_000);
                test.step_instruction().unwrap();
            }
            let tag = if i == 6 {
                format!("{name}_replay")
            } else {
                name.to_owned()
            };
            key_trials.push(format!("{tag},{delay},{}\n", test.cycles() - t));
        }
    }
    key_trials.sort();
    fs::write(
        format!("docs/{tag}-keys.csv"),
        "test,offset,latency\n".to_owned() + &key_trials.concat(),
    )
    .unwrap();
}
