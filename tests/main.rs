use assert_cmd::{Command, cargo::cargo_bin_cmd};
use std::{fs, path::Path};

#[test]
fn version_includes_commit_time() {
    let expected = concat!("relcheck ", env!("CARGO_PKG_VERSION"), " built on ", env!("BUILD_TIME"), "\n");
    for flag in ["version", "-v", "-V", "--version"] {
        relcheck().arg(flag).assert().success().stdout(expected).stderr("");
    }
}

fn relcheck() -> Command {
    let mut cmd = cargo_bin_cmd!("relcheck");
    for key in ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE"] {
        cmd.env_remove(key);
    }
    cmd
}

#[test]
fn all_selects_only_tracked_markdown_in_the_current_directory() {
    let repo = tempfile::tempdir().unwrap();
    let examples = repo.path().join("docs/examples");
    fs::create_dir_all(&examples).unwrap();
    for file in [
        "README.md",
        "comment-trick-explained.md",
        "relcheck.png",
        "examples/valid-use.md",
        "examples/🗒️.md",
        "examples/issues caught.markdown",
    ] {
        fs::copy(Path::new("docs").join(file), repo.path().join("docs").join(file)).unwrap();
    }
    for args in [["init", "-q"], ["add", "docs"]] {
        Command::new("git")
            .current_dir(repo.path())
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .env_remove("GIT_INDEX_FILE")
            .args(args)
            .assert()
            .success();
    }
    fs::write(examples.join("untracked.md"), "[bad](./missing)").unwrap();
    relcheck()
        .current_dir(examples)
        .args(["all", "--verbose", "--color=always"])
        .assert()
        .success()
        .stdout(include_str!("want/valid-use"))
        .stderr("");
}

#[test]
fn explicit_file_reports_the_original_diagnostics() {
    relcheck()
        .args(["-C", "docs/examples", "--verbose", "--color=always", "issues caught.markdown"])
        .assert()
        .code(5)
        .stdout(include_str!("want/issues caught"))
        .stderr("");
}

#[test]
fn mixed_links_and_byte_columns() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("a b"), "first\nlast").unwrap();
    fs::write(dir.path().join("input"), "é[x](./a+b#L2) [y](./a%20b#L3)\n[z](./bad%xx)").unwrap();
    relcheck()
        .current_dir(dir.path())
        .args(["--verbose", "input"])
        .assert()
        .code(5)
        .stdout(concat!(
            "input:1:21: broken relative link (line number out of range):\n",
            "é[x](./a+b#L2) [y](./a%20b#L3)\n",
            "                    ^\n",
            "Error: Could not process file input: invalid URL escape \"%xx\"\n",
            "input: also has 1 valid relative link\n"
        ));
}

#[test]
fn only_dot_prefixed_links_outside_comments_fences_and_headings_count() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(
        dir.path().join("input.md"),
        "\
# [Title](./missing)
[plain](missing) [local](#missing) [root](/missing)
<!-- [hidden](./missing) -->
<!--
[hidden](./missing)
-->
```md
[hidden](./missing)
```
[visible](./input.md#title)
",
    )
    .unwrap();
    relcheck()
        .current_dir(dir.path())
        .args(["input.md", "--verbose"])
        .assert()
        .success()
        .stdout("✓ input.md: 1 valid relative link\n✓ All relative links are valid!\n");
}

#[test]
fn command_precedence_and_exit_codes() {
    relcheck().args(["all", "-C"]).assert().code(3);
    relcheck()
        .args(["--directory", "missing", "version"])
        .assert()
        .code(4)
        .stdout("Error: Unable to change directory.\n");
    relcheck()
        .args(["version", "--help"])
        .assert()
        .code(5)
        .stdout("Error: File not found: --help\n");
    relcheck().args(["missing", "-v"]).assert().success();
}
