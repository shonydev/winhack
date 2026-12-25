// rs-shell              run as the user's shell: wallpaper, Run keys + Startup folders, topbar (restarted when it dies),
//                       explorer.exe as the fallback shell if topbar keeps dying
// rs-shell --enable     make it THIS user's shell (HKCU Winlogon\Shell; other users and the system are untouched)
// rs-shell --disable    back to the normal shell (deletes that one value)
// rs-shell --dry-run    print what it would start, change nothing
// rs-shell --overlay    run NEXT TO explorer.exe (it stays the shell): topbar + desktop + keep the bar alive. Started at logon by the "rs-overlay" scheduled task (HKCU Run as the fallback).
// Put it next to topbar.exe. Recovery from a black screen: Ctrl+Alt+Del -> Task Manager -> run explorer.exe,
// then `rs-shell --disable`; or sign in as another admin and run `reg delete` on the key printed by --enable.
// Also: starts `rust-explorer.exe --desktop` (desktop icons), Win+D = show desktop / bring the windows back (winrust-common),
// Win+E = file manager (rust-explorer.exe if next to us). Put rust-explorer.exe next to rs-shell.exe.
// shortcuts: Win+D only minimizes ordinary top-level windows (no per-monitor / virtual-desktop logic),
// Run .exe entries are started directly via winrust_common::launch::new_instance (CreateProcessW / ShellExecuteW; Task Manager's disabled list in StartupApproved is honoured; no
// RunOnce, no startup-delay rules), topbar's "open" still shells out to explorer.exe for /select; upgrade when those matter.
mod autostart;
mod lnk;
mod overlay;
mod overlay_boot;
mod restarts;
mod schedule;
mod shell;

use autostart::{autostart, night_light_cmd, split_exe_command, startup_run};
use overlay::{DesktopPolicy, bootstrap, overlay, replace_on};
use shell::{find_exe, run_shell};
use std::{os::windows::process::CommandExt, process::Command};
use winrust_common::{reg, startup};

const WINLOGON: &str = r"HKCU\Software\Microsoft\Windows NT\CurrentVersion\Winlogon";
pub(crate) const NO_WINDOW: u32 = 0x0800_0000;

/// A Command with null std handles. After FreeConsole() the shell has no valid ones, and spawn() inheriting
/// them fails with "The handle is invalid" (this broke every start the first time).
pub(crate) fn quiet(program: impl AsRef<std::ffi::OsStr>) -> Command {
    let mut c = Command::new(program);
    c.stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
    c
}

fn reg(args: &[&str]) -> Option<String> {
    let o = Command::new("reg").args(args).creation_flags(NO_WINDOW).output().ok()?;
    o.status.success().then(|| String::from_utf8_lossy(&o.stdout).into_owned())
}


