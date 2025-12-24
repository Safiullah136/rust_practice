#[macro_export]
macro_rules! mapmacro {
    ( $($key:expr => $value:expr),* ) => {{
        let mut map = ::std::collections::HashMap::new();
        $(map.insert($key, $value);)*
        map
    }};

    ( $($key:expr => $value:expr,)* ) => {{
        $crate::mapmacro![ $($key => $value),* ]
    }};
}

#[test]
fn empty_map() {
    let map: ::std::collections::HashMap<&str, u32> = mapmacro!();
    assert!(map.is_empty());
}

#[test]
fn single() {
    let map: ::std::collections::HashMap<&str, u32> = mapmacro!("Yellow" => 0);
    assert!(!map.is_empty());
    assert_eq!(map.len(), 1);
    assert_eq!(*map.get("Yellow").unwrap(), 0);
}

#[test]
fn double() {
    let map: ::std::collections::HashMap<&str, u32> = mapmacro!("Yellow" => 0, "Blue" => 1);
    assert!(!map.is_empty());
    assert_eq!(map.len(), 2);
    assert_eq!(*map.get("Yellow").unwrap(), 0);
    assert_eq!(*map.get("Blue").unwrap(), 1);
}

#[test]
fn trailing() {
    let map: ::std::collections::HashMap<&str, u32> = mapmacro! ("Yellow" => 0, "Blue" => 1, );
    assert!(!map.is_empty());
    assert_eq!(map.len(), 2);
    assert_eq!(*map.get("Yellow").unwrap(), 0);
    assert_eq!(*map.get("Blue").unwrap(), 1);
    
}