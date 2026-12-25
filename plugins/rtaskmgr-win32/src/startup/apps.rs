//! Startup tasks of Store (packaged) apps: Teams, Spotify, Phone Link. They are in no Run key: the package manifest declares
//! them (`windows.startupTask`) and Windows keeps whether each one is on under the user's `SystemAppData` key.
use super::{APP, Item, sources::xml_unescape};
use std::{collections::HashMap, path::Path};
use winrust_common::reg;

const STATES: &str = r"HKCU\Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\SystemAppData";
const PACKAGES: &str = r"HKCU\Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\Repository\Packages";

// StartupTaskState of Windows; 0 is "off" (never turned on), 3 is "off by policy"
const OFF_BY_USER: u32 = 1;
const ON: u32 = 2;
const ON_BY_POLICY: u32 = 4;

#[derive(Debug, PartialEq)]
struct Declared {
    id: String,
    title: String, // may be an `ms-resource:` reference or empty
    command: String,
}

/// The value of an attribute (without its namespace prefix) in the text of a start tag.
fn attr(tag: &str, name: &str) -> Option<String> {
    let mut rest = tag.split_once(char::is_whitespace)?.1;
    loop {
        let (key, after) = rest.split_once('=')?;
        let after = after.trim_start();
        let quote = after.chars().next().filter(|c| matches!(c, '"' | '\''))?;
        let (value, tail) = after[1..].split_once(quote)?;
        if key.trim().rsplit(':').next() == Some(name) {
            return Some(xml_unescape(value));
        }
        rest = tail;
    }
}

/// The startup tasks in the text of an `AppxManifest.xml` of the package in `root`.
fn declared(xml: &str, root: &str) -> Vec<Declared> {
    let (mut out, mut app, mut startup) = (vec![], None, None);
    for tag in xml.split('<').skip(1).filter_map(|t| t.split('>').next()) {
        match tag.split(|c: char| c.is_whitespace() || c == '/').next().and_then(|n| n.rsplit(':').next()) {
            Some("Application") => app = attr(tag, "Executable"),
            Some("Extension") => startup = (attr(tag, "Category").as_deref() == Some("windows.startupTask")).then_some(tag),
            Some("StartupTask") => {
                let (Some(ext), Some(id)) = (startup, attr(tag, "TaskId")) else { continue };
                let Some(exe) = attr(ext, "Executable").or_else(|| app.clone()) else { continue };
                let args = attr(ext, "Parameters").map(|a| format!(" {a}")).unwrap_or_default();
                out.push(Declared { id, title: attr(tag, "DisplayName").unwrap_or_default(), command: format!("\"{root}\\{}\"{args}", exe.replace('/', "\\")) });
            }
            _ => {}
        }
    }
    out
}

/// `Name_Version_Arch_Resource_Publisher` as (family `Name_Publisher`, version). None: a language or scale package.
fn family(full: &str) -> Option<(String, Vec<u32>)> {
    let [name, version, _, resource, publisher] = full.split('_').collect::<Vec<_>>()[..] else { return None };
    matches!(resource, "" | "neutral").then(|| (format!("{name}_{publisher}"), version.split('.').map(|n| n.parse().unwrap_or(0)).collect()))
}

/// What `SHLoadIndirectString` needs for a text of a manifest; None: the text is no reference.
fn indirect(full: &str, text: &str) -> Option<String> {
    let key = text.strip_prefix("ms-resource:")?;
    let name = full.split('_').next()?;
    let uri = match key {
        k if k.starts_with("//") => text.to_string(),
        k if k.contains('/') => format!("ms-resource://{name}/{}", k.trim_start_matches('/')),
        k => format!("ms-resource://{name}/Resources/{k}"),
    };
    Some(format!("@{{{full}?{uri}}}"))
}

