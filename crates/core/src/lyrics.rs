//! The words of a song with their times, as lrclib.net has them, and the line that is being sung.
use serde::Deserialize;

/// When a line begins, in seconds, and the line. In the order of the song.
pub type Lines = Vec<(f64, String)>;

/// What a song is called for this: who sings it and its title. Nothing without a title.
pub fn key(artist: &str, title: &str) -> Option<String> {
    let (artist, title) = (artist.trim(), title.trim());
    (!title.is_empty()).then(|| format!("{artist}\n{title}"))
}

/// Where to ask for it. The answer is a list of songs that fit.
pub fn url(artist: &str, title: &str) -> String {
    let e = crate::search::encode;
    format!("https://lrclib.net/api/search?track_name={}&artist_name={}", e(title.trim()), e(artist.trim()))
}

/// `[01:02.50]A line`, one below the other. A line may begin at several times. What is not a time is about the song
/// and is left out.
pub fn parse(lrc: &str) -> Lines {
    let mut out = vec![];
    for line in lrc.lines() {
        let (mut rest, mut times) = (line.trim(), vec![]);
        while let Some((tag, after)) = rest.strip_prefix('[').and_then(|r| r.split_once(']')) {
            let Some(t) = time(tag) else { break };
            times.push(t);
            rest = after.trim_start();
        }
        out.extend(times.into_iter().map(|t| (t, rest.trim().to_string())));
    }
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out
}
/// `01:02.50`, `1:02` or `01:02:50`: minutes, seconds and what is left of a second.
fn time(tag: &str) -> Option<f64> {
    let (m, s) = tag.split_once(':')?;
    let s = s.replacen(':', ".", 1);
    let (m, s) = (m.trim().parse::<u32>().ok()?, s.trim().parse::<f64>().ok()?);
    (s.is_finite() && (0.0..60.0).contains(&s)).then_some(m as f64 * 60.0 + s)
}

/// The line that is sung at this second. Nothing before the first one and where the song has no words for a while.
pub fn line(lines: &Lines, at: f64) -> Option<&str> {
    let i = lines.partition_point(|l| l.0 <= at);
    lines.get(i.checked_sub(1)?).map(|l| l.1.as_str()).filter(|l| !l.is_empty())
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Song {
    #[serde(default)]
    duration: f64,
    #[serde(default)]
    synced_lyrics: Option<String>,
}
/// Out of the songs that were found, the words of the one that is as long as what plays: another recording of it has
/// other times. Without a length, the first one that has words with times.
pub fn choose(answer: &str, seconds: f64) -> Option<Lines> {
    let songs: Vec<Song> = serde_json::from_str(answer).ok()?;
    let with = songs.iter().filter_map(|s| Some((s.duration, parse(s.synced_lyrics.as_deref()?)))).filter(|s| !s.1.is_empty());
    match seconds > 0.0 {
        true => with.filter(|s| (s.0 - seconds).abs() <= 3.0).min_by(|a, b| (a.0 - seconds).abs().total_cmp(&(b.0 - seconds).abs())),
        false => with.take(1).next(),
    }
    .map(|s| s.1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_are_read_with_their_times() {
        let l = parse("[ar: Somebody]\n[00:01.50]first\n[00:10.00][01:10.00] again \n[00:05]\nno time\n[00:07:25]old way\n[1:99.0]wrong");
        assert_eq!(l, [(1.5, "first".into()), (5.0, String::new()), (7.25, "old way".into()), (10.0, "again".into()), (70.0, "again".into())]);
        assert!(parse("").is_empty());
    }
    #[test]
    fn the_line_that_is_sung_is_the_last_one_that_began() {
        let l = parse("[00:02.00]one\n[00:04.00]\n[00:06.00]two");
        assert_eq!(line(&l, 0.0), None);
        assert_eq!(line(&l, 2.0), Some("one"));
        assert_eq!(line(&l, 3.9), Some("one"));
        assert_eq!(line(&l, 4.5), None, "nothing is sung there");
        assert_eq!(line(&l, 600.0), Some("two"));
        assert_eq!(line(&vec![], 3.0), None);
    }
    #[test]
    fn the_recording_of_the_same_length_is_chosen() {
        let answer =
            r#"[{"id":1,"duration":200.0,"syncedLyrics":"[00:01.00]live"},{"id":2,"duration":181.0,"syncedLyrics":"[00:01.00]album"},{"id":3,"duration":180.0,"syncedLyrics":null,"plainLyrics":"x"}]"#;
        assert_eq!(choose(answer, 180.0), Some(vec![(1.0, "album".into())]));
        assert_eq!(choose(answer, 0.0), Some(vec![(1.0, "live".into())]));
        assert_eq!(choose(answer, 500.0), None);
        assert_eq!(choose("[]", 180.0), None);
        assert_eq!(choose("<html>", 180.0), None);
    }
    #[test]
    fn a_song_is_asked_for_by_name() {
        assert_eq!(url(" Ada & Co ", "Tea for two"), "https://lrclib.net/api/search?track_name=Tea%20for%20two&artist_name=Ada%20%26%20Co");
        assert_eq!(key("a", " b "), Some("a\nb".into()));
        assert_eq!(key("a", " "), None);
    }
}
