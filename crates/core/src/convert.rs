//! Units and money inside search: `10 km in miles`, `72 f`, `$20 to eur`.
use crate::calc;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Length,
    Mass,
    Heat,
    Volume,
    Area,
    Speed,
    Data,
    Time,
    Energy,
    Power,
    Pressure,
}

struct Unit {
    /// What it is typed as, in small letters.
    names: &'static [&'static str],
    /// What it is shown as.
    sign: &'static str,
    kind: Kind,
    /// How many of the unit its kind is counted in one of them is, and where that one begins: only heat begins elsewhere.
    times: f64,
    plus: f64,
    /// What it becomes when nothing was asked for; none if that is anybody's guess.
    into: &'static str,
}
const fn unit(names: &'static [&'static str], sign: &'static str, kind: Kind, times: f64, into: &'static str) -> Unit {
    Unit { names, sign, kind, times, plus: 0.0, into }
}
const fn heat(names: &'static [&'static str], sign: &'static str, times: f64, plus: f64, into: &'static str) -> Unit {
    Unit { names, sign, kind: Kind::Heat, times, plus, into }
}

use Kind::*;
const UNITS: &[Unit] = &[
    unit(&["mm", "millimetre", "millimetres", "millimeter", "millimeters"], "mm", Length, 0.001, "in"),
    unit(&["cm", "centimetre", "centimetres", "centimeter", "centimeters"], "cm", Length, 0.01, "in"),
    unit(&["m", "metre", "metres", "meter", "meters"], "m", Length, 1.0, "ft"),
    unit(&["km", "kilometre", "kilometres", "kilometer", "kilometers"], "km", Length, 1000.0, "mi"),
    unit(&["in", "inch", "inches", "\""], "in", Length, 0.0254, "cm"),
    unit(&["ft", "foot", "feet", "'"], "ft", Length, 0.3048, "m"),
    unit(&["yd", "yard", "yards"], "yd", Length, 0.9144, "m"),
    unit(&["mi", "mile", "miles"], "mi", Length, 1609.344, "km"),
    unit(&["nmi", "nautical mile", "nautical miles"], "nmi", Length, 1852.0, "km"),
    unit(&["mg", "milligram", "milligrams"], "mg", Mass, 0.000_001, ""),
    unit(&["g", "gram", "grams"], "g", Mass, 0.001, "oz"),
    unit(&["kg", "kilo", "kilos", "kilogram", "kilograms"], "kg", Mass, 1.0, "lb"),
    unit(&["t", "tonne", "tonnes"], "t", Mass, 1000.0, "lb"),
    unit(&["oz", "ounce", "ounces"], "oz", Mass, 0.028_349_523_125, "g"),
    unit(&["lb", "lbs", "pound", "pounds"], "lb", Mass, 0.453_592_37, "kg"),
    unit(&["st", "stone"], "st", Mass, 6.350_293_18, "kg"),
    heat(&["c", "°c", "celsius"], "°C", 1.0, 273.15, "f"),
    heat(&["f", "°f", "fahrenheit"], "°F", 5.0 / 9.0, 273.15 - 32.0 * 5.0 / 9.0, "c"),
    heat(&["k", "kelvin"], "K", 1.0, 0.0, ""),
    unit(&["ml", "millilitre", "millilitres", "milliliter", "milliliters"], "ml", Volume, 0.001, "fl oz"),
    unit(&["cl"], "cl", Volume, 0.01, ""),
    unit(&["dl"], "dl", Volume, 0.1, ""),
    unit(&["l", "litre", "litres", "liter", "liters"], "l", Volume, 1.0, "gal"),
    unit(&["m3", "m³"], "m³", Volume, 1000.0, ""),
    unit(&["tsp", "teaspoon", "teaspoons"], "tsp", Volume, 0.004_928_921_593_75, "ml"),
    unit(&["tbsp", "tablespoon", "tablespoons"], "tbsp", Volume, 0.014_786_764_781_25, "ml"),
    unit(&["cup", "cups"], "cups", Volume, 0.236_588_236_5, "ml"),
    unit(&["fl oz", "floz"], "fl oz", Volume, 0.029_573_529_562_5, "ml"),
    unit(&["pt", "pint", "pints"], "pt", Volume, 0.473_176_473, "l"),
    unit(&["qt", "quart", "quarts"], "qt", Volume, 0.946_352_946, "l"),
    unit(&["gal", "gallon", "gallons"], "gal", Volume, 3.785_411_784, "l"),
    unit(&["m2", "m²", "sqm"], "m²", Area, 1.0, "ft2"),
    unit(&["km2", "km²"], "km²", Area, 1_000_000.0, "mi2"),
    unit(&["ha", "hectare", "hectares"], "ha", Area, 10_000.0, "acre"),
    unit(&["acre", "acres"], "acres", Area, 4_046.856_422_4, "ha"),
    unit(&["ft2", "ft²", "sqft"], "ft²", Area, 0.092_903_04, "m2"),
    unit(&["mi2", "mi²"], "mi²", Area, 2_589_988.110_336, "km2"),
    unit(&["m/s"], "m/s", Speed, 1.0, "km/h"),
    unit(&["km/h", "kmh", "kph"], "km/h", Speed, 1.0 / 3.6, "mph"),
    unit(&["mph"], "mph", Speed, 0.447_04, "km/h"),
    unit(&["kn", "knot", "knots"], "kn", Speed, 1852.0 / 3600.0, "km/h"),
    unit(&["b", "byte", "bytes"], "B", Data, 1.0, ""),
    unit(&["kb"], "KB", Data, 1024.0, ""),
    unit(&["mb"], "MB", Data, 1_048_576.0, ""),
    unit(&["gb"], "GB", Data, 1_073_741_824.0, ""),
    unit(&["tb"], "TB", Data, 1_099_511_627_776.0, ""),
    unit(&["ms"], "ms", Time, 0.001, ""),
    unit(&["s", "sec", "second", "seconds"], "s", Time, 1.0, ""),
    unit(&["min", "minute", "minutes"], "min", Time, 60.0, ""),
    unit(&["h", "hr", "hour", "hours"], "h", Time, 3600.0, ""),
    unit(&["d", "day", "days"], "d", Time, 86_400.0, ""),
    unit(&["wk", "week", "weeks"], "wk", Time, 604_800.0, ""),
    unit(&["j", "joule", "joules"], "J", Energy, 1.0, ""),
    unit(&["kj"], "kJ", Energy, 1000.0, "kcal"),
    unit(&["cal"], "cal", Energy, 4.184, ""),
    unit(&["kcal"], "kcal", Energy, 4184.0, "kj"),
    unit(&["wh"], "Wh", Energy, 3600.0, ""),
    unit(&["kwh"], "kWh", Energy, 3_600_000.0, ""),
    unit(&["w", "watt", "watts"], "W", Power, 1.0, ""),
    unit(&["kw"], "kW", Power, 1000.0, "hp"),
    unit(&["hp"], "hp", Power, 745.699_871_582_270_2, "kw"),
    unit(&["pa"], "Pa", Pressure, 1.0, ""),
    unit(&["kpa"], "kPa", Pressure, 1000.0, ""),
    unit(&["bar"], "bar", Pressure, 100_000.0, "psi"),
    unit(&["psi"], "psi", Pressure, 6_894.757_293_168, "bar"),
    unit(&["atm"], "atm", Pressure, 101_325.0, "bar"),
];

