//! English is the source language; the key is the English text itself.
use crate::config::Lang;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::OnceLock;

static LANGUAGE: AtomicU8 = AtomicU8::new(Lang::En as u8);

/// The shell resolves Auto against the system language before calling this.
pub fn set_language(lang: Lang) {
    LANGUAGE.store(lang as u8, Ordering::Relaxed);
}

pub fn language() -> Lang {
    match LANGUAGE.load(Ordering::Relaxed) {
        n if n == Lang::Pl as u8 => Lang::Pl,
        n if n == Lang::Ru as u8 => Lang::Ru,
        _ => Lang::En,
    }
}

pub fn language_code() -> &'static str {
    match language() {
        Lang::Pl => "pl",
        Lang::Ru => "ru",
        _ => "en",
    }
}

pub fn decimal_comma() -> bool {
    matches!(language(), Lang::Pl | Lang::Ru)
}

type Table = HashMap<&'static str, &'static str>;
fn table(lang: Lang) -> Option<&'static Table> {
    static PL: OnceLock<Table> = OnceLock::new();
    static RU: OnceLock<Table> = OnceLock::new();
    let (cache, source) = match lang {
        Lang::Pl => (&PL, include_str!("pl.txt")),
        Lang::Ru => (&RU, include_str!("ru.txt")),
        _ => return None,
    };
    Some(cache.get_or_init(|| source.lines().filter_map(|l| l.split_once(" = ")).collect()))
}

pub fn tr(en: &'static str) -> &'static str {
    table(language()).and_then(|t| t.get(en).copied()).unwrap_or(en)
}
pub fn known(en: &str) -> bool {
    [Lang::Pl, Lang::Ru].into_iter().all(|l| table(l).is_some_and(|t| t.contains_key(en)))
}

/// Both languages use three forms. Russian also uses the singular for 21, 31, etc.
pub fn plural(n: u64, one: &str, many: &str, pl: [&str; 3], ru: [&str; 3]) -> String {
    let lang = language();
    let word = match lang {
        Lang::Pl | Lang::Ru => {
            let forms = if lang == Lang::Ru { ru } else { pl };
            match (n % 10, n % 100) {
                (1, t) if n == 1 || (lang == Lang::Ru && t != 11) => forms[0],
                (2..=4, t) if !(12..=14).contains(&t) => forms[1],
                _ => forms[2],
            }
        }
        _ if n == 1 => one,
        _ => many,
    };
    format!("{n} {word}")
}

const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const MONTHS_PL: [&str; 12] = ["stycznia", "lutego", "marca", "kwietnia", "maja", "czerwca", "lipca", "sierpnia", "września", "października", "listopada", "grudnia"];
const MONTHS_PL_NOM: [&str; 12] = ["Styczeń", "Luty", "Marzec", "Kwiecień", "Maj", "Czerwiec", "Lipiec", "Sierpień", "Wrzesień", "Październik", "Listopad", "Grudzień"];
const DAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
const DAYS_PL: [&str; 7] = ["poniedziałek", "wtorek", "środa", "czwartek", "piątek", "sobota", "niedziela"];
const SHORT_PL: [&str; 7] = ["pon.", "wt.", "śr.", "czw.", "pt.", "sob.", "niedz."];

const MONTHS_RU: [&str; 12] = ["января", "февраля", "марта", "апреля", "мая", "июня", "июля", "августа", "сентября", "октября", "ноября", "декабря"];
const MONTHS_RU_NOM: [&str; 12] = ["Январь", "Февраль", "Март", "Апрель", "Май", "Июнь", "Июль", "Август", "Сентябрь", "Октябрь", "Ноябрь", "Декабрь"];
const DAYS_RU: [&str; 7] = ["понедельник", "вторник", "среда", "четверг", "пятница", "суббота", "воскресенье"];
const SHORT_RU: [&str; 7] = ["пн", "вт", "ср", "чт", "пт", "сб", "вс"];

pub fn weekday(w: usize) -> &'static str {
    match language() {
        Lang::Pl => DAYS_PL[w % 7],
        Lang::Ru => DAYS_RU[w % 7],
        _ => DAYS[w % 7],
    }
}
pub fn weekday_short(w: usize) -> &'static str {
    match language() {
        Lang::Pl => SHORT_PL[w % 7],
        Lang::Ru => SHORT_RU[w % 7],
        _ => &DAYS[w % 7][..3],
    }
}
pub fn month(m: u8) -> &'static str {
    let i = (m.max(1) as usize - 1) % 12;
    match language() {
        Lang::Pl => MONTHS_PL_NOM[i],
        Lang::Ru => MONTHS_RU_NOM[i],
        _ => MONTHS[i],
    }
}
pub fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}
/// `Thursday, December 24` / `czwartek, 24 grudnia`.
pub fn long_date(d: crate::date::Date) -> String {
    let i = (d.m.max(1) as usize - 1) % 12;
    match language() {
        Lang::Pl => format!("{}, {} {}", weekday(d.weekday()), d.d, MONTHS_PL[i]),
        Lang::Ru => format!("{}, {} {}", weekday(d.weekday()), d.d, MONTHS_RU[i]),
        _ => format!("{}, {} {}", weekday(d.weekday()), MONTHS[i], d.d),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn translations_match() {
        let pl = table(Lang::Pl).unwrap();
        let ru = table(Lang::Ru).unwrap();
        assert_eq!(ru.len(), include_str!("ru.txt").lines().count());
        assert_eq!(pl.len(), ru.len());
        for key in pl.keys() {
            let value = ru[key];
            assert!(!value.trim().is_empty(), "{key}");
            assert_eq!(key.matches("{}").count(), value.matches("{}").count(), "{key}");
        }
    }
}
