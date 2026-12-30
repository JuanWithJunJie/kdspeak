use std::{path::PathBuf, process::Command, sync::OnceLock};

fn say_bin() -> PathBuf {
    static BIN: OnceLock<PathBuf> = OnceLock::new();
    BIN.get_or_init(|| {
        let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        path.push("target");
        path.push(if cfg!(debug_assertions) {
            "debug"
        } else {
            "release"
        });
        path.push("examples");
        path.push(format!("say{}", std::env::consts::EXE_SUFFIX));
        assert!(
            path.exists(),
            "build the example first: cargo build --example say{}",
            if cfg!(debug_assertions) {
                ""
            } else {
                " --release"
            }
        );
        path
    })
    .clone()
}

fn say() -> Command {
    Command::new(say_bin())
}

#[test]
fn help_lists_flags() {
    let out = say().arg("--help").output().expect("run say --help");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("--speed"));
    assert!(stdout.contains("--expressiveness"));
    assert!(stdout.contains("--help"));
    assert!(stdout.contains("stdout"));
}

#[test]
fn missing_arguments_print_usage() {
    let out = say().output().expect("run say");
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("usage: say"));
}

#[test]
fn unknown_flag_is_rejected() {
    let out = say()
        .args(["--loud", "a", "b", "c", "d"])
        .output()
        .expect("run say");
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("unknown option --loud"));
}

#[test]
fn help_mentions_stdin() {
    let out = say().arg("--help").output().expect("run say --help");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("stdin"));
}
