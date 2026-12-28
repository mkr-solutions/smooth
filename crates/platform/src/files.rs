//! Finding files through the index Windows already keeps. Nothing is indexed here.
use smooth_core::folder::Entry;
use windows::core::*;
use windows::Storage::Search::*;
use windows::Storage::*;
use windows::Win32::Storage::FileSystem::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Hit {
    pub name: String,
    pub path: String,
    pub folder: bool,
}

/// Files and folders under the user's profile whose name contains every word of `query`.
pub fn search(query: &str, max: usize) -> Result<Vec<Hit>> {
    let Some((home, names)) = home().zip(names(query)) else { return Ok(vec![]) };
    find(&home, &names, max)
}
/// The same everywhere else, for those who let Windows index more than their own folders. A disk it does not index has
/// nothing to say, and says so at once.
pub fn elsewhere(query: &str, max: usize) -> Vec<Hit> {
    let Some((home, names)) = home().zip(names(query)) else { return vec![] };
    let filter = format!("{names} AND NOT System.ItemPathDisplay:~<\"{home}\\\"");
    let mut out = vec![];
    for disk in crate::stats::fixed() {
        if out.len() < max {
            out.extend(find(&format!("{disk}:\\"), &filter, max - out.len()).unwrap_or_default());
        }
    }
    out
}

/// What is in a folder, without what is hidden; `None` when it cannot be read.
pub fn list(path: &str) -> Option<Vec<Entry>> {
    use std::os::windows::fs::MetadataExt;
    // `C:` alone is wherever this program happens to be on that disk.
    let dir = if path.ends_with(':') { format!("{path}\\") } else { path.to_string() };
    // Windows counts from 1601; everything here goes by the seconds since 1970.
    let seconds = |t: u64| (t / 10_000_000) as i64 - crate::util::EPOCH;
    let all = std::fs::read_dir(dir).ok()?.flatten().filter_map(|e| {
        // Comes with the name, so the files themselves are not touched.
        let m = e.metadata().ok()?;
        let is = |bits: FILE_FLAGS_AND_ATTRIBUTES| m.file_attributes() & bits.0 != 0;
        (!is(FILE_ATTRIBUTE_HIDDEN | FILE_ATTRIBUTE_SYSTEM)).then(|| Entry {
            name: e.file_name().to_string_lossy().into_owned(),
            path: e.path().to_string_lossy().into_owned(),
            folder: is(FILE_ATTRIBUTE_DIRECTORY),
            changed: seconds(m.last_write_time().max(m.creation_time())),
            away: is(FILE_ATTRIBUTE_OFFLINE | FILE_ATTRIBUTE_RECALL_ON_OPEN | FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS),
        })
    });
    Some(all.collect())
}
/// The Recycle Bin, as the shell names it.
pub const BIN: &str = "::{645FF040-5081-101B-9F08-00AA002F954E}";
/// How many things are in the Recycle Bin, on all disks.
pub fn bin_count() -> Option<u64> {
    use windows::Win32::UI::Shell::{SHQueryRecycleBinW, SHQUERYRBINFO};
    let mut info = SHQUERYRBINFO { cbSize: size_of::<SHQUERYRBINFO>() as u32, ..Default::default() };
    unsafe { SHQueryRecycleBinW(PCWSTR::null(), &mut info).ok()? };
    Some(info.i64NumItems.max(0) as u64)
}
/// Windows asks first, in its own words, and nothing is gone before the answer.
pub fn empty_bin() {
    unsafe {
        let _ = windows::Win32::UI::Shell::SHEmptyRecycleBinW(None, PCWSTR::null(), 0);
    }
}
/// Move files to the Recycle Bin, from where they can come back. Never past it: what does not fit there is asked about.
pub fn recycle(files: &[String]) -> bool {
    use windows::Win32::UI::Shell::*;
    if files.is_empty() {
        return false;
    }
    // One after the other, each ended by a zero, and one more zero after the last.
    let from: Vec<u16> = files.iter().flat_map(|f| f.encode_utf16().chain([0])).chain([0]).collect();
    let mut op = SHFILEOPSTRUCTW { wFunc: FO_DELETE, pFrom: PCWSTR(from.as_ptr()), fFlags: (FOF_ALLOWUNDO | FOF_WANTNUKEWARNING).0 as u16, ..Default::default() };
    unsafe { SHFileOperationW(&mut op) == 0 && !op.fAnyOperationsAborted.as_bool() }
}
/// Where the browser puts things.
pub fn downloads() -> Option<String> {
    crate::apps::known_dir(&windows::Win32::UI::Shell::FOLDERID_Downloads).map(|p| p.to_string_lossy().into_owned())
}

