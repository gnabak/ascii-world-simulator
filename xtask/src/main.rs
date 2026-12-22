//! Developer commands. Run with `cargo xtask <command>`.
//!
//! * `lock` — regenerate `contracts.lock` after adding contracts or tests.
//! * `lock --check` — fail if `contracts.lock` is out of date (CI runs this).
//! * `lock-guard <base>` — fail if any line of `contracts.lock` at git ref
//!   `<base>` is gone: a contract or protected file was changed or removed.
//!   Additions (new contracts, new test files) pass.
//! * `bless` — regenerate golden frames.
//! * `verify` — everything CI's `verify` job runs, locally.

use quote::ToTokens;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use syn::visit::Visit;

const LOCK: &str = "contracts.lock";

/// The workspace this binary was built from; `main` makes sure that it is also
/// the one it is run in.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("xtask lives in the workspace").to_path_buf()
}

/// Fails unless cargo runs this binary (`here` is the `CARGO_MANIFEST_DIR` it
/// sets) from the checkout it was `built` in, and that checkout's `target` is
/// its own. Builds shared with another checkout, or copied from one, carry the
/// other's paths and tests, so one could silently check the other.
fn same_checkout(here: Option<&Path>, built: &Path) -> Result<(), String> {
    let Some(here) = here else { return Err("run it as `cargo xtask <command>`".into()) };
    let real = |p: &Path| p.canonicalize().unwrap_or_else(|_| p.to_path_buf());
    if real(here) != real(built) {
        return Err(format!(
            "this binary was built for {}, not {}. Give each checkout its own target directory. If this one was \
             copied or moved, delete its `target` directory, and its custom target or build directory if you set one.",
            built.display(),
            here.display()
        ));
    }
    let root = real(here.parent().unwrap_or(here));
    let target = real(&root.join("target"));
    if !target.starts_with(&root) {
        return Err(format!(
            "`target` leads out of this checkout, to {}. Make it a plain directory.",
            target.display()
        ));
    }
    Ok(())
}

/// Files under `dir`, sorted, skipping directories whose name is in `skip`.
fn files_under(dir: &Path, skip: &[&str], out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    let mut entries: Vec<_> = entries.flatten().map(|e| e.path()).collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            if p.file_name().is_some_and(|n| skip.iter().any(|s| n == *s)) {
                continue;
            }
            files_under(&p, skip, out);
        } else {
            out.push(p);
        }
    }
}

fn rel(p: &Path, root: &Path) -> String {
    p.strip_prefix(root).unwrap_or(p).to_string_lossy().replace('\\', "/")
}

fn squash(tokens: &proc_macro2::TokenStream) -> String {
    tokens.to_string().split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Collects `#[requires]`/`#[ensures]` on functions and the bodies of
/// `impl Invariant for T`.
struct Contracts<'a> {
    file: &'a str,
    owner: Vec<String>,
    lines: Vec<String>,
}

impl Contracts<'_> {
    fn record(&mut self, name: &str, attrs: &[syn::Attribute]) {
        for a in attrs {
            let kind = a.path().segments.last().map(|s| s.ident.to_string()).unwrap_or_default();
            if kind == "requires" || kind == "ensures" {
                let cond = match &a.meta {
                    syn::Meta::List(l) => squash(&l.tokens),
                    other => squash(&other.to_token_stream()),
                };
                let path =
                    if self.owner.is_empty() { name.to_string() } else { format!("{}::{name}", self.owner.join("::")) };
                self.lines.push(format!("{} :: {path} :: {kind} :: {cond}", self.file));
            }
        }
    }
}

