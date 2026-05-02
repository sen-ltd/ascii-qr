use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn no_input_errors_with_exit_2() {
    Command::cargo_bin("ascii-qr").unwrap()
        .write_stdin("")
        .assert()
        .failure()
        .code(2)
        .stderr(predicate::str::contains("nothing to encode"));
}

#[test]
fn positional_arg_renders_blocks() {
    let assert = Command::cargo_bin("ascii-qr").unwrap()
        .args(["hello"])
        .assert()
        .success();
    let out = String::from_utf8(assert.get_output().stdout.clone()).unwrap();
    // The output should contain at least one block character
    assert!(out.chars().any(|c| matches!(c, '\u{2580}' | '\u{2584}' | '\u{2588}')),
        "expected block char in output, got: {:?}", &out[..out.len().min(80)]);
}

#[test]
fn stdin_input_works() {
    let assert = Command::cargo_bin("ascii-qr").unwrap()
        .write_stdin("from stdin\n")
        .assert()
        .success();
    let out = String::from_utf8(assert.get_output().stdout.clone()).unwrap();
    assert!(out.contains('\u{2580}') || out.contains('\u{2584}') || out.contains('\u{2588}'));
}

#[test]
fn invalid_ec_level_is_exit_2() {
    Command::cargo_bin("ascii-qr").unwrap()
        .args(["--ec", "z", "hi"])
        .assert()
        .failure()
        .code(2)
        .stderr(predicate::str::contains("invalid --ec"));
}

#[test]
fn ec_high_makes_a_larger_qr_than_ec_low_for_same_input() {
    let lo = Command::cargo_bin("ascii-qr").unwrap()
        .args(["--ec", "l", "https://sen.ltd/portfolio/"])
        .assert().success();
    let hi = Command::cargo_bin("ascii-qr").unwrap()
        .args(["--ec", "h", "https://sen.ltd/portfolio/"])
        .assert().success();
    let lo_lines = String::from_utf8(lo.get_output().stdout.clone()).unwrap()
        .lines().count();
    let hi_lines = String::from_utf8(hi.get_output().stdout.clone()).unwrap()
        .lines().count();
    assert!(hi_lines >= lo_lines,
        "high EC ({} lines) should not be smaller than low EC ({} lines)",
        hi_lines, lo_lines);
}

#[test]
fn invert_flag_swaps_block_population() {
    // Same input, with and without --invert. Counts of ▀ and ▄ should flip.
    let normal = Command::cargo_bin("ascii-qr").unwrap()
        .args(["sen.ltd"])
        .assert().success();
    let inv = Command::cargo_bin("ascii-qr").unwrap()
        .args(["--invert", "sen.ltd"])
        .assert().success();
    let n = String::from_utf8(normal.get_output().stdout.clone()).unwrap();
    let i = String::from_utf8(inv.get_output().stdout.clone()).unwrap();
    let count = |s: &str, c: char| s.chars().filter(|x| *x == c).count();
    let space_n  = count(&n, ' ');
    let space_i  = count(&i, ' ');
    let block_n  = count(&n, '\u{2588}');
    let block_i  = count(&i, '\u{2588}');
    assert_ne!(space_n, space_i, "inverted output should have different space count");
    assert_ne!(block_n, block_i, "inverted output should have different █ count");
}

#[test]
fn border_changes_rendered_size() {
    let small = Command::cargo_bin("ascii-qr").unwrap()
        .args(["--border", "0", "x"])
        .assert().success();
    let large = Command::cargo_bin("ascii-qr").unwrap()
        .args(["--border", "6", "x"])
        .assert().success();
    let s_lines = String::from_utf8(small.get_output().stdout.clone()).unwrap().lines().count();
    let l_lines = String::from_utf8(large.get_output().stdout.clone()).unwrap().lines().count();
    assert!(l_lines > s_lines, "larger border should yield more lines: {} vs {}", l_lines, s_lines);
}
