use super::*;

// In a clone, put a vertical I on a column and lock it using Space.
// A second vertical I can complete the bottom row and lower the stack.
fn place(m: &mut Machine, a: &Map, height: u16) {
    sync(m, a);
    let mut board = [32; 228];
    for y in 23 - height..19 {
        board[usize::from(y) * 12] = b'#';
    }
    write(m, a["desired"], &board);
    write(m, a["piece"], &[0, 2, 0, 0, 1]);
    write(m, a["cells"], &[0, 12, 24, 36]);
    write(m, a["gravity"], &[180]);
    tap(m, 64);
    check_board(m, a);
    assert_eq!(m.peek_memory(a["tempo"]), if height >= 14 { 3 } else { 2 });
}

fn samples(m: &mut Machine, ms: usize) -> Vec<f32> {
    let mut pcm = Vec::new();
    let mut buf = [0.; 4096];
    for _ in 0..ms / 10 {
        advance(m, 10);
        let n = m.read_speaker(&mut buf);
        pcm.extend_from_slice(&buf[..n]);
    }
    pcm
}

// Trigger real key actions, then capture from the first instruction of
// the burst. At 48 kHz each direct-drive half-cycle spans about 10 samples.
fn clicks(game: &Machine, a: &Map) {
    for (key, edges) in [(32, 2), (16, 2), (64, 6)] {
        for playing in [true, false] {
            let mut m = game.clone();
            sync(&mut m, a);
            write(&mut m, a["beat"], &[0, 0, 0]);
            advance(&mut m, 40);
            sync(&mut m, a);
            if !playing {
                write(&mut m, a["beat"], &[22]);
                advance(&mut m, 6);
                sync(&mut m, a);
            }
            assert_eq!(m.peek_memory(a["speaker"]) != 0, playing);
            keys(&mut m, key);
            let start = m.cycles();
            while m.registers().pc != a["click"] {
                assert!(m.cycles() - start < 100000, "missing click for key {key}");
                m.step_instruction().unwrap();
            }
            assert_eq!(m.registers().b, edges);
            let pos = get(&m, a["beat"], 4);
            m.set_speaker_capture(true);
            let pcm = samples(&mut m, 10);
            let transitions = pcm[..usize::from(edges) * 10 + 2]
                .windows(2)
                .filter(|w| (w[0] - w[1]).abs() > 0.14)
                .count();
            assert!(
                transitions >= usize::from(edges) - 1,
                "{key} {playing} {transitions}"
            );
            assert_eq!(get(&m, a["note"], 3), pos[1..]);
            let tail = samples(&mut m, if playing { 20 } else { 10 });
            let n = tail.windows(2).filter(|w| w[0] <= 0. && w[1] > 0.).count();
            if playing {
                assert!((4..=7).contains(&n), "C#4 failed to resume");
            } else {
                assert_eq!(
                    n,
                    0,
                    "key {key} before {pos:?} after {:?}",
                    get(&m, a["beat"], 4)
                );
            }
        }
        let mut m = game.clone();
        tap(&mut m, 256);
        m.set_speaker_capture(true);
        keys(&mut m, key);
        assert!(samples(&mut m, 60).iter().all(|s| s.abs() < 0.001));
    }
    println!("Both rotations and placement verified during C#4, rest and mute");
}

fn check_clear(game: &Machine, a: &Map, model: &str) {
    for n in 1..=4 {
        let mut m = game.clone();
        dispatch(&mut m, a, n);
        assert_eq!(m.peek_memory(a["effect"]) > 0, n == 4);
    }
    for muted in [false, true] {
        let mut m = game.clone();
        if muted {
            tap(&mut m, 256);
        }
        prepare_clear(&mut m, a, 4);
        m.set_speaker_capture(true);
        let mut pcm = samples(&mut m, 100);
        keys(&mut m, 64);
        pcm.extend(samples(&mut m, 50));
        keys(&mut m, 0);
        let pos = get(&m, a["beat"], 3);
        pcm.extend(samples(&mut m, 300));
        assert_eq!(get(&m, a["beat"], 3), pos);
        assert_eq!(m.peek_memory(a["removed"]), 4);
        pcm.extend(samples(&mut m, 600));
        assert_eq!(m.peek_memory(a["effect"]), 0);
        if muted {
            assert!(pcm.iter().all(|v| v.abs() < 0.001));
            continue;
        }
        assert_ne!(get(&m, a["beat"], 3), pos);
        let crossings = |ms: usize| {
            pcm[ms * 48..(ms + 40) * 48]
                .windows(2)
                .filter(|s| s[0] <= 0. && s[1] > 0.)
                .count()
        };
        let counts = [
            crossings(155),
            crossings(275),
            crossings(410),
            crossings(490),
        ];
        println!("M{model} four-line sweep, crossings per 40ms {counts:?}");
        assert!(counts[0] > 10 && counts.windows(2).all(|x| x[1] > x[0]));
        if model == "100" {
            fs::write(
                "build/clear4.pcm",
                pcm.iter()
                    .flat_map(|v| ((v * 31000.) as i16).to_le_bytes())
                    .collect::<Vec<_>>(),
            )
            .unwrap();
        }
    }
}

