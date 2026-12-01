//! tools/content_scaffold.py's reading of the pinned sources
//! (tools/test_content_scaffold.py): indented classes, qualified
//! superclasses and `open`'s arguments read right, an unreadable declaration
//! refused, and the quest kind's reading and stops (its Quests cases). Needs Python (`RS09_PYTHON`, else `python`) and the pinned
//! reference checkout.
use std::path::Path;
use std::process::Command;

#[test]
fn scaffold_reads_the_pinned_sources() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let python = std::env::var_os("RS09_PYTHON").unwrap_or_else(|| "python".into());
    let output = Command::new(python)
        .arg(root.join("tools/test_content_scaffold.py"))
        .current_dir(root)
        .output()
        .expect("run python (set RS09_PYTHON to its path)");
    assert!(
        output.status.success(),
        "tools/test_content_scaffold.py failed:\n{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
