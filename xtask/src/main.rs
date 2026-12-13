//! The gate for `xpui`.
//!
//! Everything CI checks, in one command, and **only what this repository has
//! to check**. There is no C++ here, so there is no C++ stage. There is the
//! genericity grep, which no other repository needs: this is the framework,
//! and it may not name a product, a device or a backend.
//!
//! ```text
//! ./build-and-test.sh          check everything
//! ./build-and-test.sh fix      format in place first
//! ```
//!
//! Each repository in the organisation has its own copy of this shape, holding
//! its own list. **This file is the part that is meant to differ**; the modules
//! under it are byte-identical, and `shared_files_agree` in `xpui-dev` hashes
//! all thirteen across the nine, so a fix to the fence scanner cannot land in one
//! repository and not the rest.
//!
//! A check written and never listed below is a dead function, which clippy
//! fails the build over.

mod agents;
mod cargo;
mod commands;
mod comments;
mod docs;
mod faults;
mod fences;
mod generic;
mod pages;
mod paths;
mod prose;
mod readme;
mod reference;
mod rustdoc;
mod tree;

use std::process::ExitCode;

/// Files under a `src/` may not exceed this. A ratchet, not a law of nature:
/// raising it is a decision to argue for in a commit message, never a way to
/// land a file.
const LINE_LIMIT: usize = 400;

/// Crates with no tests, and why. The reason prints on every run so it is
/// re-read rather than accumulated — and an exemption for a crate that has
/// since grown tests fails, rather than sitting there as a comment nobody
/// removes.
const UNTESTED: [(&str, &str); 0] = [];

/// Fence languages this repository's prose is written in.
///
/// The list exists so that ` ```rustt ` is an error rather than a shrug: an
/// unknown language silently compiles nothing, and a typo is the likeliest
/// way for a Rust block to stop being checked.
const KNOWN_LANGUAGES: [&str; 19] = [
    "text", "bash", "sh", "shell", "console", "cpp", "c", "toml", "yaml", "yml", "json", "ini",
    "diff", "ascii", "mermaid", "markdown", "md", "python", "cmake",
];

/// Documents whose ```rust is illustrative rather than compilable.
const NOT_COMPILED: [&str; 0] = [];

/// Pages that are not a repository's front door.
const NOT_A_FRONT_PAGE: [&str; 1] = ["docs/README.md"];

/// The root README's headings, in order.
const README_ORDER: &[&str] = &[
    "Which crate you want",
    "Using it",
    "Requirements",
    "Checking it",
    "Where it sits",
    "License",
];
const README_OPTIONAL: &[&str] = &["Which crate you want", "Requirements"];
const NESTED_ORDER: &[&str] = &[
    "Using it",
    "Requirements",
    "Checking it",
    "Where next",
    "License",
];
const NESTED_OPTIONAL: &[&str] = &["Requirements", "Where next"];

/// `AGENTS.md` exists and `CLAUDE.md` is a symlink to it.
const AGENTS_FILE: bool = true;

/// Every publishable crate denies `missing_docs`.
const DOCUMENTED: bool = true;

/// How long a comment may be. `None` is not adopted.
const COMMENT_CAPS: Option<comments::Caps> = Some(comments::Caps {
    doc: 15,
    header: 15,
    run: 10,
});
/// No comment is about the past.
const NARRATION_CHECKED: bool = true;
/// Which files the two comment checks read. `None` is every tracked source,
/// manifest and C++ file outside `tests/`.
const COMMENT_SCOPE: Option<&str> = None;

/// Where the reference pages are, and how far they mirror rustdoc. `None` is
/// not adopted.
const REFERENCE: Option<reference::Reference> = Some(reference::Reference {
    crates: &["xpui"],
    pages: "docs/reference/*.md",
    complete: true,
    exempt: &[],
});

/// Bare-metal targets this framework is linted for. `false` means "skip if
/// the target is absent, and say so".
const BARE_METAL: [(&str, bool); 2] = [
    ("riscv32imc-unknown-none-elf", true),
    ("thumbv6m-none-eabi", false),
];

/// What the bare-metal runs compile.
const LINT_CRATES: [&str; 2] = ["-p", "xpui"];

/// The features the host tests need: the fakes, the reports components make
/// for tests (`inspect`), and taps and swipes (`touch`).
const TEST_FEATURES: &str = "--features=testing,inspect,touch";

/// The test features without `touch`: what a build for a board with keys only
/// compiles, so a key path that leans on touch code fails here.
const KEYS_ONLY_FEATURES: &str = "--features=testing,inspect";

/// The test features with the engine open: what the examples that teach
/// writing a primitive compile against. Without it they compile to nothing.
const ENGINE_FEATURES: &str = "--features=testing,inspect,engine,touch";