impl<'ast> Visit<'ast> for Contracts<'_> {
    fn visit_item_fn(&mut self, f: &'ast syn::ItemFn) {
        self.record(&f.sig.ident.to_string(), &f.attrs);
        syn::visit::visit_item_fn(self, f);
    }

    fn visit_item_impl(&mut self, i: &'ast syn::ItemImpl) {
        let ty = squash(&i.self_ty.to_token_stream());
        if let Some((_, tr, _)) = &i.trait_
            && tr.segments.last().is_some_and(|s| s.ident == "Invariant")
        {
            for item in &i.items {
                if let syn::ImplItem::Fn(f) = item {
                    self.lines.push(format!(
                        "{} :: {ty}::invariant :: body :: {}",
                        self.file,
                        squash(&f.block.to_token_stream())
                    ));
                }
            }
        }
        self.owner.push(ty);
        syn::visit::visit_item_impl(self, i);
        self.owner.pop();
    }

    fn visit_impl_item_fn(&mut self, f: &'ast syn::ImplItemFn) {
        self.record(&f.sig.ident.to_string(), &f.attrs);
        syn::visit::visit_impl_item_fn(self, f);
    }

    fn visit_item_trait(&mut self, t: &'ast syn::ItemTrait) {
        self.owner.push(t.ident.to_string());
        syn::visit::visit_item_trait(self, t);
        self.owner.pop();
    }

    fn visit_trait_item_fn(&mut self, f: &'ast syn::TraitItemFn) {
        self.record(&f.sig.ident.to_string(), &f.attrs);
        syn::visit::visit_trait_item_fn(self, f);
    }
}

/// Lock lines for the contracts in one source file.
fn contracts_in(file: &str, src: &str) -> Result<Vec<String>, String> {
    let ast = syn::parse_file(src).map_err(|e| format!("{file}: {e}"))?;
    let mut v = Contracts { file, owner: vec![], lines: vec![] };
    v.visit_file(&ast);
    Ok(v.lines)
}

/// Files whose every byte is protected: the specs agents work against.
fn is_protected(rel: &str) -> bool {
    (rel.starts_with("crates/") && rel.contains("/tests/") && rel.ends_with(".rs"))
        || rel.ends_with("/checks.rs")
        || rel == "crates/ascii-experiments/src/check.rs"
        || rel == "crates/ascii-contracts/src/lib.rs"
        || rel.starts_with("spec/")
}

fn crlf_to_lf(b: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(b.len());
    for (i, &c) in b.iter().enumerate() {
        if !(c == b'\r' && b.get(i + 1) == Some(&b'\n')) {
            out.push(c);
        }
    }
    out
}

/// Files under spec/ that git tracks or would track (respects .gitignore).
fn spec_files(root: &Path) -> Result<Vec<PathBuf>, String> {
    let out = Command::new("git")
        .args(["ls-files", "-z", "--cached", "--others", "--exclude-standard", "--", "spec"])
        .current_dir(root)
        .output()
        .map_err(|e| format!("git ls-files: {e}"))?;
    if !out.status.success() {
        return Err(format!("git ls-files failed: {}", String::from_utf8_lossy(&out.stderr)));
    }
    let mut files: Vec<PathBuf> = out
        .stdout
        .split(|b| *b == 0)
        .filter(|p| !p.is_empty())
        .map(|p| root.join(String::from_utf8_lossy(p).as_ref()))
        .filter(|p| p.is_file())
        .collect();
    files.sort();
    files.dedup();
    Ok(files)
}

fn generate() -> Result<String, String> {
    generate_at(&root())
}

fn generate_at(root: &Path) -> Result<String, String> {
    let mut files = Vec::new();
    files_under(&root.join("crates"), &["target", "golden"], &mut files);
    files.retain(|p| p.extension().is_some_and(|e| e == "rs"));
    // All of spec/ is protected, minus what .gitignore excludes (TLC's
    // `states/` and `*.old` output).
    files.extend(spec_files(root)?);

    let mut contracts = Vec::new();
    let mut hashes = Vec::new();
    for f in &files {
        let r = rel(f, root);
        let bytes = std::fs::read(f).map_err(|e| format!("{r}: {e}"))?;
        if f.extension().is_some_and(|e| e == "rs") && r.contains("/src/") {
            let text = String::from_utf8(bytes.clone()).map_err(|e| format!("{r}: {e}"))?;
            contracts.extend(contracts_in(&r, &text)?);
        }
        if is_protected(&r) {
            let digest = Sha256::digest(crlf_to_lf(&bytes));
            hashes.push(format!("{} {r}", digest.iter().map(|b| format!("{b:02x}")).collect::<String>()));
        }
    }
    let mut out = String::from(
        "# contracts.lock: generated by `cargo xtask lock`. Do not edit by hand.\n\
         # Changing this file requires the code owner's review (see .github/CODEOWNERS).\n\
         # Agents: if your change needs a different contract or test, stop and ask.\n\n## contracts\n",
    );
    for l in contracts {
        out.push_str(&l);
        out.push('\n');
    }
    out.push_str("\n## protected files (sha256)\n");
    for h in hashes {
        out.push_str(&h);
        out.push('\n');
    }
    Ok(out)
}

