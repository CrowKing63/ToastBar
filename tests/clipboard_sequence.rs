#[test]
fn clipboard_sequence_number_stable_without_changes() {
    let first = toastbar::clipboard::clipboard_sequence_number();
    let second = toastbar::clipboard::clipboard_sequence_number();
    assert_eq!(first, second);
}