fn main() {
    let a: Vec<String> = winrust_common::launch::args().skip(1).collect();
    let code = match a.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        [] => { if !bootstrap() { run_shell(); } 0 }
        ["--overlay"] => { overlay(); 0 }
        ["--dry-run"] => {
            println!("{}", winrust_common::tf!("desktop policy: {:?}", "desktop policy: {:?}", tw: "桌面原則：{:?}", uk: "політика робочого столу: {:?}", es: "política del escritorio: {:?}", DesktopPolicy::new(replace_on(), reg::get_dword(r"HKCU\Software\rs-shell", "NativeDesktop") == Some(1))));
            println!("{}", winrust_common::tf!("wallpaper: {:?}", "wallpaper: {:?}", tw: "桌布：{:?}", uk: "шпалери: {:?}", es: "fondo de pantalla: {:?}", reg::get_text(r"HKCU\Control Panel\Desktop", "WallPaper")));
            autostart().iter().for_each(|c| println!("{}", winrust_common::tf!("autostart: {c}", "autostart: {c}", tw: "自動啟動：{c}", uk: "autostart: {c}", es: "inicio automático: {c}")));
            let night = night_light_cmd(&reg::values(&format!(r"HKCU\{}", startup::RUN_KEY)), &reg::values(&startup::Scope::HkcuRun.approved_path()));
            println!("{}", winrust_common::tf!("night light (started by the overlay): {:?}", "night light (started by the overlay): {:?}", tw: "夜間光線（由浮動介面啟動）：{:?}", uk: "нічне світло (запущено оверлеєм): {:?}", es: "luz nocturna (iniciada por el overlay): {:?}", night.as_deref().and_then(split_exe_command)));
            println!("{}", winrust_common::tf!("topbar: {} ({})", "topbar: {} ({})", tw: "工作列：{}（{}）", uk: "topbar: {} ({})", es: "topbar: {} ({})", find_exe("topbar.exe").display(), if find_exe("topbar.exe").exists() { winrust_common::t!("found", "found", tw: "已找到", uk: "знайдено", es: "encontrado") } else { winrust_common::t!("MISSING", "MISSING", tw: "找不到", uk: "ВІДСУТНІЙ", es: "FALTA") }));
            println!("{}", winrust_common::tf!("explorer ran this session's autostart: {}", "explorer ran this session's autostart: {}", tw: "檔案總管已執行本次登入的自動啟動項目：{}", uk: "explorer запустив автозапуск цього сеансу: {}", es: "explorer ejecutó el inicio automático de esta sesión: {}", startup_run()));
            0
        }
        ["--enable"] => {
            let exe = std::env::current_exe().unwrap_or_default();
            if !find_exe("topbar.exe").exists() {
                eprintln!("{}", winrust_common::tf!("refusing: topbar.exe is not next to {} (no bar = no way to launch anything)", "refusing: topbar.exe is not next to {} (no bar = no way to launch anything)", tw: "無法啟用：在 {} 所在的資料夾中找不到 topbar.exe。若沒有工作列，就無法啟動程式。", uk: "відхилено: topbar.exe не знайдено поруч із {} (без панелі неможливо нічого запустити)", es: "rechazado: topbar.exe no está junto a {} (sin barra no hay forma de iniciar nada)", exe.display()));
                1
            } else if reg(&["add", WINLOGON, "/v", "Shell", "/t", "REG_SZ", "/d", &exe.to_string_lossy(), "/f"]).is_some() {
                println!("{}", winrust_common::tf!("done: you get rs-shell instead of explorer at the next sign-in.\nundo: rs-shell --disable   (or: reg delete \"{WINLOGON}\" /v Shell /f)", "done: you get rs-shell instead of explorer at the next sign-in.\nundo: rs-shell --disable   (or: reg delete \"{WINLOGON}\" /v Shell /f)", tw: "已完成。下次登入時，將以 rs-shell 取代檔案總管。\n若要還原，請執行 rs-shell --disable（或 reg delete \"{WINLOGON}\" /v Shell /f）", uk: "готово: під час наступного входу замість explorer запуститься rs-shell.\nскасувати: rs-shell --disable   (або: reg delete \"{WINLOGON}\" /v Shell /f)", es: "hecho: al iniciar sesión la próxima vez tendrás rs-shell en lugar de explorer.\ndeshacer: rs-shell --disable   (o: reg delete \"{WINLOGON}\" /v Shell /f)"));
                0
            } else { eprintln!("{}", winrust_common::t!("reg add failed", "reg add failed", tw: "reg add 執行失敗", uk: "помилка reg add", es: "reg add falló")); 1 }
        }
        ["--disable"] => {
            // deleting a value that is not there is fine too
            let _ = reg(&["delete", WINLOGON, "/v", "Shell", "/f"]);
            println!("{}", winrust_common::t!("done: normal shell at the next sign-in", "done: normal shell at the next sign-in", tw: "已完成。下次登入時會還原 Windows 原有的桌面介面。", uk: "готово: звичайна оболонка під час наступного входу", es: "hecho: shell normal al iniciar sesión la próxima vez"));
            0
        }
        _ => { eprintln!("{}", winrust_common::t!("usage: rs-shell [--enable | --disable | --dry-run]", "usage: rs-shell [--enable | --disable | --dry-run]", tw: "用法：rs-shell [--enable | --disable | --dry-run]", uk: "використання: rs-shell [--enable | --disable | --dry-run]", es: "uso: rs-shell [--enable | --disable | --dry-run]")); 2 }
    };
    std::process::exit(code);
}