pub(super) fn test(game: &Machine, a: &Map, model: &str) {
    let mut m = game.clone();
    clicks(game, a);
    check_clear(game, a, model);
    assert_eq!(m.peek_memory(a["tempo"]), 2);
    for height in [13, 14, 15, 16, 19, 14] {
        place(&mut m, a, height);
    }
    sync(&mut m, a);
    let mut row = [b'#'; 12];
    row[4] = 32;
    write(&mut m, a["desired"] + 216, &row);
    write(&mut m, a["piece"], &[0, 2, 4, 0, 1]);
    write(&mut m, a["cells"], &[4, 16, 28, 40]);
    tap(&mut m, 64);
    check_board(&m, a);
    assert_eq!(m.peek_memory(a["removed"]), 1);
    assert_eq!(m.peek_memory(a["tempo"]), 2);
    assert_eq!(m.peek_memory(a["desired"] + 72), 255);
    m.set_speaker_capture(true);
    for key in [128, 256, 512] {
        tap(&mut m, key);
        let pos = get(&m, a["beat"], 3);
        samples(&mut m, 100);
        assert!(samples(&mut m, 400).iter().all(|v| v.abs() < 0.001));
        assert_eq!(get(&m, a["beat"], 3), pos);
        tap(&mut m, if key == 512 { 2048 } else { key });
        assert!(samples(&mut m, 800).iter().any(|v| v.abs() > 0.08));
    }
    for fast in [false, true] {
        let mut m = game.clone();
        if fast {
            place(&mut m, a, 14);
        }
        sync(&mut m, a);
        write(&mut m, a["beat"], &[0, 0, 0]);
        m.set_speaker_capture(true);
        let mut pcm = Vec::new();
        let mut last = 0;
        let mut starts = Vec::new();
        let mut phrases = Vec::new();
        while pcm.len() < 60 * 48000 {
            pcm.extend(samples(&mut m, 10));
            let note = m.peek_memory(a["note"]);
            if note != last {
                if m.peek_memory(a["tune"] + u16::from(note) - 1) & 63 != 0 {
                    starts.push(pcm.len());
                }
                let part = m.peek_memory(a["phrase"]);
                if phrases.last() != Some(&part) {
                    phrases.push(part);
                }
                if part == 0 && note == 1 && last != 0 {
                    break;
                }
                last = note;
            }
        }
        assert_eq!(phrases, (0..12).chain([0]).collect::<Vec<_>>());
        assert_eq!(starts.len(), 272);
        let duration = (starts[271] - starts[0]) as f64 / 48000.;
        let expected = 580. * 51. / if fast { 768. } else { 512. };
        println!("M{model} fast={fast} 271 notes in {duration:.3}s");
        assert!((duration - expected).abs() < 0.03);
        for &i in &starts[..271] {
            let n = pcm[i..i + 2400]
                .windows(2)
                .filter(|w| w[0] <= 0. && w[1] > 0.)
                .count();
            assert!(n >= 4, "silent note at {i}, {n} crossings");
        }
        if model == "100" && !fast {
            // Include the return to the first bar in the listening copy.
            pcm.extend(samples(&mut m, 1400));
            fs::write(
                "build/sugar.pcm",
                pcm.iter()
                    .flat_map(|v| ((v * 31000.) as i16).to_le_bytes())
                    .collect::<Vec<_>>(),
            )
            .unwrap();
        }
        for (i, hz) in [
            277.18, 554.37, 277.18, 622.25, 277.18, 659.26, 277.18, 523.25,
        ]
        .iter()
        .cycle()
        .take(16)
        .enumerate()
        {
            let j = starts[i];
            let n = pcm[j..j + 7200]
                .windows(2)
                .filter(|w| w[0] <= 0. && w[1] > 0.)
                .count();
            assert!((n as f64 - hz * 0.15).abs() < 2., "pitch {i} got {n}");
        }
    }
    if model == "100" {
        demo(game, a);
    }
}