fn lock(check: bool) -> ExitCode {
    let fresh = match generate() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("xtask lock: {e}");
            return ExitCode::FAILURE;
        }
    };
    let path = root().join(LOCK);
    if check {
        let current = std::fs::read_to_string(&path).unwrap_or_default();
        if current == fresh {
            println!("contracts.lock is up to date");
            return ExitCode::SUCCESS;
        }
        eprintln!("contracts.lock is out of date. A contract, protected test, check or spec changed:\n");
        let old: std::collections::BTreeSet<&str> = current.lines().collect();
        let new: std::collections::BTreeSet<&str> = fresh.lines().collect();
        for l in old.difference(&new) {
            eprintln!("- {l}");
        }
        for l in new.difference(&old) {
            eprintln!("+ {l}");
        }
        eprintln!(
            "\nRun `cargo xtask lock` and commit it. Changing an existing line also needs the owner's `spec-change-approved` label."
        );
        return ExitCode::FAILURE;
    }
    if let Err(e) = std::fs::write(&path, fresh) {
        eprintln!("xtask lock: {e}");
        return ExitCode::FAILURE;
    }
    println!("wrote {LOCK}");
    ExitCode::SUCCESS
}

/// The lock at git ref `base`: `Ok(None)` if the ref exists but has no lock,
/// `Err` if the ref does not resolve (fail closed).
fn base_lock(root: &Path, base: &str) -> Result<Option<String>, String> {
    let git = |args: &[&str]| Command::new("git").args(args).current_dir(root).output();
    let ok =
        git(&["rev-parse", "--verify", "--quiet", &format!("{base}^{{commit}}")]).is_ok_and(|o| o.status.success());
    if !ok {
        return Err(format!("base ref `{base}` does not resolve to a commit"));
    }
    let spec = format!("{base}:{LOCK}");
    if !git(&["cat-file", "-e", &spec]).is_ok_and(|o| o.status.success()) {
        return Ok(None);
    }
    match git(&["show", &spec]) {
        Ok(o) if o.status.success() => Ok(Some(String::from_utf8_lossy(&o.stdout).into_owned())),
        _ => Err(format!("could not read {spec}")),
    }
}

/// Guarded lines of `before` missing from `now`, counting duplicates.
fn gone_lines(before: &str, now: &str) -> Vec<String> {
    let mut have: std::collections::BTreeMap<&str, usize> = std::collections::BTreeMap::new();
    for l in now.lines() {
        *have.entry(l).or_default() += 1;
    }
    let mut gone = Vec::new();
    for l in before.lines().filter(|l| l.contains(" :: ") || l.contains(" crates/") || l.contains(" spec/")) {
        match have.get_mut(l) {
            Some(n) if *n > 0 => *n -= 1,
            _ => gone.push(l.to_string()),
        }
    }
    gone
}

fn lock_guard(base: &str) -> ExitCode {
    let before = match base_lock(&root(), base) {
        Ok(Some(b)) => b,
        Ok(None) => {
            println!("no {LOCK} at {base}; nothing to guard");
            return ExitCode::SUCCESS;
        }
        Err(e) => {
            eprintln!("lock-guard: {e}");
            return ExitCode::FAILURE;
        }
    };
    let now = std::fs::read_to_string(root().join(LOCK)).unwrap_or_default();
    let gone = gone_lines(&before, &now);
    if gone.is_empty() {
        println!("lock-guard: no existing contract or protected file changed");
        return ExitCode::SUCCESS;
    }
    eprintln!("lock-guard: this change edits or removes existing contracts or protected files:\n");
    for l in &gone {
        eprintln!("- {l}");
    }
    eprintln!("\nThis needs the owner's approval: the `spec-change-approved` label on the PR.");
    ExitCode::FAILURE
}

