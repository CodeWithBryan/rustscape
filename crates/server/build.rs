//! Generates the registry of ported content (`world::content`) from the
//! modules themselves, so a port adds its own files and no line to a shared
//! list (docs/content-porting.md, "What a port touches").
//!
//! Every `.rs` file under `src/world/content/` (its own `mod.rs` excepted; an
//! area's or a directory module's `mod.rs` is that module) is read as text:
//!
//! - a file with a line starting `pub const PORT: ` declares a ported scanned
//!   plugin class (`content::Port`): it enters `content::PORTS`,
//!   `content::dialogue_plugin` (its `prototype()`) and, in the test crate,
//!   one replay test at the module's path
//!   (`suite::content_dialogues::<area>::<module>`);
//! - a file with a `PORT` and a line starting `pub const DEFINED_BY: `
//!   declares a class that is not scanned itself but registered by a scanned
//!   class's `newInstance` (`ClassScanner.definePlugin(...)`): it enters
//!   `content::DEFINED_BY` as (its class, the scanned class), and the live
//!   world registers it when the scan reaches that class;
//! - a file with a line starting `pub trait Host` adds that trait to
//!   `content::Host`, the union every content test and the live world
//!   implement;
//! - a file with a line starting `pub const LISTENER: ` declares a ported
//!   InteractionListener class (`content::listener::Port`, the listener kit):
//!   it enters `content::LISTENERS`, `content::interaction_listener` (its
//!   `listener()`) and, in the test crate, one replay test at the module's
//!   path (`suite::content_listeners::<area>::<module>`).
//!
//! Any other declaration of a `PORT` or a `LISTENER` (indented, another
//! visibility, a `static`) or of a `Host` trait fails the build with its file
//! and line: nothing that looks like a port is skipped silently.
//!
//! The module itself is still declared by its area's `mod.rs` (`pub mod
//! <module>;`, kept sorted by rustfmt: the one line a port adds there), so
//! rustfmt and clippy see it; a `PORT` in a file nothing declares fails to
//! compile.
use std::{
    fmt::Write as _,
    fs,
    path::{Path, PathBuf},
};

struct Module {
    /// `lumbridge::donie_dialogue`.
    path: String,
    /// `["lumbridge", "donie_dialogue"]`.
    parts: Vec<String>,
    port: bool,
    defined_by: bool,
    host: bool,
    listener: bool,
}

/// What a line declares that the registry cares about: a `PORT` or a
/// `LISTENER` item (`const` or `static`, any visibility or indentation) or a
/// `Host` trait.
fn declaration(line: &str) -> Option<&'static str> {
    let mut rest = line.trim_start();
    if let Some(after) = rest.strip_prefix("pub") {
        rest = after.trim_start();
        if rest.starts_with('(') {
            rest = rest.split_once(')').map_or("", |(_, r)| r).trim_start();
        }
    }
    /// `s` after the keyword `w` and the whitespace that must follow it.
    fn word<'a>(s: &'a str, w: &str) -> Option<&'a str> {
        s.strip_prefix(w)
            .filter(|r| r.starts_with(|c: char| c.is_whitespace()))
            .map(str::trim_start)
    }
    /// Whether `r` starts with the identifier `name` (not a longer one).
    fn named(r: &str, name: &str) -> bool {
        r.strip_prefix(name)
            .is_some_and(|after| !after.starts_with(|c: char| c.is_alphanumeric() || c == '_'))
    }
    for (keyword, what) in [("const", "const PORT"), ("static", "static PORT")] {
        if let Some(r) = word(rest, keyword) {
            let r = r.strip_prefix("mut ").unwrap_or(r).trim_start();
            if named(r, "PORT") {
                return Some(what);
            }
            if named(r, "LISTENER") {
                return Some(if keyword == "const" {
                    "const LISTENER"
                } else {
                    "static LISTENER"
                });
            }
        }
    }
    if word(rest, "trait").is_some_and(|r| named(r, "Host")) {
        return Some("trait Host");
    }
    None
}

