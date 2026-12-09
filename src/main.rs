// SPDX-License-Identifier: GPL-3.0-or-later
//! rev — thin CLI entry point.
//!
//! The library lives in `src/lib.rs`; this binary wires argv parsing,
//! locale detection and file/stdin input.

#![forbid(unsafe_code)]

use sigmaos_rev::run;
use std::env;
use std::fs;
use std::io::{self, Read, Write};

const USAGE: &str = "Usage: rev [options] [file ...]\n\nReverse lines characterwise.\n\nOptions:\n -h, --help     display this help\n -V, --version  display version\n\nFor more details see rev(1).\n";

const VERSION: &str = "rev from util-linux 2.39.3\n";

/// Detect a UTF-8 locale the way libc `setlocale` would.
fn is_utf8_locale() -> bool {
    if let Ok(out) = std::process::Command::new("locale").arg("charmap").output() {
        if out.status.success() {
            let s = String::from_utf8_lossy(&out.stdout).to_ascii_lowercase();
            return s.contains("utf-8") || s.contains("utf8");
        }
    }
    for var in ["LC_ALL", "LC_CTYPE", "LANG"] {
        if let Ok(v) = env::var(var) {
            if !v.is_empty() {
                let l = v.to_ascii_lowercase();
                return l.contains("utf-8") || l.contains("utf8");
            }
        }
    }
    false
}

/// `strerror(3)` text for an `io::Error`, without Rust's "(os error N)".
fn io_errmsg(e: &io::Error) -> String {
    let s = e.to_string();
    if let Some(idx) = s.rfind(" (os error ") {
        s[..idx].to_string()
    } else {
        s
    }
}

fn opt_error(msg: &str) -> ! {
    eprintln!("{}", msg);
    eprintln!("Try 'rev --help' for more information.");
    std::process::exit(1);
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut zero = false;
    let mut files: Vec<String> = Vec::new();
    let mut options_done = false;
    for a in &args {
        if options_done || !a.starts_with('-') || a == "-" {
            files.push(a.clone());
        } else if a == "--" {
            options_done = true;
        } else if let Some(long) = a.strip_prefix("--") {
            match long {
                "zero" => zero = true,
                "help" => {
                    print!("{}", USAGE);
                    return;
                }
                "version" => {
                    print!("{}", VERSION);
                    return;
                }
                _ => opt_error(&format!("rev: unrecognized option '--{}'", long)),
            }
        } else {
            for c in a[1..].chars() {
                match c {
                    '0' => zero = true,
                    'V' => {
                        print!("{}", VERSION);
                        return;
                    }
                    'h' => {
                        print!("{}", USAGE);
                        return;
                    }
                    _ => opt_error(&format!("rev: invalid option -- '{}'", c)),
                }
            }
        }
    }

    let utf8 = is_utf8_locale();
    let sep = if zero { 0 } else { b'\n' as u32 };
    let mut rval = 0;
    let stdout = io::stdout();
    let mut out = stdout.lock();

    if files.is_empty() {
        let mut data = Vec::new();
        if let Err(e) = io::stdin().read_to_end(&mut data) {
            eprintln!("rev: {}", io_errmsg(&e));
            std::process::exit(1);
        }
        let buf = run(&data, sep, utf8);
        let _ = out.write_all(&buf);
        return;
    }

    for f in &files {
        match fs::read(f) {
            Ok(data) => {
                let buf = run(&data, sep, utf8);
                let _ = out.write_all(&buf);
            }
            Err(e) => {
                eprintln!("rev: cannot open {}: {}", f, io_errmsg(&e));
                rval = 1;
            }
        }
    }
    std::process::exit(rval);
}