fn main() -> ExitCode {
    // Every path in every check is relative to the repository root, so the
    // gate answers the same from anywhere it is invoked.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask/..");
    std::env::set_current_dir(root).expect("the repository root");

    // A typo is not a check: a gate that silently treats `fx` as `check`
    // reports a pass for a run nobody asked for.
    let fix = match std::env::args().nth(1).as_deref() {
        None | Some("check") => false,
        Some("fix") => true,
        Some(other) => {
            eprintln!("unknown argument `{other}`\nusage: ./build-and-test.sh [check|fix]");
            return ExitCode::from(2);
        }
    };
    let mut failed = 0;

    let mut gate: Vec<(&str, Box<dyn Fn() -> Result<String, String>>)> = vec![
        (
            "format",
            Box::new(move || {
                if fix {
                    cargo::cargo(&["fmt", "--all"])
                } else {
                    cargo::cargo(&["fmt", "--all", "--check"])
                }
            }),
        ),
        (
            "the framework names no product",
            Box::new(generic::framework_is_generic),
        ),
        ("file sizes", Box::new(|| tree::file_sizes(LINE_LIMIT))),
        (
            "crates are tested",
            Box::new(|| tree::crates_are_tested(&UNTESTED)),
        ),
        ("READMEs warn", Box::new(tree::readmes_warn)),
        (
            "prose is compiled",
            Box::new(|| prose::is_compiled(&NOT_COMPILED, &KNOWN_LANGUAGES)),
        ),
        ("documented paths resolve", Box::new(docs::doc_paths)),
        (
            "rustdoc links resolve",
            Box::new(|| cargo::rustdoc(&["--workspace", TEST_FEATURES])),
        ),
        (
            "the reference mirrors rustdoc",
            Box::new(|| reference::mirrors_rustdoc(REFERENCE.as_ref())),
        ),
        (
            "documented commands resolve",
            Box::new(|| commands::resolve(&cargo::packages(), &[])),
        ),
        ("lint", Box::new(lint)),
        (
            "tests",
            Box::new(|| cargo::cargo(&["test", "--workspace", TEST_FEATURES])),
        ),
        (
            "tests, touch left out",
            Box::new(|| {
                cargo::cargo(&["test", "--lib", "--tests", KEYS_ONLY_FEATURES])?;
                // The doctests too: an example that swipes runs only with `touch`.
                cargo::cargo(&["test", "--doc", KEYS_ONLY_FEATURES])
            }),
        ),
        (
            "doctests",
            Box::new(|| cargo::cargo(&["test", "--workspace", TEST_FEATURES, "--doc"])),
        ),
        (
            "doctests, the engine open",
            Box::new(|| cargo::cargo(&["test", "--workspace", ENGINE_FEATURES, "--doc"])),
        ),
        (
            "README sections",
            Box::new(|| {
                readme::readme_sections(
                    README_ORDER,
                    README_OPTIONAL,
                    NESTED_ORDER,
                    NESTED_OPTIONAL,
                    &NOT_A_FRONT_PAGE,
                )
            }),
        ),
        (
            "AGENTS.md",
            Box::new(|| agents::agents_file_exists(AGENTS_FILE)),
        ),
        (
            "published crates deny missing_docs",
            Box::new(|| tree::published_crates_deny_missing_docs(DOCUMENTED)),
        ),
        (
            "comment blocks",
            Box::new(|| comments::comment_blocks(COMMENT_CAPS, COMMENT_SCOPE)),
        ),
        (
            "comment narration",
            Box::new(|| comments::comment_narration(NARRATION_CHECKED, COMMENT_SCOPE)),
        ),
    ];

    // Last, after every insert and extend, owning the names: a closure in
    // the vector cannot borrow the vector.
    let names: Vec<String> = gate.iter().map(|(n, _)| n.to_string()).collect();
    gate.push((
        "the gate is documented",
        Box::new(move || agents::agents_documents_the_gate(&names)),
    ));

    for (name, check) in gate.drain(..) {
        println!("\n==> {name}");
        match check() {
            Ok(note) if note.is_empty() => println!("    ok"),
            Ok(note) => println!("    {}", note.replace('\n', "\n    ")),
            Err(why) => {
                println!("{why}");
                eprintln!("FAILED: {name}");
                failed += 1;
            }
        }
    }

    if failed == 0 {
        println!("\nChecks passed.");
        ExitCode::SUCCESS
    } else {
        eprintln!("\n{failed} check(s) failed.");
        ExitCode::FAILURE
    }
}

/// Clippy, on the host and on both bare-metal targets.
fn lint() -> Result<String, String> {
    cargo::cargo(&[
        "clippy",
        "--workspace",
        "--all-targets",
        TEST_FEATURES,
        "--",
        "-D",
        "warnings",
    ])?;
    let mut notes = vec!["host".to_string()];
    bare_metal(&mut notes)?;
    Ok(notes.join(", "))
}

/// Clippy on each bare-metal target, with warnings as errors.
///
/// The host build never parses code behind `cfg(target_os = "none")` — no
/// allocator, no panic handler — so these are the only gates that reach it
/// before a firmware build does. Neither target has atomic compare-and-swap:
/// load and store only, never `swap`, `fetch_or` or `compare_exchange`. The
/// second is a second architecture rather than a stricter one.
fn bare_metal(notes: &mut Vec<String>) -> Result<(), String> {
    {
        for (triple, required) in BARE_METAL {
            {
                if !cargo::target_installed(triple) {
                    {
                        if required {
                            {
                                return Err(format!(
                                    "{triple} is not installed, and it is the only gate that reaches\n\
                     this repository's no_std paths. `rustup target add {triple}`"
                                ));
                            }
                        }
                        notes.push(format!("{triple} SKIPPED — rustup target add {triple}"));
                        continue;
                    }
                }
                let mut arguments = vec!["clippy", "--release"];
                arguments.extend_from_slice(&LINT_CRATES);
                arguments.extend_from_slice(&["--target", triple, "--", "-D", "warnings"]);
                cargo::cargo(&arguments)?;
                notes.push(triple.to_string());
                // The linked host is compiled only under its cfg, which a
                // firmware sets and nothing here does: lint it the same way,
                // in its own target directory so the two builds do not keep
                // invalidating each other.
                let mut linked = vec!["clippy", "--release", "--target-dir", "target/static-host"];
                linked.extend_from_slice(&LINT_CRATES);
                linked.extend_from_slice(&["--target", triple, "--", "-D", "warnings"]);
                cargo::cargo_with_rustflags("--cfg xpui_static_host", &linked)?;
                notes.push(format!("{triple} with xpui_static_host"));
            }
        }
        Ok(())
    }
}