// One continuous capture. The starting column is ten cells high.
// Both tempo changes come from the game's real lock and dispatch routines.
fn demo(game: &Machine, a: &Map) {
    let mut m = game.clone();
    sync(&mut m, a);
    let mut board = [32; 228];
    for y in 9..19 {
        board[y * 12] = b'#';
    }
    board[216..].fill(b'#');
    board[220] = 32;
    write(&mut m, a["desired"], &board);
    write(&mut m, a["beat"], &[0, 0, 0]);
    m.set_speaker_capture(true);
    let mut pcm = Vec::new();
    for (x, ms, tempo) in [(0, 7000, 3), (4, 6000, 2)] {
        // Two audible turns at each tempo, followed by a placement.
        for key in [32, 16] {
            pcm.extend(samples(&mut m, 1450));
            keys(&mut m, key);
            pcm.extend(samples(&mut m, 50));
            keys(&mut m, 0);
        }
        pcm.extend(samples(&mut m, ms - 3000));
        sync(&mut m, a);
        let part = m.peek_memory(a["phrase"]);
        let note = m.peek_memory(a["note"]);
        write(&mut m, a["piece"], &[0, 2, x, 0, 1]);
        write(&mut m, a["cells"], &[x, x + 12, x + 24, x + 36]);
        keys(&mut m, 64);
        pcm.extend(samples(&mut m, 50));
        keys(&mut m, 0);
        pcm.extend(samples(&mut m, 100));
        check_board(&m, a);
        assert_eq!(m.peek_memory(a["tempo"]), tempo);
        assert_eq!(m.peek_memory(a["phrase"]), part);
        assert!(m.peek_memory(a["note"]) >= note);
    }
    pcm.extend(samples(&mut m, 5000));
    keys(&mut m, 128);
    pcm.extend(samples(&mut m, 100));
    let raw: Vec<u8> = pcm
        .iter()
        .flat_map(|s| ((s * 31000.) as i16).to_le_bytes())
        .collect();
    fs::write("build/row14.pcm", raw).unwrap();
}

// Start at the disk title, build a row-14 stack, then obstruct the next
// spawn. Capture the real speaker continuously through the losing drop.
pub(super) fn ending(title: &Machine, model: &str, theme: char) {
    let mut m = title.clone();
    let base = (word(&m, 0xfbb6) - 0xb47) & 0xff00;
    let symbols = fs::read_to_string("build/bay.map").unwrap();
    let a: Map<'_> = symbols.lines().map(|line| {
        let (n, v) = line.split_once(' ').unwrap();
        (n, base + u16::from_str_radix(v, 16).unwrap())
    }).collect();
    tap(&mut m, 64);
    place(&mut m, &a, 14);
    sync(&mut m, &a);
    // B's lead starts after the repeated intro.
    let phrase = if theme == 'A' { 0 } else { 2 };
    let start = m.peek_memory(a["order"] + phrase);
    write(&mut m, a["beat"], &[0, start, phrase as u8]);
    m.set_speaker_capture(true);
    let mut pcm = samples(&mut m, 2630);
    sync(&mut m, &a);
    write(&mut m, a["desired"] + 4, b"####");
    write(&mut m, a["piece"], &[0, 2, 0, 0, 1]);
    write(&mut m, a["cells"], &[0, 12, 24, 36]);
    let mut muted = m.clone();
    tap(&mut muted, 256);
    tap(&mut muted, 64);
    assert_eq!(muted.peek_memory(a["mode"]), 3);
    muted.set_speaker_capture(true);
    samples(&mut muted, 100);
    assert!(samples(&mut muted, 3600).iter().all(|v| v.abs() < 0.001));
    assert_eq!(m.peek_memory(a["tempo"]), 3);
    keys(&mut m, 64);
    let mut starts = vec![];
    for i in 0..460 {
        if i == 5 { keys(&mut m, 0); }
        pcm.extend(samples(&mut m, 10));
        if m.peek_memory(a["mode"]) == 3 {
            let n = m.peek_memory(a["note"]);
            if n as usize == 226 + starts.len() {
                starts.push(pcm.len());
            }
        }
    }
    assert!(text(&m).contains("GAME OVER"));
    assert_eq!(starts.len(), 10);
    let pitches = match theme {
        'A' => [75,70,71,73,71,70,68,68,68,68],
        'B' => [73,76,73,76,75,72,73,68,64,61],
        _ => unreachable!(),
    };
    let mut expected = 0.0;
    for (i, units) in [2,1,1,2,1,1,2,1,1,4].into_iter().enumerate() {
        let j = starts[i];
        let delta = (j-starts[0]) as f64 / 48000.;
        assert!((delta-expected).abs() < 0.015, "note {i} at {delta}");
        let hz = 440. * 2f64.powf((pitches[i]-69) as f64 / 12.);
        let count = pcm[j..j+5760].windows(2).filter(|w| w[0]<=0. && w[1]>0.).count();
        assert!((count as f64 - hz*0.12).abs() < 1.6, "note {i} {count} crossings");
        expected += f64::from(units)*51./256.;
        let end = starts[0] + (expected*48000.) as usize;
        assert!(pcm[end-4800..end-3600].iter().any(|v| v.abs()>0.08));
        assert!(pcm[end-1600..end-800].iter().all(|v| v.abs()<0.001));
    }
    assert!(pcm[starts[0]+154000..].iter().all(|v| v.abs()<0.001));
    assert_eq!(m.peek_memory(a["note"]), 235);
    if model == "100" {
        fs::write(format!("build/end{theme}.pcm"),pcm.iter()
            .flat_map(|v| ((v * 31000.) as i16).to_le_bytes()).collect::<Vec<_>>()).unwrap();
    }
    println!("M{model} {theme} loss: fast lead, ten pitches, durations, mute and stop OK");
}