#[cfg(test)]
mod tests {
    use crate::{autostart::*, lnk::*, overlay::*, shell::find_explorer};

    #[test]
    fn finds_rust_explorer_next_to_shell_then_program_files_folders() {
        let base = std::env::temp_dir().join(format!("winrust-find-explorer-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let (own, pf) = (base.join("own"), base.join("pf"));
        let (rx_dir, top_dir) = (pf.join("rust-explorer"), pf.join("topbar"));
        std::fs::create_dir_all(&own).unwrap();
        std::fs::create_dir_all(&rx_dir).unwrap();
        std::fs::create_dir_all(&top_dir).unwrap();

        // Missing everywhere: None.
        assert_eq!(find_explorer(&own, &pf), None);

        // Directory named rust-explorer.exe is ignored.
        let own_exe = own.join("rust-explorer.exe");
        std::fs::create_dir(&own_exe).unwrap();
        assert_eq!(find_explorer(&own, &pf), None);
        std::fs::remove_dir(&own_exe).unwrap();

        // Fallback to topbar's folder.
        let top_exe = top_dir.join("rust-explorer.exe");
        std::fs::write(&top_exe, b"top").unwrap();
        assert_eq!(find_explorer(&own, &pf), Some(top_exe));

        // Program Files\rust-explorer takes precedence over topbar.
        let rx_exe = rx_dir.join("rust-explorer.exe");
        std::fs::write(&rx_exe, b"rx").unwrap();
        assert_eq!(find_explorer(&own, &pf), Some(rx_exe));

        // Next to rs-shell.exe takes precedence over Program Files folders.
        std::fs::write(&own_exe, b"own").unwrap();
        assert_eq!(find_explorer(&own, &pf), Some(own_exe));

        let _ = std::fs::remove_dir_all(&base);
    }
    #[test]
    fn native_desktop_overrides_replacement_and_prevents_desktop_respawn() {
        for replace in [false, true] {
            assert_eq!(DesktopPolicy::new(replace, true), DesktopPolicy { replace: false, custom_desktop: false });
        }
        assert_eq!(DesktopPolicy::new(true, false), DesktopPolicy { replace: true, custom_desktop: true });
        assert_eq!(DesktopPolicy::new(false, false), DesktopPolicy { replace: false, custom_desktop: true });
    }
    use std::time::Duration;
    #[test]
    fn ends_explorer_after_the_pass_or_grace() {
        let (s, q) = (Duration::from_secs, Duration::from_secs(35)); // q: Explorer has started nothing new for 35 s
        assert!(!may_end_explorer(s(20), false, 0, q)); // apps are still missing: the grace time must end the wait
        assert!(may_end_explorer(s(90), false, 0, q)); // grace over, whatever is missing
        assert!(may_end_explorer(s(90), false, 3, q));
        // everything we watch is running: after Explorer's startup delay, longer with shortcuts we cannot watch
        assert!(!may_end_explorer(s(9), true, 0, q));
        assert!(may_end_explorer(s(15), true, 0, q));
        assert!(!may_end_explorer(s(20), true, 1, q));
        assert!(may_end_explorer(s(30), true, 1, q));
    }
    #[test]
    fn waits_while_explorer_still_starts_programs() {
        // #159, #1296: Explorer writes the markers before the Run entries and can wait 30 s for one app to become idle
        let recent = Duration::from_secs(2);
        let slow = Duration::from_secs(30); // less than AUTOSTART_QUIET (35 s)
        assert!(!may_end_explorer(Duration::from_secs(20), true, 0, recent));
        assert!(!may_end_explorer(Duration::from_secs(90), false, 0, recent));
        assert!(!may_end_explorer(Duration::from_secs(30), true, 1, recent));
        assert!(!may_end_explorer(Duration::from_secs(30), true, 0, slow));
        assert!(may_end_explorer(Duration::from_secs(30), true, 0, Duration::from_secs(35)));
    }
    #[test]
    fn starts_entries_explorer_never_reached() {
        let list = [r"C:\a\x.exe".to_string(), r"C:\b\y.exe /bg".to_string(), r#""C:\Startup\missing.lnk""#.to_string(), "script.bat".to_string()];
        let mut seen = std::collections::HashSet::new();
        seen.insert("x.exe".to_string());
        assert_eq!(fallback_commands(&list, &seen, true, false), [r"C:\b\y.exe /bg".to_string()]);
        assert!(fallback_commands(&list, &seen, false, true).is_empty());
        let with_sc = [r#""C:\Users\u\AppData\Roaming\Microsoft\Windows\Start Menu\Programs\Startup\Proxy.lnk""#.to_string()];
        assert_eq!(fallback_commands(&with_sc, &seen, true, true), with_sc);
        assert!(fallback_commands(&with_sc, &seen, true, false).is_empty());
        assert!(fallback_allowed(false, false, false)); // sign-in, before Explorer's pass
        assert!(fallback_allowed(false, true, true)); // Explorer was in the middle of its pass
        assert!(!fallback_allowed(true, false, true)); // already handled this session
        assert!(!fallback_allowed(false, true, false)); // Explorer finished before we started
    }
    #[test]
    fn notices_each_program_explorer_starts() {
        let t0 = std::time::Instant::now();
        let (t1, t2, t3) = (t0 + Duration::from_secs(3), t0 + Duration::from_secs(6), t0 + Duration::from_secs(9));
        let mut seen = vec![];
        assert_eq!(last_start(&mut seen, vec![10, 11], t0, t1), t1); // the first look: everything is new
        assert_eq!(last_start(&mut seen, vec![10, 11], t1, t2), t1); // nothing new
        assert_eq!(last_start(&mut seen, vec![11], t1, t2), t1); // one quit: still nothing new
        assert_eq!(last_start(&mut seen, vec![11, 12], t1, t3), t3); // a new one
    }
    #[test]
    fn watches_the_autostart_exes() {
        let list = [r#""C:\a b\Steam.exe" -silent"#.to_string(), r"C:\d\y.exe /background".to_string(), r#""C:\Users\u\Startup\x.lnk""#.to_string()];
        let (exes, untracked) = expected_autostart(&list);
        assert_eq!((exes.clone(), untracked), (vec!["steam.exe".to_string(), "y.exe".to_string()], 1));
        let mut seen = std::collections::HashSet::new();
        record_running(&mut seen, &[(1, "STEAM.EXE".to_string()), (2, "explorer.exe".to_string())]);
        assert_eq!(missing_autostart(&exes, &seen), ["y.exe"]);
        record_running(&mut seen, &[(3, "y.exe".to_string())]);
        // one-shot helper exited on the next tick: still counted as started so it is not re-launched
        record_running(&mut seen, &[(2, "explorer.exe".to_string())]);
        assert!(missing_autostart(&exes, &seen).is_empty());
        // Squirrel: the app it starts, not Update.exe
        let sq = [r#"C:\Users\u\AppData\Local\Discord\Update.exe --processStart Discord.exe"#.to_string(), r#""C:\S\Update.exe" --processStart "slack.exe" --process-start-args "--startup""#.to_string()];
        assert_eq!(expected_autostart(&sq).0, ["discord.exe", "slack.exe"]);
        // script hosts and shells exit after their script: counted as untracked, not as apps that must keep running
        let scripts = [r#"wscript.exe "C:\x\a.vbs""#.to_string(), r#"powershell.exe -File C:\x\b.ps1"#.to_string(), r#""C:\Windows\System32\cmd.exe" /c C:\x\c.cmd"#.to_string()];
        assert_eq!(expected_autostart(&scripts), (vec![], 3));
    }
    #[test]
    fn finds_the_exe_in_run_commands() {
        assert_eq!(exe_path(r#""C:\a b\x.exe" --hidden"#).as_deref(), Some(r"C:\a b\x.exe"));
        assert_eq!(exe_path(r"C:\d\y.exe /background").as_deref(), Some(r"C:\d\y.exe"));
        assert_eq!(exe_path("script.bat"), None);
        assert!(exe_path(r"%windir%\system32\z.exe").unwrap().to_lowercase().ends_with(r"system32\z.exe"));
    }
    #[test]
    fn splits_and_quotes_unquoted_paths_with_spaces() {
        assert_eq!(
            split_exe_command(r"C:\Program Files\Realtek\Audio\HDA\RAVCpl64.exe -s"),
            Some((r"C:\Program Files\Realtek\Audio\HDA\RAVCpl64.exe".into(), "-s".into()))
        );
        assert_eq!(
            split_exe_command(r"C:\Program Files (x86)\Lenovo\Energy Management\Energy Management.exe"),
            Some((r"C:\Program Files (x86)\Lenovo\Energy Management\Energy Management.exe".into(), String::new()))
        );
        assert_eq!(
            split_exe_command(r"C:\my.exe.dir\app.exe /bg"),
            Some((r"C:\my.exe.dir\app.exe".into(), "/bg".into()))
        );
        assert_eq!(
            split_exe_command(r#""C:\Program Files\App\app.exe" --flag="a b""#),
            Some((r"C:\Program Files\App\app.exe".into(), r#"--flag="a b""#.into()))
        );
        assert_eq!(split_exe_command("launcher --run helper.exe"), None);
        assert_eq!(split_exe_command(r#""C:\Users\u\Startup\FxSound.lnk""#), None);
        assert!(expand_env(r"%NO_SUCH_VAR_12345%foo%windir%").starts_with("%NO_SUCH_VAR_12345%foo"));
    }
    #[test]
    fn night_light_entry_only_when_on() {
        let utf16 = |s: &str| s.encode_utf16().flat_map(u16::to_le_bytes).chain([0, 0]).collect::<Vec<u8>>();
        let run = vec![("Steam".to_string(), 1, utf16("x")), ("WinRustNightLight".to_string(), 1, utf16("\"C:\\Program Files\\rust-settings\\rust-settings.exe\" --nightlight"))];
        let c = night_light_cmd(&run, &[]).expect("entry found");
        assert_eq!(split_exe_command(&c), Some((r"C:\Program Files\rust-settings\rust-settings.exe".to_string(), "--nightlight".to_string())));
        let off = vec![("WinRustNightLight".to_string(), 3, vec![3, 0, 0, 0])];
        assert_eq!(night_light_cmd(&run, &off), None, "turned off in Task Manager");
        let empty = vec![("WinRustNightLight".to_string(), 1, vec![0, 0])];
        assert_eq!(night_light_cmd(&empty, &[]), None, "filter off: the value is empty");
    }

    #[test]
    fn parses_lnk_target_exe_from_link_info() {
        const CLSID: [u8; 16] = [0x01, 0x14, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46];
        // ANSI LocalBasePath + CommonPathSuffix
        let base = b"C:\\Program Files\\FxSound LLC\\FxSound\0";
        let suffix = b"FxSound.exe\0";
        let mut buf = vec![0u8; 76];
        buf[0..4].copy_from_slice(&76u32.to_le_bytes());
        buf[4..20].copy_from_slice(&CLSID);
        buf[0x14..0x18].copy_from_slice(&0x02u32.to_le_bytes());
        let hdr_size = 0x1Cu32;
        let suffix_off = hdr_size + base.len() as u32;
        let info_size = suffix_off + suffix.len() as u32;
        buf.extend_from_slice(&info_size.to_le_bytes());
        buf.extend_from_slice(&hdr_size.to_le_bytes());
        buf.extend_from_slice(&1u32.to_le_bytes()); // VolumeIDAndLocalBasePath
        buf.extend_from_slice(&0u32.to_le_bytes()); // VolumeIDOffset
        buf.extend_from_slice(&hdr_size.to_le_bytes()); // LocalBasePathOffset
        buf.extend_from_slice(&0u32.to_le_bytes()); // CommonNetworkRelativeLinkOffset
        buf.extend_from_slice(&suffix_off.to_le_bytes()); // CommonPathSuffixOffset
        buf.extend_from_slice(base);
        buf.extend_from_slice(suffix);
        assert_eq!(parse_lnk_target(&buf).as_deref(), Some(r"C:\Program Files\FxSound LLC\FxSound\FxSound.exe"));
        let mut bad = buf.clone();
        bad[4] = 0xFF;
        assert_eq!(parse_lnk_target(&bad), None);
        assert_eq!(parse_lnk_target(b"not a lnk"), None);
    }
}
