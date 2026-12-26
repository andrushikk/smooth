//! Run changes to the process-wide language in isolation from other tests.
use smooth_core::config::Lang;
use smooth_core::date::{exact, Date};
use smooth_core::i18n::*;

#[test]
fn plurals_and_dates() {
    let p = ["plik", "pliki", "plików"];
    let f = |n| plural(n, "file", "files", p, ["файл", "файла", "файлов"]);
    let day = Date::new(2026, 12, 24);
    assert_eq!((f(1), f(2)), ("1 file".into(), "2 files".into()));
    set_language(Lang::Pl);
    assert_eq!((0..7).map(|d| capital(weekday(d))).collect::<String>(), "PoniedziałekWtorekŚrodaCzwartekPiątekSobotaNiedziela");
    assert_eq!([f(1), f(3), f(5), f(12), f(21), f(22)], ["1 plik", "3 pliki", "5 plików", "12 plików", "21 plików", "22 pliki"].map(String::from));
    assert_eq!(long_date(day), "czwartek, 24 grudnia");
    set_language(Lang::Ru);
    assert_eq!(tr("Settings"), "Настройки");
    assert_eq!(smooth_core::calc::show(2.5), "2,5");
    assert_eq!(tr("Missing translation"), "Missing translation");
    assert_eq!(long_date(day), "четверг, 24 декабря");
    assert_eq!(month(12), "Декабрь");
    assert_eq!(weekday_short(3), "чт");
    assert_eq!(exact(90), "1 мин 30 с");
    assert_eq!([f(0), f(1), f(11), f(14), f(21), f(24), f(111), f(122)], ["0 файлов", "1 файл", "11 файлов", "14 файлов", "21 файл", "24 файла", "111 файлов", "122 файла"].map(String::from));
    set_language(Lang::En);
    assert_eq!(long_date(day), "Thursday, December 24");
    assert_eq!(tr("Settings"), "Settings");
}
