//! Developer commands. Run with `cargo xtask <command>`.
//!
//! * `lock` — regenerate `contracts.lock` (humans only; see AGENTS.md).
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

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("xtask lives in the workspace").to_path_buf()
}

fn rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    let mut entries: Vec<_> = entries.flatten().map(|e| e.path()).collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            if p.file_name().is_some_and(|n| n == "target" || n == "golden") {
                continue;
            }
            rs_files(&p, out);
        } else if p.extension().is_some_and(|e| e == "rs") {
            out.push(p);
        }
    }
}

fn rel(p: &Path) -> String {
    p.strip_prefix(root()).unwrap_or(p).to_string_lossy().replace('\\', "/")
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
}

/// Files whose every byte is protected: the specs agents work against.
fn is_protected(rel: &str) -> bool {
    (rel.starts_with("crates/") && rel.contains("/tests/") && rel.ends_with(".rs"))
        || rel.ends_with("/checks.rs")
        || rel == "crates/ascii-experiments/src/check.rs"
        || rel == "crates/ascii-contracts/src/lib.rs"
        || rel.starts_with("spec/")
}

fn generate() -> Result<String, String> {
    let root = root();
    let mut files = Vec::new();
    rs_files(&root.join("crates"), &mut files);
    let mut spec = Vec::new();
    if let Ok(rd) = std::fs::read_dir(root.join("spec/tla")) {
        spec.extend(rd.flatten().map(|e| e.path()).filter(|p| p.is_file()));
    }
    spec.sort();

    let mut contracts = Vec::new();
    let mut hashes = Vec::new();
    for f in files.iter().chain(spec.iter()) {
        let r = rel(f);
        let text = std::fs::read_to_string(f).map_err(|e| format!("{r}: {e}"))?;
        if f.extension().is_some_and(|e| e == "rs") && r.contains("/src/") {
            let ast = syn::parse_file(&text).map_err(|e| format!("{r}: {e}"))?;
            let mut v = Contracts { file: &r, owner: vec![], lines: vec![] };
            v.visit_file(&ast);
            contracts.extend(v.lines);
        }
        if is_protected(&r) {
            let digest = Sha256::digest(text.replace("\r\n", "\n").as_bytes());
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
        eprintln!("\nIf the change is intended, a human runs `cargo xtask lock` and the code owner approves it.");
        return ExitCode::FAILURE;
    }
    if let Err(e) = std::fs::write(&path, fresh) {
        eprintln!("xtask lock: {e}");
        return ExitCode::FAILURE;
    }
    println!("wrote {LOCK}");
    ExitCode::SUCCESS
}

fn lock_guard(base: &str) -> ExitCode {
    let out = Command::new("git").args(["show", &format!("{base}:{LOCK}")]).current_dir(root()).output();
    let before = match out {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).into_owned(),
        _ => {
            println!("no {LOCK} at {base}; nothing to guard");
            return ExitCode::SUCCESS;
        }
    };
    let now = std::fs::read_to_string(root().join(LOCK)).unwrap_or_default();
    let now: std::collections::BTreeSet<&str> = now.lines().collect();
    let gone: Vec<&str> = before
        .lines()
        .filter(|l| l.contains(" :: ") || l.contains(" crates/") || l.contains(" spec/"))
        .filter(|l| !now.contains(l))
        .collect();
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
    c.args(args).current_dir(root());
    for (k, v) in env {
        c.env(k, v);
    }
    c.status().is_ok_and(|s| s.success())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["lock"] => lock(false),
        ["lock", "--check"] => lock(true),
        ["lock-guard", base] => lock_guard(base),
        ["bless"] => {
            if sh("cargo", &["test", "-p", "ascii-experiments", "--test", "golden"], &[("BLESS", "1")]) {
                println!("golden frames updated; explain the change on a `Golden:` line in the commit message");
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        ["verify"] => {
            let steps: [(&str, &[&str]); 5] = [
                ("cargo", &["fmt", "--all", "--check"]),
                ("cargo", &["clippy", "--workspace", "--all-targets", "--", "-D", "warnings"]),
                ("cargo", &["test", "--workspace"]),
                ("cargo", &["xtask", "lock", "--check"]),
                ("cargo", &["run", "--quiet", "-p", "ascii-cli", "--", "check"]),
            ];
            for (c, a) in steps {
                // shortcut: ascii-cli arrives in a later PR; skip its step until it exists.
                if a.contains(&"ascii-cli") && !root().join("crates/ascii-cli").exists() {
                    continue;
                }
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