fn sh(cmd: &str, args: &[&str], env: &[(&str, &str)]) -> bool {
    println!("$ {cmd} {}", args.join(" "));
    let mut c = Command::new(cmd);
    // Always build in this checkout: from a shared target or build directory,
    // cargo can take another checkout's tests for fresh and run those instead.
    let target = root().join("target");
    c.args(args).current_dir(root()).env("CARGO_TARGET_DIR", &target).env("CARGO_BUILD_BUILD_DIR", &target);
    for (k, v) in env {
        c.env(k, v);
    }
    c.status().is_ok_and(|s| s.success())
}

/// Throws away built copies of the crates whose tests carry their checkout's
/// path to the golden frames. In a `target` copied from another checkout,
/// cargo can take the other's tests for up to date, and those would read or
/// overwrite the other's frames. It always does so: cargo cannot tell.
fn drop_path_tests() -> bool {
    sh("cargo", &["clean", "-p", "ascii-experiments", "-p", "ascii-cli"], &[])
}

fn main() -> ExitCode {
    let here = std::env::var_os("CARGO_MANIFEST_DIR").map(PathBuf::from);
    if let Err(e) = same_checkout(here.as_deref(), Path::new(env!("CARGO_MANIFEST_DIR"))) {
        eprintln!("xtask: {e}");
        return ExitCode::FAILURE;
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["lock"] => lock(false),
        ["lock", "--check"] => lock(true),
        ["lock-guard", base] => lock_guard(base),
        ["bless"] => {
            if drop_path_tests()
                && sh("cargo", &["test", "-p", "ascii-experiments", "--test", "golden"], &[("BLESS", "1")])
            {
                println!("golden frames updated; explain the change on a `Golden:` line in the commit message");
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        ["verify"] => {
            if !drop_path_tests() {
                eprintln!("verify failed at: cargo clean");
                return ExitCode::FAILURE;
            }
            let steps: [(&str, &[&str]); 5] = [
                ("cargo", &["fmt", "--all", "--check"]),
                ("cargo", &["clippy", "--workspace", "--all-targets", "--", "-D", "warnings"]),
                ("cargo", &["test", "--workspace"]),
                ("cargo", &["xtask", "lock", "--check"]),
                ("cargo", &["run", "--quiet", "-p", "ascii-cli", "--", "check"]),
            ];
            for (c, a) in steps {
                if !sh(c, a, &[]) {
                    eprintln!("verify failed at: {c} {}", a.join(" "));
                    return ExitCode::FAILURE;
                }
            }
            println!("verify passed");
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("usage: cargo xtask <lock [--check] | lock-guard <base> | bless | verify>");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SRC: &str = r#"
        fn free() {}
        #[requires(x > 0)]
        fn f(x: u32) {}
        mod a { #[requires(y > 1)] fn g(y: u32) {} }
        mod b { #[requires(y > 1)] fn g(y: u32) {} }
        struct S;
        impl S { #[ensures(|r: &u32| *r > 2)] fn m(&self) -> u32 { 3 } }
        trait T { #[requires(z > 3)] fn d(&self, z: u32) {} }
        impl Invariant for S { fn invariant(&self) -> bool { true } }
    "#;

    #[test]
    fn only_its_own_checkout_is_accepted() {
        let here = Path::new(env!("CARGO_MANIFEST_DIR"));
        assert!(same_checkout(Some(here), here).is_ok());
        assert!(same_checkout(Some(&here.join("../xtask")), here).is_ok(), "another spelling of the same path");
        assert!(same_checkout(Some(Path::new("/other/xtask")), here).is_err());
        assert!(same_checkout(None, here).is_err(), "run without cargo");
        let gone = Path::new("/no/such/checkout/xtask");
        assert!(same_checkout(Some(here), gone).is_err(), "built in a checkout that is gone");
    }

    #[cfg(unix)]
    #[test]
    fn a_target_directory_outside_the_checkout_is_refused() {
        let dir = std::env::temp_dir().join(format!("xtask-target-test-{}", std::process::id()));
        let (xtask, target, outside) = (dir.join("repo/xtask"), dir.join("repo/target"), dir.join("shared"));
        std::fs::create_dir_all(&xtask).unwrap();
        std::fs::create_dir_all(&outside).unwrap();
        let missing = same_checkout(Some(&xtask), &xtask);
        std::os::unix::fs::symlink(&outside, &target).unwrap();
        let linked = same_checkout(Some(&xtask), &xtask);
        std::fs::remove_file(&target).unwrap();
        std::fs::create_dir(&target).unwrap();
        let own = same_checkout(Some(&xtask), &xtask);
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(missing.is_ok() && own.is_ok(), "{missing:?} {own:?}");
        assert!(linked.is_err_and(|e| e.contains("leads out")));
    }

    #[test]
    fn visitor_records_every_contract_form() {
        let lines = contracts_in("crates/x/src/lib.rs", SRC).unwrap();
        let has = |s: &str| lines.iter().filter(|l| l.contains(s)).count();
        assert_eq!(has(":: f :: requires :: x > 0"), 1);
        assert_eq!(has(":: g :: requires :: y > 1"), 2, "duplicates in two modules are both kept");
        assert_eq!(has(":: S::m :: ensures ::"), 1);
        assert_eq!(has(":: T::d :: requires :: z > 3"), 1, "trait default methods are recorded");
        assert_eq!(has(":: S::invariant :: body ::"), 1);
        assert_eq!(lines.len(), 6);
    }

    const BEFORE: &str =
        "a :: f :: requires :: x > 0\na :: g :: requires :: y > 1\na :: g :: requires :: y > 1\nabc crates/t.rs\n";

    #[test]
    fn guard_fails_on_edit_or_removal_and_passes_on_addition() {
        assert!(gone_lines(BEFORE, BEFORE).is_empty());
        let added = format!("{BEFORE}a :: h :: requires :: true\n");
        assert!(gone_lines(BEFORE, &added).is_empty());
        let edited = BEFORE.replace("x > 0", "true");
        assert_eq!(gone_lines(BEFORE, &edited), vec!["a :: f :: requires :: x > 0"]);
        let rehashed = BEFORE.replace("abc crates/t.rs", "def crates/t.rs");
        assert_eq!(gone_lines(BEFORE, &rehashed), vec!["abc crates/t.rs"]);
    }

    #[test]
    fn guard_counts_duplicates() {
        let one_dropped = BEFORE.replacen("a :: g :: requires :: y > 1\n", "", 1);
        assert_eq!(gone_lines(BEFORE, &one_dropped), vec!["a :: g :: requires :: y > 1"]);
    }

    fn scratch(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("xtask-test-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn guard_fails_closed_on_an_unknown_base() {
        let d = scratch("git");
        let git = |args: &[&str]| {
            Command::new("git")
                .args(args)
                .current_dir(&d)
                .env_remove("GIT_DIR")
                .env_remove("GIT_WORK_TREE")
                .output()
                .unwrap()
        };
        git(&["init", "-q"]);
        git(&[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "x",
        ]);
        assert!(base_lock(&d, "deadbeef").is_err());
        assert_eq!(base_lock(&d, "HEAD"), Ok(None));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn generate_hashes_nested_spec_files_and_skips_tlc_output() {
        let d = scratch("spec");
        Command::new("git")
            .args(["init", "-q"])
            .current_dir(&d)
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .output()
            .unwrap();
        std::fs::write(d.join(".gitignore"), "/spec/tla/states\n/spec/tla/*.old\n").unwrap();
        for (p, t) in [
            ("spec/notes/a.md", "a"),
            ("spec/tla/R.tla", "r"),
            ("spec/tla/states/x", "s"),
            ("spec/tla/R.old", "o"),
            ("spec/notes/states/kept.md", "k"),
            ("crates/x/src/lib.rs", SRC),
        ] {
            let f = d.join(p);
            std::fs::create_dir_all(f.parent().unwrap()).unwrap();
            std::fs::write(f, t).unwrap();
        }
        let lock = generate_at(&d).unwrap();
        assert!(lock.contains(" spec/notes/a.md"));
        assert!(lock.contains(" spec/tla/R.tla"));
        assert!(!lock.contains("tla/states"), "TLC output is gitignored");
        assert!(!lock.contains("R.old"));
        assert!(lock.contains(" spec/notes/states/kept.md"), "only the gitignored path is skipped");
        assert!(lock.contains(":: T::d :: requires"));
        let _ = std::fs::remove_dir_all(&d);
    }
}
