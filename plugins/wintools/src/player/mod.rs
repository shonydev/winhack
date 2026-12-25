//! Audio and video through Media Foundation (MFPlay), so whatever codecs Windows has. The playlist is the file's folder,
//! or what was dropped / loaded from .m3u. Subtitles come from .srt files and show in a strip under the picture.
//! The window is hand-painted in the WinRust palette (draw.rs, theme.rs): it takes the style picked in the bar live.
mod gdip;
mod icons;
mod layout;
mod media;
mod paint;
mod playlist;
mod state;
mod wndproc;


use gdip as g;
use media::{mfplay_create, no_mfplay, open_all};
use wndproc::proc;
use crate::gui::*;
use std::path::PathBuf;
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
use winrust_common::t;

pub fn run(path: Option<PathBuf>) {
    if mfplay_create().is_none() {
        msg_box(std::ptr::null_mut(), no_mfplay(), windows_sys::Win32::UI::WindowsAndMessaging::MB_ICONERROR);
        return;
    }
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }
    g::start();
    let h = window("wintools-player", t!("Плеер", "Player", tw: "媒體播放器", uk: "Плеєр", es: "Reproductor"), 900, 580, proc, MAIN, 0);
    if let Some(p) = path {
        open_all(h, vec![p]);
    }
    crate::gui::run(h, &[(false, VK_SPACE, 5), (true, b'O' as u16, 3), (false, VK_PRIOR, 4), (false, VK_NEXT, 6), (false, VK_F11, 21), (false, b'F' as u16, 21), (false, VK_ESCAPE, 25), (false, b'L' as u16, 22)]);
}


#[cfg(test)]
mod tests {
    use super::playlist::{Shown, clock, folder_of, m3u, neighbour, srt, tick_repaints};
    use super::state::TICKS;
    use std::path::PathBuf;

    #[test]
    fn a_folder_plays_in_the_order_explorer_shows() {
        let d = std::env::temp_dir().join(format!("wr-player-order-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        for n in ["Episode 10.mkv", "Episode 2.mkv", "episode 1.mkv", "cover.jpg"] { std::fs::write(d.join(n), "").unwrap(); }
        let names: Vec<_> = folder_of(&d.join("Episode 2.mkv")).iter().map(|f| f.file_name().unwrap().to_string_lossy().into_owned()).collect();
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!(names, ["episode 1.mkv", "Episode 2.mkv", "Episode 10.mkv"]);
    }

    #[test]
    fn reads_subrip() {
        let cues = srt("1\r\n00:00:01,500 --> 00:00:02,000\r\n<i>Привет</i>\r\n{\\an8}мир\r\n\r\nbroken\r\n\r\n2\r\n01:00:00.000 --> 01:00:01.000 X1:10\r\nb");
        assert_eq!(cues, [(15 * TICKS / 10, 2 * TICKS, "Привет\r\nмир".to_string()), (3600 * TICKS, 3601 * TICKS, "b".to_string())]);
        assert!(srt("9999999999999999999:00:00,000 --> 1,0").is_empty());
        assert_eq!(srt("00:00:01,000 --> 00:00:02,000\nI <3 you\na <b>b</b>")[0].2, "I <3 you\r\na b");
    }

    #[test]
    fn current_row_tracks_file_and_list_changes() {
        use super::state::{CURRENT, set_current, set_list};

        set_list(vec!["a".into(), "b".into(), "b".into()]);
        set_current("b".into());
        assert_eq!(CURRENT.get(), Some(1));
        set_list(vec!["a".into()]);
        assert_eq!(CURRENT.get(), None);
        set_list(vec!["b".into(), "a".into()]);
        assert_eq!(CURRENT.get(), Some(0));
        set_current("a".into());
        assert_eq!(CURRENT.get(), Some(1));
    }

    #[test]
    fn playlist_wraps_and_skips_other_files() {
        let f = |n: &str| PathBuf::from(n);
        let all = vec![f("b.MP3"), f("a.mp4"), f("c.txt")];
        assert_eq!(neighbour(&all, 0, 1), Some(f("a.mp4")));
        assert_eq!(neighbour(&all, 1, -1), Some(f("b.MP3")));
        assert_eq!(neighbour(&all, 0, -1), Some(f("c.txt")));
        assert_eq!(neighbour(&[], 0, 1), None);
        assert_eq!(m3u("#EXTM3U\r\na.mp3\r\nhttp://x/y\r\n", &f("d")), [f("d").join("a.mp3")]);
        assert_eq!(clock(3723 * TICKS), "1:02:03");
    }

    #[test]
    fn timer_repaints_only_what_changed_on_screen() {
        let len = 600 * TICKS;
        let at = |pos: i64, playing| Shown::new(pos, len, (pos as f64 / len as f64) as f32, playing);
        let paused = at(90 * TICKS, false);
        assert!(!tick_repaints(Some(paused), paused, len, false, false));
        assert!(tick_repaints(None, paused, len, false, false));
        assert!(tick_repaints(Some(paused), at(90 * TICKS, true), len, false, false));
        assert!(tick_repaints(Some(paused), at(90 * TICKS + TICKS / 4, false), len, false, false)); // one timer step: the knob moved
        assert_eq!(Shown::new(TICKS, len, 0.5, false), Shown::new(2 * TICKS - 1, len, 0.5, false)); // the clock did not
        assert_ne!(Shown::new(TICKS, len, 0.5, false), Shown::new(TICKS, len + TICKS, 0.5, false));
        assert!(tick_repaints(Some(paused), paused, len, true, false));
        assert!(tick_repaints(Some(paused), paused, len, false, true));
        // never more than before: with no length, only subtitles and the open wait repaint
        assert!(!tick_repaints(None, paused, 0, false, false));
        assert!(tick_repaints(None, paused, 0, false, true));
    }
}