/// What programs keep for themselves, and shortcuts to apps, which are found as apps.
const OF_NO_USE: [&str; 2] = [r"\AppData\", r"\Start Menu\"];

fn home() -> Option<String> {
    std::env::var("USERPROFILE").ok().filter(|h| !h.is_empty())
}
/// The question to the index: every word somewhere in the name.
fn names(query: &str) -> Option<String> {
    let words: Vec<String> = query.split_whitespace().map(|w| w.replace(['"', '*', '(', ')', ':'], "")).filter(|w| !w.is_empty()).collect();
    (!words.is_empty()).then(|| words.iter().map(|w| format!("System.FileName:~=\"{w}\"")).collect::<Vec<_>>().join(" AND "))
}
fn find(dir: &str, filter: &str, max: usize) -> Result<Vec<Hit>> {
    let o = QueryOptions::new()?;
    o.SetFolderDepth(FolderDepth::Deep)?;
    o.SetIndexerOption(IndexerOption::OnlyUseIndexer)?;
    o.SetUserSearchFilter(&HSTRING::from(filter))?;
    let sort = o.SortOrder()?;
    sort.Clear()?;
    sort.Append(&SortEntry { PropertyName: h!("System.DateModified").clone(), AscendingOrder: false })?;
    let dir = StorageFolder::GetFolderFromPathAsync(&HSTRING::from(dir))?.join()?;
    let items = dir.CreateItemQueryWithOptions(&o)?.GetItemsAsync(0, max as u32)?.join()?;
    Ok(items
        .into_iter()
        .filter_map(|i| Some(Hit { name: i.Name().ok()?.to_string(), path: i.Path().ok()?.to_string(), folder: i.IsOfType(StorageItemTypes::Folder).unwrap_or(false) }))
        .filter(|h| !h.path.is_empty() && !OF_NO_USE.iter().any(|p| h.path.contains(p)))
        .collect())
}

/// Tell which files in a folder match, and how large they are, whenever something changes there while `on` is set. For
/// downloads that are under way: nothing is done between changes, and at most once a second during them.
pub fn watch_folder(dir: String, on: std::sync::Arc<std::sync::atomic::AtomicBool>, wanted: fn(&str) -> bool, post: crate::Post<Vec<(String, u64)>>) {
    use std::sync::atomic::Ordering::Relaxed;
    use windows::Win32::Foundation::WAIT_OBJECT_0;
    use windows::Win32::System::Threading::{WaitForSingleObject, INFINITE};
    crate::util::thread("folder", move || unsafe {
        let Ok(h) = FindFirstChangeNotificationW(&HSTRING::from(dir.as_str()), false, FILE_NOTIFY_CHANGE_FILE_NAME | FILE_NOTIFY_CHANGE_SIZE) else { return };
        if h.is_invalid() {
            return;
        }
        let look = || -> Vec<(String, u64)> {
            let Ok(all) = std::fs::read_dir(&dir) else { return vec![] };
            all.flatten()
                .filter_map(|e| {
                    let name = e.file_name().to_string_lossy().into_owned();
                    wanted(&name).then(|| (name, e.metadata().map(|m| m.len()).unwrap_or(0)))
                })
                .collect()
        };
        let mut had = false;
        loop {
            if on.load(Relaxed) {
                let now = look();
                // Nothing to tell while there was nothing and there is nothing.
                if had || !now.is_empty() {
                    had = !now.is_empty();
                    post(now);
                }
            }
            if WaitForSingleObject(h, INFINITE) != WAIT_OBJECT_0 || FindNextChangeNotification(h).is_err() {
                let _ = FindCloseChangeNotification(h);
                return;
            }
            std::thread::sleep(std::time::Duration::from_secs(1));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_is_dated_on_the_clock_that_everything_else_goes_by() {
        let dir = std::env::temp_dir().join(format!("smooth-dated-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("new.txt"), "written by a test of Smooth").unwrap();
        let found = list(&dir.to_string_lossy()).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        // Written just now: what asks for the files of today compares it with `util::now`.
        let now = crate::util::now();
        assert!((found[0].changed - now).abs() < 120, "{} {now}", found[0].changed);
    }

    #[test]
    #[ignore = "leaves a small file in the Recycle Bin of whoever runs it"]
    fn what_is_thrown_away_is_in_the_bin_and_not_gone_for_good() {
        let file = std::env::temp_dir().join(format!("smooth-recycle-test-{}.txt", std::process::id()));
        std::fs::write(&file, "thrown away by a test of Smooth").unwrap();
        let before = bin_count().unwrap();
        assert!(recycle(&[file.to_string_lossy().into_owned()]));
        assert!(!file.exists());
        assert_eq!(bin_count().unwrap(), before + 1);
    }
}
