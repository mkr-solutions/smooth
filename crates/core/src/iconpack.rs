//! Sets of app icons that are drawn in one style. They are free software made by others and are not a part of this
//! program: an icon is fetched from where its makers keep it, when the user asks for the set, and kept as it came.

pub struct Pack {
    pub id: &'static str,
    pub name: &'static str,
    /// Where its app icons are; the name of one and `.svg` follow.
    pub base: &'static str,
}

/// All of them are under the GPL 3.0.
pub const PACKS: [Pack; 4] = [
    Pack { id: "papirus", name: "Papirus", base: "https://raw.githubusercontent.com/PapirusDevelopmentTeam/papirus-icon-theme/master/Papirus/64x64/apps/" },
    Pack { id: "tela", name: "Tela", base: "https://raw.githubusercontent.com/vinceliuice/Tela-icon-theme/master/src/scalable/apps/" },
    Pack { id: "fluent", name: "Fluent", base: "https://raw.githubusercontent.com/vinceliuice/Fluent-icon-theme/master/src/scalable/apps/" },
    Pack { id: "colloid", name: "Colloid", base: "https://raw.githubusercontent.com/vinceliuice/Colloid-icon-theme/main/src/apps/scalable/" },
];

pub fn find(id: &str) -> Option<&'static Pack> {
    PACKS.iter().find(|p| p.id == id)
}

/// Only what a file name of theirs is made of, so that a name can never lead anywhere else.
pub fn plain(name: &str) -> bool {
    !name.is_empty() && name.len() <= 80 && !name.starts_with('.') && name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '+'))
}

pub fn url(pack: &Pack, name: &str) -> Option<String> {
    plain(name).then(|| format!("{}{name}.svg", pack.base))
}

/// What the sets call the programs that Windows knows by another name: by the file of the program without `.exe`, or by
/// what the app is called, in small letters. Each with the names to try, the most likely first.
const KNOWN: &[(&str, &[&str])] = &[
    ("chrome", &["google-chrome"]),
    ("msedge", &["microsoft-edge"]),
    ("microsoft edge", &["microsoft-edge"]),
    ("code", &["visual-studio-code", "visualstudiocode"]),
    ("visual studio code", &["visual-studio-code", "visualstudiocode"]),
    ("explorer", &["system-file-manager", "file-manager"]),
    ("file explorer", &["system-file-manager", "file-manager"]),
    ("windowsterminal", &["utilities-terminal", "terminal"]),
    ("terminal", &["utilities-terminal", "terminal"]),
    ("cmd", &["utilities-terminal", "terminal"]),
    ("powershell", &["utilities-terminal", "terminal"]),
    ("pwsh", &["utilities-terminal", "terminal"]),
    ("notepad", &["accessories-text-editor", "text-editor"]),
    ("calculator", &["accessories-calculator"]),
    ("calculatorapp", &["accessories-calculator"]),
    ("calc", &["accessories-calculator"]),
    ("settings", &["preferences-system"]),
    ("systemsettings", &["preferences-system"]),
    ("taskmgr", &["utilities-system-monitor"]),
    ("task manager", &["utilities-system-monitor"]),
    ("camera", &["accessories-camera"]),
    ("snipping tool", &["accessories-screenshot"]),
    ("snippingtool", &["accessories-screenshot"]),
    ("spotify", &["spotify-client"]),
    ("obs64", &["obs"]),
    ("obs studio", &["obs"]),
    ("winword", &["ms-word"]),
    ("word", &["ms-word"]),
    ("excel", &["ms-excel"]),
    ("powerpnt", &["ms-powerpoint"]),
    ("powerpoint", &["ms-powerpoint"]),
    ("outlook", &["ms-outlook"]),
    ("olk", &["ms-outlook"]),
    ("onenote", &["ms-onenote"]),
    ("githubdesktop", &["github-desktop", "github"]),
    ("github desktop", &["github-desktop", "github"]),
    ("signal", &["signal-desktop"]),
    ("idea64", &["idea"]),
    ("pycharm64", &["pycharm"]),
    ("studio64", &["android-studio"]),
    ("android studio", &["android-studio"]),
    ("7zfm", &["7zip"]),
    ("7-zip file manager", &["7zip"]),
    ("sublime_text", &["sublime-text"]),
    ("sublime text", &["sublime-text"]),
    ("docker desktop", &["docker-desktop", "docker"]),
    ("vmware", &["vmware-workstation"]),
    ("virtualboxvm", &["virtualbox"]),
    ("epicgameslauncher", &["epic-games"]),
    ("epic games launcher", &["epic-games"]),
    ("minecraftlauncher", &["minecraft"]),
    ("unity hub", &["unityhub"]),
    ("ms-teams", &["teams"]),
    ("microsoft teams", &["teams"]),
    ("brave", &["brave"]),
    ("mail", &["internet-mail"]),
];