/// The money the European Central Bank has a rate for, and its own.
const CODES: [&str; 30] = [
    "eur", "usd", "jpy", "czk", "dkk", "gbp", "huf", "pln", "ron", "sek", "chf", "isk", "nok", "try", "aud", "brl", "cad", "cny", "hkd", "idr", "ils", "inr", "krw", "mxn", "myr", "nzd", "php", "sgd",
    "thb", "zar",
];
const SIGNS: [(char, &str); 4] = [('$', "USD"), ('€', "EUR"), ('£', "GBP"), ('¥', "JPY")];
/// Between the two, in any language. The words of the user's own come with the question.
const JOIN: [&str; 6] = ["in", "to", "as", "=", "->", "→"];

enum What {
    Unit(&'static Unit),
    Money(String),
}
fn what(name: &str) -> Option<What> {
    if let Some(u) = UNITS.iter().find(|u| u.names.contains(&name)) {
        return Some(What::Unit(u));
    }
    if CODES.contains(&name) {
        return Some(What::Money(name.to_uppercase()));
    }
    let mut c = name.chars();
    match (c.next(), c.next()) {
        (Some(s), None) => SIGNS.iter().find(|x| x.0 == s).map(|x| What::Money(x.1.into())),
        _ => None,
    }
}

/// So much of something, and perhaps what it is to become.
pub struct Ask {
    amount: f64,
    from: What,
    to: Option<What>,
}
impl Ask {
    /// It cannot be answered without today's rates.
    pub fn money(&self) -> bool {
        matches!(self.from, What::Money(_)) || matches!(self.to, Some(What::Money(_)))
    }
}

fn number(s: &str, comma: bool) -> Option<f64> {
    let s = if comma { s.replace(',', ".") } else { calc::ungroup(s, ',', '.').replace(',', ".") };
    s.parse::<f64>().ok().filter(|v| v.is_finite())
}

/// `comma`: the user writes decimals with one. `joiners`: the words of their language for `in` and `to`.
pub fn parse(q: &str, comma: bool, joiners: &[&str]) -> Option<Ask> {
    let low = q.trim().to_lowercase();
    // `$20`: the sign of money may stand in front.
    let first = low.chars().next()?;
    let lead = SIGNS.iter().find(|x| x.0 == first).map(|x| x.1);
    let s = if lead.is_some() { low[first.len_utf8()..].trim_start() } else { &low };
    let end = s.char_indices().find(|(i, c)| !(c.is_ascii_digit() || matches!(c, '.' | ',') || (*i == 0 && *c == '-'))).map_or(s.len(), |x| x.0);
    let amount = number(&s[..end], comma)?;
    let words: Vec<&str> = s[end..].split_whitespace().collect();
    // The unit is one word or two (`fl oz`), then perhaps a word that leads to the other one.
    let (from, rest) = match lead {
        Some(code) => (What::Money(code.into()), &words[..]),
        None => {
            let n = (1..=words.len().min(2)).rev().find(|n| what(&words[..*n].join(" ")).is_some())?;
            (what(&words[..n].join(" "))?, &words[n..])
        }
    };
    let rest = match rest {
        [first, more @ ..] if !more.is_empty() && (JOIN.contains(first) || joiners.contains(first)) => more,
        r => r,
    };
    let to = if rest.is_empty() { None } else { Some(what(&rest.join(" "))?) };
    Some(Ask { amount, from, to })
}

/// What search shows: the answer, what was asked, and the number alone to copy.
#[derive(Clone, Debug, PartialEq)]
pub struct Answer {
    pub title: String,
    pub from: String,
    pub copy: String,
}

/// As many places as say something: `6.2137`, `147.87`, `1024`.
fn show(v: f64) -> String {
    let a = v.abs();
    let places = if a >= 1000.0 {
        1
    } else if a >= 100.0 {
        2
    } else if a >= 1.0 {
        4
    } else {
        6
    };
    let p = 10f64.powi(places);
    calc::show((v * p).round() / p, false)
}

/// `rates`: only where the user wants money converted, and once they are here.
pub fn answer(a: &Ask, rates: Option<&Rates>) -> Option<Answer> {
    match (&a.from, &a.to) {
        (What::Unit(f), to) => {
            let t = match to {
                Some(What::Unit(t)) => *t,
                Some(What::Money(_)) => return None,
                None => UNITS.iter().find(|u| u.names.contains(&f.into))?,
            };
            if t.kind != f.kind {
                return None;
            }
            let n = show((a.amount * f.times + f.plus - t.plus) / t.times);
            Some(Answer { title: format!("{n} {}", t.sign), from: format!("{} {}", calc::show(a.amount, false), f.sign), copy: n })
        }
        (What::Money(f), to) => {
            let r = rates?;
            let t = match to {
                Some(What::Money(t)) => t.as_str(),
                Some(What::Unit(_)) => return None,
                None if f == "EUR" => "USD",
                None => "EUR",
            };
            let n = format!("{:.2}", a.amount / r.rate(f)? * r.rate(t)?);
            Some(Answer { title: format!("{n} {t}"), from: format!("{} {f} · {}", calc::show(a.amount, false), r.day), copy: n })
        }
    }
}

/// What a euro is worth in other money, as the European Central Bank says once a working day.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Rates {
    /// The day they are of, as the bank writes it.
    pub day: String,
    /// When they were asked for, in seconds since 1970.
    pub at: i64,
    pub per_euro: BTreeMap<String, f64>,
}
fn attr<'a>(s: &'a str, name: &str) -> Option<&'a str> {
    let i = s.find(&format!("{name}="))? + name.len() + 1;
    let quote = s[i..].chars().next().filter(|c| matches!(c, '\'' | '"'))?;
    let rest = &s[i + 1..];
    Some(&rest[..rest.find(quote)?])
}
impl Rates {
    /// From the bank's daily file. Whatever else is in it is not looked at.
    pub fn read(xml: &str, at: i64) -> Option<Rates> {
        let day = attr(xml, "time").filter(|d| d.len() == 10 && d.chars().all(|c| c.is_ascii_digit() || c == '-'))?.to_string();
        let one = |tag: &str| {
            let code = attr(tag, "currency").filter(|c| c.len() == 3 && c.chars().all(|c| c.is_ascii_alphabetic()))?.to_uppercase();
            let rate = attr(tag, "rate")?.parse::<f64>().ok().filter(|r| r.is_finite() && *r > 0.0)?;
            Some((code, rate))
        };
        let per_euro: BTreeMap<String, f64> = xml.split('<').filter_map(one).collect();
        (!per_euro.is_empty()).then_some(Rates { day, at, per_euro })
    }
    /// Time to ask again: twice a day is as often as anything can have changed.
    pub fn stale(&self, now: i64) -> bool {
        self.per_euro.is_empty() || now < self.at || now - self.at > 12 * 3600
    }
    fn rate(&self, code: &str) -> Option<f64> {
        if code == "EUR" {
            Some(1.0)
        } else {
            self.per_euro.get(code).copied()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn says(q: &str) -> Option<String> {
        answer(&parse(q, false, &["na"])?, None).map(|a| a.title)
    }
    #[test]
    fn units() {
        let ok = |q: &str, want: &str| assert_eq!(says(q).as_deref(), Some(want), "{q}");
        ok("10 km in miles", "6.2137 mi");
        ok("10km to mi", "6.2137 mi");
        ok("10 KM = mi", "6.2137 mi");
        ok("10 km mi", "6.2137 mi");
        // In the user's own words.
        ok("10 km na mi", "6.2137 mi");
        ok("1 mile in km", "1.6093 km");
        ok("72 f in c", "22.2222 °C");
        ok("-40 °f in °c", "-40 °C");
        ok("0 c in k", "273.15 K");
        ok("1 gb in mb", "1024 MB");
        ok("5 fl oz in ml", "147.87 ml");
        ok("100 km/h in mph", "62.1371 mph");
        ok("3 h in min", "180 min");
        ok("1.5 l in ml", "1500 ml");
        // Fifteen hundred to those who write decimals with a point, one and a half to the others.
        ok("1,500 m in km", "1.5 km");
        assert_eq!(answer(&parse("1,5 l in ml", true, &[]).unwrap(), None).unwrap().title, "1500 ml");
        // An inch is also the word that leads to the other unit.
        ok("10 in in cm", "25.4 cm");
        ok("10 in cm", "25.4 cm");
        ok("2 m in in", "78.7402 in");
        ok("0.001 mm in m", "0.000001 m");
    }
    #[test]
    fn a_unit_alone_becomes_its_counterpart() {
        let ok = |q: &str, want: &str| assert_eq!(says(q).as_deref(), Some(want), "{q}");
        ok("10 km", "6.2137 mi");
        ok("72 f", "22.2222 °C");
        ok("2.5 kg", "5.5116 lb");
        ok("6'", "1.8288 m");
        ok("1 bar", "14.5038 psi");
        ok("10 in", "25.4 cm");
        // What nobody could guess is asked for in full.
        for q in ["3 h", "5 gb", "10 k", "20 mg"] {
            assert_eq!(says(q), None, "{q}");
        }
    }
    #[test]
    fn what_is_asked_for_is_shown_with_the_answer() {
        let a = answer(&parse("10km in miles", false, &[]).unwrap(), None).unwrap();
        assert_eq!((a.from.as_str(), a.copy.as_str()), ("10 km", "6.2137"));
    }
    #[test]
    fn what_is_no_conversion() {
        for q in ["", "10", "km", "notepad", "10 apples", "10 km in kg", "10 km in apples", "7 zip", "1.2.3 km", "- km", "km 10", "10 km in mi please"] {
            assert_eq!(says(q), None, "{q}");
        }
    }
    const BANK: &str = "<?xml version=\"1.0\"?><gesmes:Envelope><gesmes:subject>Reference rates</gesmes:subject><Cube><Cube time='2026-12-24'>\n\
        <Cube currency='USD' rate='1.25'/><Cube currency='GBP' rate='0.75'/><Cube currency='JPY' rate='160'/><Cube currency='XX' rate='1'/><Cube currency='BAD' rate='-1'/></Cube></Cube></gesmes:Envelope>";
    #[test]
    fn money_needs_the_rates_of_the_day() {
        let r = Rates::read(BANK, 1000).unwrap();
        assert_eq!((r.day.as_str(), r.at, r.per_euro.len()), ("2026-12-24", 1000, 3));
        let says = |q: &str, r: Option<&Rates>| parse(q, false, &[]).and_then(|a| answer(&a, r)).map(|a| a.title);
        assert_eq!(says("10 usd in eur", Some(&r)).as_deref(), Some("8.00 EUR"));
        assert_eq!(says("10 gbp to usd", Some(&r)).as_deref(), Some("16.67 USD"));
        assert_eq!(says("$10", Some(&r)).as_deref(), Some("8.00 EUR"));
        assert_eq!(says("€10", Some(&r)).as_deref(), Some("12.50 USD"));
        assert_eq!(says("£ 3 in ¥", Some(&r)).as_deref(), Some("640.00 JPY"));
        assert_eq!(says("10 eur usd", Some(&r)).as_deref(), Some("12.50 USD"));
        assert_eq!(answer(&parse("10 usd", false, &[]).unwrap(), Some(&r)).unwrap().from, "10 USD · 2026-12-24");
        // Without them there is no answer, but it is known what is missing.
        assert_eq!(says("10 usd in eur", None), None);
        assert!(parse("10 usd in eur", false, &[]).unwrap().money() && parse("$5", false, &[]).unwrap().money());
        assert!(!parse("10 km", false, &[]).unwrap().money());
        // Money the bank says nothing about, and money that is no length.
        assert_eq!(says("10 pln in eur", Some(&r)), None);
        assert_eq!(says("10 usd in km", Some(&r)), None);
        assert_eq!(says("10 km in usd", Some(&r)), None);
    }
    #[test]
    fn rates_are_read_with_care() {
        assert_eq!(Rates::read("", 0), None);
        assert_eq!(Rates::read("<html>Service unavailable</html>", 0), None);
        assert_eq!(Rates::read("<Cube time='today'><Cube currency='USD' rate='1.1'/></Cube>", 0), None);
        assert_eq!(Rates::read("<Cube time=\"2026-12-24\"><Cube currency=\"USD\" rate=\"abc\"/></Cube>", 0), None);
        let r = Rates::read("<Cube time=\"2026-12-24\"><Cube currency=\"usd\" rate=\"1.1\"/></Cube>", 50_000).unwrap();
        assert_eq!(r.per_euro["USD"], 1.1);
        assert!(!r.stale(50_000 + 3600) && r.stale(50_000 + 13 * 3600) && r.stale(40_000) && Rates::default().stale(0));
        let text = serde_json::to_string(&r).unwrap();
        assert_eq!(serde_json::from_str::<Rates>(&text).unwrap(), r);
    }
}
