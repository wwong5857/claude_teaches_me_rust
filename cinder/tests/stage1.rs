use cinder::{get, remove, set, split_command};

#[test]
fn split_command_trims_both_parts() {
    assert_eq!(split_command("get name"), Some(("get", "name")));
    assert_eq!(
        split_command("  set  name Ada Lovelace "),
        Some(("set", "name Ada Lovelace"))
    );
    assert_eq!(split_command("list"), Some(("list", "")));
    assert_eq!(split_command("\tget\tname\n"), Some(("get", "name")));
    assert_eq!(split_command("  \n"), None);
}

#[test]
fn set_then_get() {
    let mut db = Vec::new();
    assert_eq!(set(&mut db, "lang".into(), "C++".into()), None);
    assert_eq!(
        set(&mut db, "lang".into(), "Rust".into()),
        Some("C++".into())
    );
    assert_eq!(db.len(), 1);
    assert_eq!(get(&db, "lang"), Some("Rust"));
    assert_eq!(get(&db, "nope"), None);
}

#[test]
fn a_result_can_outlive_the_key() {
    let mut db = Vec::new();
    set(&mut db, "k".into(), "v".into());
    let value = {
        let key = String::from("k");
        get(&db, &key)
    };
    assert_eq!(value, Some("v"));
}

#[test]
fn remove_gives_the_value_back() {
    let mut db = Vec::new();
    set(&mut db, "a".into(), "1".into());
    set(&mut db, "b".into(), "2".into());
    assert_eq!(remove(&mut db, "a"), Some("1".into()));
    assert_eq!(remove(&mut db, "a"), None);
    assert_eq!(get(&db, "b"), Some("2"));
}
