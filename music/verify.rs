use super::*;
use model100_core::RamFileKind;

const SONGS: &[&str] = &["FAIRY"];
fn lcd(m: &Machine) -> String {
    String::from_utf8_lossy(&get(m, 0xfe00, 320)).into_owned()
}
fn capture(mut m: Machine, name: &str, model: &str, fast: bool) -> usize {
    let track = if fast {
        format!("{name}FAST")
    } else {
        name.to_owned()
    };
    let events = fs::read_to_string(format!("build/tunes/{track}.events")).unwrap();
    let expected: Vec<_> = events
        .lines()
        .map(|l| {
            let (p, d) = l.split_once(' ').unwrap();
            (p.parse::<u16>().unwrap(), d.parse::<u8>().unwrap())
        })
        .collect();
    enter_basic(&mut m);
    type_line(&mut m, &format!("RUN\"1:{name}\""));
    advance(&mut m, 8000);
    assert!(lcd(&m).contains("SPACE NORMAL"), "{}", lcd(&m));
    keys(&mut m, if fast { 256 } else { 64 });
    let start = m.cycles();
    let mut pcm = Vec::new();
    let mut count = 0;
    let mut begins = Vec::new();
    let mut next = start;
    let mut buf = [0f32; 4096];
    loop {
        if m.cycles() >= next {
            let n = m.read_speaker(&mut buf);
            pcm.extend_from_slice(&buf[..n]);
            next = m.cycles() + 48000;
            if m.cycles() - start > 120000 {
                keys(&mut m, 0);
            }
            assert!(
                m.cycles() - start < 300_000_000,
                "{} events {}",
                count,
                lcd(&m)
            );
        }
        let r = m.registers();
        if r.pc == 0x72c5 {
            // An interrupt before the first SOUND instruction revisits this PC.
            m.step_instruction().unwrap();
            if m.registers().pc < 0x72c6 || m.registers().pc > 0x72c8 {
                continue;
            }
            let note = (u16::from_be_bytes([r.d, r.e]), r.b);
            assert_eq!(note, expected[count % expected.len()], "event {count}");
            if count == 0 {
                m.set_speaker_capture(true);
            }
            let n = m.read_speaker(&mut buf);
            pcm.extend_from_slice(&buf[..n]);
            begins.push(pcm.len());
            if count == expected.len() + 8 {
                break;
            }
            count += 1;
        }
        m.step_instruction().unwrap();
    }
    // Compare the restart with an ordinary eighth note and opening bar.
    let end = expected.len();
    let boundary = begins[end];
    let rest = boundary - begins[end - 2];
    let normal = (begins[32] - begins[0]) / 16;
    println!("Final eighth {rest} samples, mean intro eighth {normal}");
    assert_eq!(expected[end - 1], expected[1]);
    assert!(rest.abs_diff(normal) < 480);
    assert!((begins[end + 8] - boundary).abs_diff(begins[8] - begins[0]) < 480);
    pcm.truncate(boundary);
    for (i, &(p, _)) in expected.iter().enumerate() {
        let samples = &pcm[begins[i]..begins[i + 1]];
        let crossings = samples
            .windows(2)
            .filter(|x| x[0] <= 0.0 && x[1] > 0.0)
            .count();
        if p == 0 {
            assert!(crossings <= 2, "rest {i} crossings {crossings}");
        } else {
            assert!(crossings > 4, "note {i} silent");
        }
    }
    println!(
        "M{model} {track} {} events, {:.3}s, loop verified",
        end,
        pcm.len() as f64 / 48000.
    );
    if model == "100" {
        let raw: Vec<u8> = pcm
            .iter()
            .flat_map(|s| ((s * 31000.) as i16).to_le_bytes())
            .collect();
        fs::write(format!("build/tunes/{track}.pcm"), raw).unwrap();
    }
    m.set_speaker_capture(false);
    keys(&mut m, 512);
    advance(&mut m, 360);
    keys(&mut m, 0);
    advance(&mut m, 800);
    assert!(lcd(&m).contains("Ok"), "{}", lcd(&m));
    boundary
}
pub(super) fn run() {
    let mut m = menu("100", Some(formatted()));
    for name in SONGS {
        relocation::install(
            &mut m,
            name,
            RamFileKind::Basic,
            &fs::read(format!("build/tunes/{name}.BA")).unwrap(),
        );
    }
    enter_basic(&mut m);
    for name in SONGS {
        type_line(&mut m, &format!("LOAD\"{name}\""));
        advance(&mut m, 300);
        type_line(&mut m, &format!("SAVE\"1:{name}\""));
        advance(&mut m, 9000);
        assert!(!lcd(&m).contains("Error"), "{}", lcd(&m));
    }
    let disk = m.dvi().unwrap().disk_image(1).unwrap().to_vec();
    fs::write("build/tunes/MUSIC.DAT", &disk).unwrap();
    for model in ["100", "102"] {
        let guest = menu(model, Some(disk.clone()));
        for name in SONGS {
            let normal = capture(guest.clone(), name, model, false);
            let fast = capture(guest.clone(), name, model, true);
            let ratio = normal as f64 / fast as f64;
            println!("Tempo ratio {ratio:.4}");
            assert!((ratio - 1.5).abs() < 0.005);
        }
    }
}
