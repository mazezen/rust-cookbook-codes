use std::cell::LazyCell;
use std::cell::OnceCell;
use std::collections::HashMap;
use std::println;
use std::sync::LazyLock;

static PRIVILEGES: LazyLock<HashMap<&'static str, Vec<&'static str>>> = LazyLock::new(|| {
    let mut map = HashMap::new();
    map.insert("James", vec!["user", "admin"]);
    map.insert("Jim", vec!["user"]);
    map
});

fn show_access(name: &str) {
    let access = PRIVILEGES.get(name);
    println!("{}: {:?}", name, access);
}

fn cell() {
    let cell = OnceCell::new();
    assert!(cell.get().is_none());

    let value: &String = cell.get_or_init(|| "Hello, World!".to_string());
    assert_eq!(value, "Hello, World!");
    assert!(cell.get().is_some());
}

fn lazyCell() {
    let user_id = 42;

    // The closure is not executed yet.
    let permissions = LazyCell::new(|| {
        println!(
            "--- Fetching permissions from database for ID {} ---",
            user_id
        );
        // Simulate an expensive operation
        vec!["read".to_string(), "write".to_string()]
    });

    println!("User {} session started.", user_id);

    // The initialization happens only when we dereference permissions for the first time.
    if true {
        // Imagine a conditional check here
        println!("Permissions: {:?}", *permissions);
    }
}

fn main() {
    let access = PRIVILEGES.get("James");
    println!("James: {:?}", access);

    show_access("Jim");

    cell();

    lazyCell();
}
