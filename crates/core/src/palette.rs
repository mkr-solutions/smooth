//! The command palette: a search in the middle of the screen whose results can open a page of their own.

/// Where the list begins so that the chosen row is in view, moving as little as it can.
pub fn top(top: usize, chosen: usize, rows: usize, all: usize) -> usize {
    let last = all.saturating_sub(rows);
    top.clamp((chosen + 1).saturating_sub(rows), chosen).min(last)
}

/// What Escape does: one step back at a time, from what was typed to the page before and then out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leave {
    Clear,
    Back,
    Close,
}
pub fn escape(typed: bool, depth: usize) -> Leave {
    match (typed, depth) {
        (true, _) => Leave::Clear,
        (false, 0) => Leave::Close,
        _ => Leave::Back,
    }
}

/// A profile of Windows Terminal.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Profile {
    pub name: String,
    /// With its braces, or empty when the settings give none.
    pub guid: String,
    /// What it runs, or who made it: `wsl.exe -d Ubuntu`, `Windows.Terminal.Azure`.
    pub about: String,
}
impl Profile {
    /// What `wt.exe` is started with to open it.
    pub fn args(&self) -> String {
        if self.guid.is_empty() {
            format!("-p \"{}\"", self.name.replace('"', "\\\""))
        } else {
            format!("-p \"{}\"", self.guid)
        }
    }
}

/// The settings are JSON with comments, and a comma may follow the last of a list.
fn plain(text: &str) -> String {
    let (mut out, mut chars) = (String::with_capacity(text.len()), text.trim_start_matches('\u{feff}').chars().peekable());
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                out.push(c);
                while let Some(c) = chars.next() {
                    out.push(c);
                    match c {
                        '\\' => out.extend(chars.next()),
                        '"' => break,
                        _ => {}
                    }
                }
            }
            '/' if chars.peek() == Some(&'/') => {
                while chars.peek().is_some_and(|c| *c != '\n') {
                    chars.next();
                }
            }
            '/' if chars.peek() == Some(&'*') => {
                chars.next();
                let mut star = false;
                for c in chars.by_ref() {
                    if star && c == '/' {
                        break;
                    }
                    star = c == '*';
                }
                out.push(' ');
            }
            ']' | '}' => {
                let kept = out.trim_end().len();
                if out[..kept].ends_with(',') {
                    out.truncate(kept - 1);
                }
                out.push(c);
            }
            c => out.push(c),
        }
    }
    out
}

/// The profiles in the settings of Windows Terminal that it shows in its own list, the one it starts with first.
pub fn profiles(settings: &str) -> Vec<Profile> {
    let Ok(all) = serde_json::from_str::<serde_json::Value>(&plain(settings)) else { return vec![] };
    // A list of them, or since 2020 a list inside of what they have in common.
    let list = match &all["profiles"] {
        serde_json::Value::Array(l) => l.as_slice(),
        p => p["list"].as_array().map_or(&[][..], |l| l.as_slice()),
    };
    let text = |p: &serde_json::Value, k: &str| p[k].as_str().unwrap_or("").trim().to_string();
    let mut out: Vec<Profile> = list
        .iter()
        .filter(|p| p["hidden"].as_bool() != Some(true))
        .map(|p| Profile { name: text(p, "name"), guid: text(p, "guid"), about: [text(p, "commandline"), text(p, "source")].into_iter().find(|t| !t.is_empty()).unwrap_or_default() })
        .filter(|p| !p.name.is_empty())
        .collect();
    let first = all["defaultProfile"].as_str().unwrap_or("");
    if let Some(i) = out.iter().position(|p| !first.is_empty() && (p.guid.eq_ignore_ascii_case(first) || p.name == first)) {
        out[..=i].rotate_right(1);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_chosen_row_stays_in_view() {
        // Down the list: nothing moves until the last row in view is passed.
        assert_eq!((0..12).scan(0, |t, i| Some(std::mem::replace(t, top(*t, i, 8, 12)))).last(), Some(3));
        assert_eq!(top(0, 7, 8, 12), 0);
        assert_eq!(top(0, 8, 8, 12), 1);
        assert_eq!(top(4, 11, 8, 12), 4);
        // And up again: the list stays until the first row in view is passed.
        assert_eq!(top(4, 5, 8, 12), 4);
        assert_eq!(top(4, 3, 8, 12), 3);
        // From the first to the last and back, as the arrows go around.
        assert_eq!(top(0, 11, 8, 12), 4);
        assert_eq!(top(4, 0, 8, 12), 0);
        // A shorter list has nothing to move.
        assert_eq!(top(3, 2, 8, 5), 0);
        assert_eq!(top(0, 0, 8, 0), 0);
    }
    #[test]
    fn escape_goes_one_step_back() {
        assert_eq!(escape(true, 2), Leave::Clear);
        assert_eq!(escape(false, 2), Leave::Back);
        assert_eq!(escape(true, 0), Leave::Clear);
        assert_eq!(escape(false, 0), Leave::Close);
    }
    #[test]
    fn reads_the_profiles_of_terminal() {
        let settings = r#"{
            // The one a new window starts with.
            "defaultProfile": "{574e775e-4f2a-5b96-ac1e-a2962a402336}",
            "profiles": {
                "defaults": { "font": { "face": "Cascadia Code" } },
                "list": [
                    { "guid": "{61c54bbd-c2c6-5271-96e7-009a87ff44bf}", "name": "Windows PowerShell", "commandline": "%SystemRoot%\\System32\\WindowsPowerShell\\v1.0\\powershell.exe" },
                    { "guid": "{0caa0dad-35be-5f56-a8ff-afceeeaa6101}", "name": "Command Prompt", "hidden": true },
                    /* made by Terminal itself */
                    { "guid": "{574e775e-4f2a-5b96-ac1e-a2962a402336}", "name": "PowerShell", "source": "Windows.Terminal.PowershellCore", "hidden": false },
                    { "guid": "{2c4de342-38b7-51cf-b940-2309a097f518}", "name": "Ubuntu // LTS", "source": "Windows.Terminal.Wsl", },
                    { "name": "My \"own\"" },
                ],
            },
        }"#;
        let p = profiles(settings);
        assert_eq!(p.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["PowerShell", "Windows PowerShell", "Ubuntu // LTS", "My \"own\""]);
        assert_eq!(p[0].about, "Windows.Terminal.PowershellCore");
        assert!(p[1].about.ends_with("powershell.exe"));
        assert_eq!(p[0].args(), "-p \"{574e775e-4f2a-5b96-ac1e-a2962a402336}\"");
        assert_eq!(p[3].args(), "-p \"My \\\"own\\\"\"");
        // As it was written before 2020, and with a name where the first one is said.
        let old = r#"{ "defaultProfile": "cmd", "profiles": [ { "name": "PowerShell" }, { "name": "cmd" } ] }"#;
        assert_eq!(profiles(old).iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["cmd", "PowerShell"]);
        assert_eq!(profiles("\u{feff}{ \"profiles\": { \"list\": [] } }"), []);
        assert_eq!(profiles("not json"), []);
        assert_eq!(profiles("{}"), []);
    }
}
