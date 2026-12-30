use super::*;

// Observe more than one CRTC blink period without advancing the test game.
fn cursor(m: &Machine, name: &str, visible: bool) {
    let mut c = m.clone();
    let before = c.dvi().unwrap().framebuffer();
    let mut changed = false;
    for _ in 0..12 {
        advance(&mut c, 50);
        let now = c.dvi().unwrap().framebuffer();
        if before != now {
            let pixels = before.iter().zip(&now).filter(|(a, b)| a != b).count();
            assert_eq!(pixels, 64, "{name}");
            changed = true;
        }
    }
    assert_eq!(changed, visible, "{name}");
}

pub(super) fn run(model: &str) {
    let mut m = menu(model, Some(fs::read("build/PLAY.DAT").unwrap()));
    enter_basic(&mut m);
    let initial = word(&m, 0xfbb6);
    type_line(&mut m, "RUN\"1:DROP\"");
    advance(&mut m, 16000);
    cursor(&m, "menu", false);
    tap(&mut m, 64);
    wait_for_title(&mut m);
    cursor(&m, "title", false);
    tap(&mut m, 64);
    cursor(&m, "playing", false);
    let base = (word(&m, 0xfbb6) - 0xb47) & 0xff00;
    for _ in 0..32 {
        if m.peek_memory(base + 0xb15) == 3 {
            break;
        }
        tap(&mut m, 64);
    }
    assert_eq!(m.peek_memory(base + 0xb15), 3);
    cursor(&m, "lost", false);
    tap(&mut m, 64);
    initials(&mut m);
    advance(&mut m, 2000);
    assert!(text(&m).contains("H TOP 10"));
    let saved = m.dvi().unwrap().disk_image(1).unwrap().to_vec();
    assert!(saved.windows(3).any(|v| v == b"ADC"));
    tap(&mut m, 64);
    wait_for_title(&mut m);
    tap(&mut m, 64);
    for (qualifies, quit) in [(true, false), (false, true), (true, true)] {
        let mut c = m.clone();
        if qualifies {
            tap(&mut c, 64);
        }
        if quit {
            tap(&mut c, 512);
            tap(&mut c, 1024);
        } else {
            // Enter the Space path with one placement's score.
            write(&mut c, base + 0xb15, &[3]);
            tap(&mut c, 64);
        }
        advance(&mut c, 12000);
        assert_eq!(text(&c).contains("INITIALS"), qualifies, "{}", text(&c));
        if qualifies {
            cursor(&c, "initials", true);
            tap(&mut c, 64);
            advance(&mut c, 6000);
        }
        assert!(text(&c).contains("H TOP 10"), "{}", text(&c));
        cursor(&c, "returned menu", false);
        assert!(c.dvi().unwrap().disk_image(1).unwrap() == saved);
        exit_menu(&mut c);
        assert_eq!(word(&c, 0xfbb6), initial);
    }
    println!("M{model} cursor, second-round quit, zero, Space skip and first score retained OK");
}
