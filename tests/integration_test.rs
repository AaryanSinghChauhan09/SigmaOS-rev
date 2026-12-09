// SPDX-License-Identifier: GPL-3.0-or-later
//! Integration tests for rev.

use sigmaos_rev::run;

#[test]
fn reverses_each_line() {
    // Arrange
    let input = b"hello\nworld\n";

    // Act
    let out = run(input, b'\n' as u32, true);

    // Assert
    assert_eq!(out, b"olleh\ndlrow\n");
}

#[test]
fn preserves_missing_trailing_newline() {
    // Arrange
    let input = b"ab";

    // Act
    let out = run(input, b'\n' as u32, true);

    // Assert — no newline is added
    assert_eq!(out, b"ba");
}

#[test]
fn zero_mode_splits_on_nul() {
    // Arrange
    let input = b"a\x00bc\x00";

    // Act
    let out = run(input, 0, true);

    // Assert — NUL stays at record end
    assert_eq!(out, b"a\x00cb\x00");
}

#[test]
fn wide_characters_reverse_as_units() {
    // Arrange — 'é' is one character (two UTF-8 bytes)
    let input = "héllo\n".as_bytes();

    // Act
    let out = run(input, b'\n' as u32, true);

    // Assert
    assert_eq!(out, "olléh\n".as_bytes());
}

#[test]
fn empty_input_produces_empty_output() {
    // Arrange
    let input = b"";

    // Act
    let out = run(input, b'\n' as u32, true);

    // Assert
    assert!(out.is_empty());
}

#[test]
fn consecutive_separators_are_preserved() {
    // Arrange
    let input = b"a\n\nb\n";

    // Act
    let out = run(input, b'\n' as u32, true);

    // Assert
    assert_eq!(out, b"a\n\nb\n");
}
