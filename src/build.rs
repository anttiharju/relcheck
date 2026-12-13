use std::{env, process::Command};

fn main() {
    let compiler = Command::new(env::var_os("RUSTC").unwrap()).arg("--version").output().unwrap();
    assert!(compiler.status.success());
    println!("cargo:rustc-env=COMPILER={}", String::from_utf8(compiler.stdout).unwrap().trim());

    println!("cargo:rerun-if-changed=src/build.rs");
    if std::path::Path::new(".git").exists() {
        println!("cargo:rerun-if-changed=.git/HEAD");
        println!("cargo:rerun-if-changed=.git/refs/heads");
        let git = Command::new("git").args(["log", "-1", "--format=%H %cI"]).output().unwrap();
        if git.status.success() {
            let info = String::from_utf8(git.stdout).unwrap();
            let (revision, date) = info.trim().split_once(' ').unwrap();
            println!("cargo:rustc-env=REVISION={}", &revision[..8]);
            println!("cargo:rustc-env=COMMIT_DATE={date}");
        }
    }
}