fn modules(root: &Path, dir: &Path, out: &mut Vec<Module>) {
    let mut entries: Vec<PathBuf> = fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .map(|e| e.unwrap().path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            modules(root, &path, out);
            continue;
        }
        if path.extension().is_none_or(|e| e != "rs") || path == root.join("mod.rs") {
            continue;
        }
        let text = fs::read_to_string(&path).unwrap();
        let relative = if path.file_name().unwrap() == "mod.rs" {
            path.parent()
                .unwrap()
                .strip_prefix(root)
                .unwrap()
                .to_path_buf()
        } else {
            path.strip_prefix(root).unwrap().with_extension("")
        };
        let parts: Vec<String> = relative
            .components()
            .map(|c| c.as_os_str().to_string_lossy().into_owned())
            .collect();
        let (mut port, mut host, mut listener) = (false, false, false);
        let mut defined_by = false;
        for (n, line) in text.lines().enumerate() {
            let declared = declaration(line);
            if line.starts_with("pub const PORT: ") {
                port = true;
            } else if line.starts_with("pub const DEFINED_BY: ") {
                defined_by = true;
            } else if line.starts_with("pub const LISTENER: ") {
                listener = true;
            } else if line.starts_with("pub trait Host") && declared == Some("trait Host") {
                host = true;
            } else if let Some(what) = declared {
                panic!(
                    "{}:{}: `{}` is not read as a content port: declare `pub const PORT: \
                     content::Port`, `pub const LISTENER: content::listener::Port` (or \
                     `pub trait Host`) at the start of a line (crates/server/build.rs)",
                    path.display(),
                    n + 1,
                    what
                );
            }
        }
        assert!(
            port || !defined_by,
            "{}: `DEFINED_BY` without a `PORT` (crates/server/build.rs)",
            path.display()
        );
        out.push(Module {
            path: parts.join("::"),
            parts,
            port,
            defined_by,
            host,
            listener,
        });
    }
}

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/world/content");
    println!("cargo:rerun-if-changed={}", root.display());
    let mut found = Vec::new();
    modules(&root, &root, &mut found);
    let header = "// Generated by crates/server/build.rs from the modules of world/content: do not edit.\n\n";

    let mut registry = String::from(header);
    registry.push_str("hosts! {\n");
    for m in found.iter().filter(|m| m.host) {
        writeln!(registry, "    {}::Host,", m.path).unwrap();
    }
    registry.push_str("}\n\n");
    registry.push_str(
        "/// Every ported scanned plugin class: the `PORT` of each module that has\n\
         /// one, in module path order (generated).\n\
         pub const PORTS: &[Port] = &[\n",
    );
    for m in found.iter().filter(|m| m.port) {
        writeln!(registry, "    {}::PORT,", m.path).unwrap();
    }
    registry.push_str("];\n\n");
    registry.push_str(
        "/// The ported classes that are not scanned themselves: (the class, the\n\
         /// scanned class whose `newInstance` registers it with\n\
         /// `ClassScanner.definePlugin`), from each module's `DEFINED_BY`\n\
         /// (generated).\n\
         pub const DEFINED_BY: &[(&str, &str)] = &[\n",
    );
    for m in found.iter().filter(|m| m.defined_by) {
        writeln!(
            registry,
            "    ({p}::PORT.class, {p}::DEFINED_BY),",
            p = m.path
        )
        .unwrap();
    }
    registry.push_str("];\n\n");
    registry.push_str(
        "/// The native prototype of a ported `DialoguePlugin`, by the scanned class\n\
         /// name (`scan.initializable`), for ClassScanner's DIALOGUE branch\n\
         /// (`init()` registers its ids). Generated from each module's `PORT`.\n\
         pub fn dialogue_plugin<H: Host>(class: &str) -> Option<Plugin<H>> {\n",
    );
    for m in found.iter().filter(|m| m.port) {
        writeln!(
            registry,
            "    if class == {p}::PORT.class {{\n        return Some({p}::prototype());\n    }}",
            p = m.path
        )
        .unwrap();
    }
    registry.push_str("    None\n}\n\n");
    registry.push_str(
        "/// Every ported InteractionListener class (the listener kit): the\n\
         /// `LISTENER` of each module that has one, in module path order\n\
         /// (generated).\n\
         pub const LISTENERS: &[listener::Port] = &[\n",
    );
    for m in found.iter().filter(|m| m.listener) {
        writeln!(registry, "    {}::LISTENER,", m.path).unwrap();
    }
    registry.push_str("];\n\n");
    registry.push_str(
        "/// The native port of a ported InteractionListener class, by the scanned\n\
         /// class name (`scan.contentInterfaces`), for ClassScanner's\n\
         /// InteractionListener branch. Generated from each module's `LISTENER`.\n\
         pub fn interaction_listener<H: listener::ListenerHost>(\n    class: &str,\n) -> Option<listener::Listener<H>> {\n",
    );
    for m in found.iter().filter(|m| m.listener) {
        writeln!(
            registry,
            "    if class == {p}::LISTENER.class {{\n        return Some({p}::listener());\n    }}",
            p = m.path
        )
        .unwrap();
    }
    registry.push_str("    None\n}\n");

    // One test per port, nested in modules named after its path, so ports of
    // the same name in different areas do not collide.
    let mut tests = String::from(header);
    let ports: Vec<&Module> = found.iter().filter(|m| m.port).collect();
    emit_tests(&mut tests, &ports, 0, "PORT");
    let mut listener_tests = String::from(header);
    let listeners: Vec<&Module> = found.iter().filter(|m| m.listener).collect();
    emit_tests(&mut listener_tests, &listeners, 0, "LISTENER");

    let out = PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    write(&out.join("content_registry.rs"), &registry);
    write(&out.join("content_tests.rs"), &tests);
    write(&out.join("content_listener_tests.rs"), &listener_tests);
}

/// The tests of `ports` at path depth `depth`: a test for each port whose
/// path ends there (replaying its `item`, `PORT` or `LISTENER`), a module for
/// each next segment.
fn emit_tests(out: &mut String, ports: &[&Module], depth: usize, item: &str) {
    for m in ports.iter().filter(|m| m.parts.len() == depth + 1) {
        writeln!(
            out,
            "#[test]\nfn {}() {{\n    replay(&rs09_server::world::content::{}::{item});\n}}",
            m.parts[depth], m.path
        )
        .unwrap();
    }
    let mut segments: Vec<&str> = ports
        .iter()
        .filter(|m| m.parts.len() > depth + 1)
        .map(|m| m.parts[depth].as_str())
        .collect();
    segments.sort_unstable();
    segments.dedup();
    for segment in segments {
        let inner: Vec<&Module> = ports
            .iter()
            .copied()
            .filter(|m| m.parts.len() > depth + 1 && m.parts[depth] == segment)
            .collect();
        writeln!(out, "mod {segment} {{\nuse super::replay;").unwrap();
        emit_tests(out, &inner, depth + 1, item);
        out.push_str("}\n");
    }
}

/// Writes only when the text changed.
fn write(path: &Path, text: &str) {
    if fs::read_to_string(path).ok().as_deref() != Some(text) {
        fs::write(path, text).unwrap();
    }
}
