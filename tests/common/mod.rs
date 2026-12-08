//! Shared harness for the golden-file tests.
//!
//! Every test runs the real `ncli` binary inside a throwaway NestJS project and
//! compares the files it wrote with a checked-in tree under `tests/golden/`.
//! Comparison is byte-for-byte.
//!
//! To accept new output, run `UPDATE_GOLDEN=1 cargo test` and review the diff
//! under `tests/golden/` like any other code change.

#![allow(dead_code)]

use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
};

use tempfile::TempDir;

pub const NEST_CORE: &str = "@lumivyatechnology/nest-core";

/// What kind of NestJS project the fixture pretends to be.
#[derive(Clone, Copy)]
pub enum Kind {
    /// Local `src/common`, `src/user`, `src/business`; no nest-core dependency.
    Legacy,
    /// `@lumivyatechnology/nest-core` listed in `dependencies`.
    Package,
}

pub struct Project {
    root: TempDir,
    // Holds a no-op `npm` so the post-command format/lint hooks don't touch
    // the network or need node installed.
    shim: TempDir,
}

impl Project {
    pub fn new(kind: Kind) -> Self {
        let root = TempDir::new().unwrap();
        let p = root.path();
        fs::create_dir_all(p.join("src")).unwrap();
        fs::write(p.join("nest-cli.json"), "{}\n").unwrap();
        fs::write(p.join("src/main.ts"), "// entry\n").unwrap();

        let deps = match kind {
            Kind::Legacy => r#"{ "@nestjs/common": "^11.0.0" }"#.to_string(),
            Kind::Package => {
                format!(r#"{{ "@nestjs/common": "^11.0.0", "{NEST_CORE}": "^0.1.1" }}"#)
            }
        };
        fs::write(
            p.join("package.json"),
            format!("{{ \"name\": \"fixture\", \"dependencies\": {deps} }}\n"),
        )
        .unwrap();

        let shim = TempDir::new().unwrap();
        let npm = shim.path().join("npm");
        fs::write(&npm, "#!/bin/sh\nexit 0\n").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&npm, fs::Permissions::from_mode(0o755)).unwrap();
        }

        Self { root, shim }
    }

    pub fn path(&self) -> &Path {
        self.root.path()
    }

    pub fn write(&self, rel: &str, contents: &str) -> &Self {
        let target = self.path().join(rel);
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::write(target, contents).unwrap();
        self
    }

    /// Copy every file under `from` into the project root, keeping layout.
    pub fn copy_tree(&self, from: &Path) -> &Self {
        for (rel, bytes) in read_tree(from) {
            let target = self.path().join(rel);
            fs::create_dir_all(target.parent().unwrap()).unwrap();
            fs::write(target, bytes).unwrap();
        }
        self
    }

    /// Run `ncli <args>` in the project, feeding `stdin` to the prompts.
    pub fn run(&self, args: &[&str], stdin: &str) -> Output {
        let path = format!(
            "{}:{}",
            self.shim.path().display(),
            std::env::var("PATH").unwrap_or_default()
        );
        let mut child = Command::new(env!("CARGO_BIN_EXE_ncli"))
            .args(args)
            .current_dir(self.path())
            .env("PATH", path)
            .env("NO_COLOR", "1")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("failed to spawn ncli");
        // ncli may exit before reading its prompts (e.g. on a config
        // error); a closed pipe here is expected, not a test failure.
        let written = child.stdin.take().unwrap().write_all(stdin.as_bytes());
        if let Err(e) = written {
            assert_eq!(e.kind(), std::io::ErrorKind::BrokenPipe, "writing stdin: {e}");
        }
        child.wait_with_output().unwrap()
    }

    /// Like [`run`], but panics with the captured output if ncli failed.
    pub fn run_ok(&self, args: &[&str], stdin: &str) -> Output {
        let out = self.run(args, stdin);
        assert!(
            out.status.success(),
            "ncli {args:?} failed ({})\n--- stdout\n{}\n--- stderr\n{}",
            out.status,
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr),
        );
        out
    }

    /// Every file under `src/`, except the seeded `main.ts`.
    pub fn src_files(&self) -> Tree {
        read_tree(&self.path().join("src"))
            .into_iter()
            .filter(|(p, _)| p != Path::new("main.ts"))
            .map(|(p, b)| (Path::new("src").join(p), b))
            .collect()
    }
}

/// All files under `dir`, keyed by path relative to `dir`.
pub fn read_tree(dir: &Path) -> Tree {
    let mut out = BTreeMap::new();
    if !dir.exists() {
        return out;
    }
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for entry in fs::read_dir(&d).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else if path.file_name().is_some_and(|n| n != ".DS_Store") {
                let rel = path.strip_prefix(dir).unwrap().to_path_buf();
                out.insert(rel, fs::read(&path).unwrap());
            }
        }
    }
    out
}

pub fn manifest_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

pub type Tree = BTreeMap<PathBuf, Vec<u8>>;

/// Compare `actual` with the golden tree `tests/golden/<name>/`, byte for byte.
/// With `UPDATE_GOLDEN=1`, rewrite the golden tree instead.
pub fn assert_golden(name: &str, actual: &Tree) {
    let dir = manifest_dir().join("tests/golden").join(name);
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        write_tree(&dir, actual);
    } else {
        compare_trees(name, &read_tree(&dir), actual);
    }
}

/// Replace everything under `dir` with `files`.
fn write_tree(dir: &Path, files: &Tree) {
    if dir.exists() {
        fs::remove_dir_all(dir).unwrap();
    }
    for (rel, bytes) in files {
        let target = dir.join(rel);
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::write(target, bytes).unwrap();
    }
}

fn compare_trees(name: &str, expected: &Tree, actual: &Tree) {
    assert!(
        !expected.is_empty(),
        "no golden files for `{name}`; run with UPDATE_GOLDEN=1 to create them"
    );
    assert_eq!(
        actual.keys().collect::<Vec<_>>(),
        expected.keys().collect::<Vec<_>>(),
        "golden `{name}`: generated file set differs"
    );
    for (rel, want) in expected {
        assert!(
            &actual[rel] == want,
            "golden `{name}`: {} differs\n--- expected\n{}\n--- actual\n{}",
            rel.display(),
            String::from_utf8_lossy(want),
            String::from_utf8_lossy(&actual[rel]),
        );
    }
}
