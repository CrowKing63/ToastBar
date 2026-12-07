use toastbar::instance;

#[test]
fn mutex_name_is_deterministic() {
    let first = instance::mutex_name();
    let second = instance::mutex_name();
    assert!(first.is_some());
    assert_eq!(first, second);
}

#[test]
fn second_acquire_is_rejected() {
    let name = format!("Orbital-test-{}", std::process::id());
    assert!(instance::acquire_named(&name, false));
    assert!(!instance::acquire_named(&name, false));
}

#[test]
fn parent_acquire_locks_once() {
    assert!(instance::acquire(false));
    assert!(!instance::acquire(false));
}