fn load_indirect(source: &str) -> Option<String> {
    #[link(name = "shlwapi")]
    unsafe extern "system" {
        fn SHLoadIndirectString(source: *const u16, out: *mut u16, len: u32, reserved: *mut std::ffi::c_void) -> i32;
    }
    let mut buf = [0u16; 512];
    if unsafe { SHLoadIndirectString(super::w(source).as_ptr(), buf.as_mut_ptr(), buf.len() as u32, std::ptr::null_mut()) } < 0 {
        return None;
    }
    let text = String::from_utf16_lossy(&buf[..buf.iter().position(|&c| c == 0)?]);
    (!text.trim().is_empty() && !text.starts_with('@')).then_some(text)
}

/// The name to show: the task's own, else the package's, else the last part of the package name ("YourPhone").
fn title(full: &str, task: &str, package: &str) -> String {
    let shown = |t: &str| match indirect(full, t) {
        Some(source) => load_indirect(&source),
        None => (!t.trim().is_empty()).then(|| t.to_string()),
    };
    shown(task).or_else(|| shown(package)).unwrap_or_else(|| {
        let name = full.split('_').next().unwrap_or(full);
        name.rsplit('.').next().unwrap_or(name).to_string()
    })
}

/// Every startup task of the installed packages, with the registry key of its state.
pub(super) fn apps() -> Vec<(String, Item)> {
    let mut packages: HashMap<String, Vec<(Vec<u32>, String)>> = HashMap::new();
    for full in reg::subkeys(PACKAGES) {
        if let Some((family, version)) = family(&full) {
            packages.entry(family).or_default().push((version, full));
        }
    }
    let mut out = vec![];
    for (family, mut installed) in packages {
        let states: Vec<(String, u32)> = reg::subkeys(&format!(r"{STATES}\{family}")).into_iter()
            .filter_map(|task| reg::get_dword(&format!(r"{STATES}\{family}\{task}"), "State").map(|s| (task, s))).collect();
        if states.is_empty() {
            continue;
        }
        installed.sort_unstable(); // an update leaves the old version registered for a while: the newest one counts
        let Some((_, full)) = installed.pop() else { continue };
        let key = format!(r"{PACKAGES}\{full}");
        let Some(root) = reg::get_text(&key, "PackageRootFolder") else { continue };
        let Ok(xml) = std::fs::read(Path::new(&root).join("AppxManifest.xml")) else { continue };
        let package = reg::get_text(&key, "DisplayName").unwrap_or_default();
        // Windows keeps the state of tasks that a newer version no longer has: only the declared ones start
        for d in declared(&String::from_utf8_lossy(&xml), &root) {
            if let Some((_, state)) = states.iter().find(|s| s.0.eq_ignore_ascii_case(&d.id)) {
                let item = Item { name: title(&full, &d.title, &package), command: d.command, source: APP, enabled: is_on(*state) };
                out.push((format!(r"{STATES}\{family}\{}", d.id), item));
            }
        }
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

fn is_on(state: u32) -> bool {
    matches!(state, ON | ON_BY_POLICY)
}

/// The state to write; Err(1260) when a policy decides (ERROR_ACCESS_DISABLED_BY_POLICY).
fn changed(state: u32, on: bool) -> Result<u32, u32> {
    match state {
        0..=2 => Ok(if on { ON } else { OFF_BY_USER }),
        _ => Err(1260),
    }
}

pub(super) fn set(it: &Item, on: bool) -> Result<(), u32> {
    const GONE: u32 = 2; // ERROR_FILE_NOT_FOUND: removed or updated since the list was read
    let (key, _) = apps().into_iter().find(|a| a.1.key() == it.key()).ok_or(GONE)?;
    let state = changed(reg::get_dword(&key, "State").ok_or(GONE)?, on)?;
    if reg::set_dword(&key, "State", state) { Ok(()) } else { Err(5) }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MANIFEST: &str = r#"<?xml version="1.0"?><Package><Applications>
        <Application Id="App" Executable="App.exe"><Extensions>
            <uap:Extension Category="windows.protocol"><uap:Protocol Name="x"/></uap:Extension>
            <uap5:Extension Category="windows.startupTask"><uap5:StartupTask TaskId="Own.Start" Enabled="true" DisplayName='ms-resource:AppName' /></uap5:Extension>
        </Extensions></Application>
        <Application Id="Tray" Executable="Other.exe"><Extensions>
            <desktop:Extension Category="windows.startupTask" Executable="app/Tray.exe" uap10:Parameters="--a &amp; b" EntryPoint="Windows.FullTrustApplication">
                <desktop:StartupTask TaskId="Tray" Enabled="false" DisplayName="Tom &amp; Co" /></desktop:Extension>
            <uap5:Extension Category="windows.appExecutionAlias"/><StartupTask TaskId="Stray"/>
        </Extensions></Application></Applications></Package>"#;

    #[test]
    fn a_manifest_gives_its_startup_tasks() {
        assert_eq!(declared(MANIFEST, r"C:\P"), [
            Declared { id: "Own.Start".into(), title: "ms-resource:AppName".into(), command: r#""C:\P\App.exe""#.into() },
            Declared { id: "Tray".into(), title: "Tom & Co".into(), command: r#""C:\P\app\Tray.exe" --a & b"#.into() },
        ]);
        assert!(declared("", "x").is_empty() && declared("<Extension Category=\"windows.startupTask\"", "x").is_empty());
    }

    #[test]
    fn package_names_split_into_family_and_version() {
        let (family_name, new) = family("SpotifyAB.SpotifyMusic_1.314.3042.0_x64__zpdnekdrzrea0").unwrap();
        assert_eq!(family_name, "SpotifyAB.SpotifyMusic_zpdnekdrzrea0");
        assert!(new > family("SpotifyAB.SpotifyMusic_1.99.0.0_x64__zpdnekdrzrea0").unwrap().1, "versions compare as numbers");
        assert_eq!(family("A.B_1.0.0.0_neutral_split.language-pl_abc"), None);
        assert_eq!(family("junk"), None);
    }

    #[test]
    fn resource_names_of_a_package() {
        let full = "Microsoft.YourPhone_1.2.3.4_x64__8wekyb3d8bbwe";
        assert_eq!(indirect(full, "ms-resource:AppName").unwrap(), format!("@{{{full}?ms-resource://Microsoft.YourPhone/Resources/AppName}}"));
        assert_eq!(indirect(full, "ms-resource:Main/AppName").unwrap(), format!("@{{{full}?ms-resource://Microsoft.YourPhone/Main/AppName}}"));
        assert_eq!(indirect(full, "ms-resource://X/R/N").unwrap(), format!("@{{{full}?ms-resource://X/R/N}}"));
        assert_eq!(indirect(full, "Phone Link"), None);
        // no such package here: the text cannot be loaded, and a reference must never be shown
        assert_eq!(title(full, "ms-resource:No", "Phone Link"), "Phone Link");
        assert_eq!(title(full, "", ""), "YourPhone");
    }

    #[test]
    fn states_are_those_of_windows() {
        assert_eq!([0, 1, 2, 3, 4].map(is_on), [false, false, true, false, true]);
        assert_eq!((changed(0, true), changed(2, false), changed(1, true)), (Ok(ON), Ok(OFF_BY_USER), Ok(ON)));
        assert_eq!((changed(3, true), changed(4, false)), (Err(1260), Err(1260)));
    }

    #[test]
    #[ignore = "reads the Store apps of this PC and prints them with the time it took"]
    fn live_apps() {
        for _ in 0..3 {
            let t = std::time::Instant::now();
            let n = apps().len();
            println!("{n} startup tasks in {:?}", t.elapsed());
        }
        for (key, i) in apps() {
            println!("{} | {} | {} | {}", i.enabled, i.name, &key[STATES.len()..], i.command);
        }
        let t = std::time::Instant::now();
        println!("whole list: {} in {:?}", super::super::list().len(), t.elapsed());
    }
}