/// The names to ask a set for, for the app called `name` whose program is the file `exe`. Three at most: nobody is
/// asked for more than that about one app.
pub fn names(name: &str, exe: &str) -> Vec<String> {
    let file = exe.rsplit(['\\', '/']).next().unwrap_or("").to_lowercase();
    let stem = file.strip_suffix(".exe").unwrap_or(&file).to_string();
    let called = name.trim().to_lowercase();
    let mut out: Vec<String> = vec![];
    let mut add = |n: String| {
        if plain(&n) && !out.contains(&n) && out.len() < 3 {
            out.push(n);
        }
    };
    for key in [stem.as_str(), called.as_str()] {
        if let Some((_, known)) = KNOWN.iter().find(|k| k.0 == key) {
            known.iter().for_each(|n| add(n.to_string()));
        }
    }
    // Most are called what their program is called.
    add(stem.trim_end_matches("64").trim_end_matches("32").to_string());
    add(called.split_whitespace().collect::<Vec<_>>().join("-"));
    out
}

/// In their folders one icon can stand for another: then the file holds nothing but the name of that one.
pub fn link(body: &str) -> Option<&str> {
    let t = body.trim();
    let name = t.strip_suffix(".svg")?;
    (t.len() < 120 && plain(name)).then_some(name)
}

/// Whether this is a drawing at all, and not the page of an error.
pub fn is_svg(body: &str) -> bool {
    let t = body.trim_start_matches('\u{feff}').trim_start();
    (t.starts_with("<svg") || t.starts_with("<?xml")) && t.contains("<svg")
}

/// How large a drawing says it is, if it says so in plain numbers: `width="64" height="64"`.
pub fn size(svg: &str) -> Option<(f32, f32)> {
    let tag = &svg[svg.find("<svg")?..];
    let tag = &tag[..tag.find('>')?];
    let number = |key: &str| {
        let at = tag.match_indices(key).find(|(i, _)| tag[..*i].ends_with(char::is_whitespace))?.0 + key.len();
        let rest = tag[at..].trim_start().strip_prefix('=')?.trim_start();
        let quote = rest.chars().next().filter(|c| matches!(c, '"' | '\''))?;
        let val = &rest[1..][..rest[1..].find(quote)?];
        val.trim().trim_end_matches("px").parse::<f32>().ok().filter(|v| v.is_finite() && *v > 0.0)
    };
    Some((number("width")?, number("height")?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn programs_are_asked_for_by_the_names_the_sets_use() {
        assert_eq!(names("Google Chrome", "C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe"), ["google-chrome", "chrome"]);
        assert_eq!(names("Visual Studio Code", "Code.exe"), ["visual-studio-code", "visualstudiocode", "code"]);
        assert_eq!(names("Calculator", ""), ["accessories-calculator", "calculator"]);
        assert_eq!(names("Firefox", "firefox.exe"), ["firefox"]);
        assert_eq!(names("IntelliJ IDEA", "idea64.exe"), ["idea", "intellij-idea"]);
        // What could lead elsewhere is not asked for.
        assert_eq!(names("../../x", "a b?.exe"), Vec::<String>::new());
        assert_eq!(names("", ""), Vec::<String>::new());
    }
    #[test]
    fn a_name_never_leaves_its_folder() {
        let p = &PACKS[0];
        assert_eq!(url(p, "firefox").unwrap(), format!("{}firefox.svg", p.base));
        assert!(url(p, "com.obsproject.Studio").is_some());
        for bad in ["", "..", "../x", "a/b", "a\\b", "a?b", "a b", "%2e%2e", ".hidden"] {
            assert_eq!(url(p, bad), None, "{bad}");
        }
        assert!(PACKS.iter().all(|p| p.base.starts_with("https://raw.githubusercontent.com/") && p.base.ends_with('/')));
        assert!(find("tela").is_some() && find("none").is_none());
    }
    #[test]
    fn one_icon_can_stand_for_another() {
        assert_eq!(link("visual-studio-code.svg"), Some("visual-studio-code"));
        assert_eq!(link(" spotify-client.svg\n"), Some("spotify-client"));
        assert_eq!(link("../../../etc/passwd.svg"), None);
        assert_eq!(link("<svg xmlns=\"x\"></svg>"), None);
        assert_eq!(link("404: Not Found"), None);
    }
    #[test]
    fn a_drawing_says_how_large_it_is() {
        assert_eq!(size("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"64\" height=\"64\" version=\"1\">"), Some((64.0, 64.0)));
        assert_eq!(size("<?xml version='1.0'?><svg stroke-width='2' height='48px' width='32'><rect width='9'/></svg>"), Some((32.0, 48.0)));
        assert_eq!(size("<svg viewBox=\"0 0 16 16\">"), None);
        assert_eq!(size("<svg width=\"100%\" height=\"100%\">"), None);
        assert!(is_svg("\u{feff}<?xml version=\"1.0\"?>\n<svg></svg>") && is_svg(" <svg></svg>") && !is_svg("<html>") && !is_svg("firefox.svg"));
    }
}
