//! Which entries of an archive belong to the chosen names.
use super::read::central_directory;
use std::{fs, path::Path};

/// Unpacked size of `names` and of what is in them; 0 when the archive cannot be read.
pub fn size_of(archive: &Path, names: &[String]) -> u64 {
    let (pick, mut total) = (chosen(names), 0);
    let _ = fs::File::open(archive).and_then(|mut f| central_directory(&mut f, |name, e| if pick(&name).is_some() { total += e.usize; }));
    total
}

/// Where an entry goes when `names` are taken out; None for the others.
pub(super) fn chosen(names: &[String]) -> impl Fn(&str) -> Option<String> + '_ {
    let chosen: std::collections::HashSet<&str> = names.iter().map(|s| s.trim_matches('/')).collect();
    move |n: &str| -> Option<String> {
        let n = n.replace('\\', "/");
        let n = n.trim_start_matches('/');
        let entry = n.trim_end_matches('/');
        // the entry itself or a folder above it was chosen: look up each of its prefixes
        let end = entry.match_indices('/').map(|(i, _)| i).chain([entry.len()]).find(|&end| chosen.contains(&entry[..end]))?;
        Some(n[entry[..end].rfind('/').map_or(0, |i| i + 1)..].to_string())
    }
}
