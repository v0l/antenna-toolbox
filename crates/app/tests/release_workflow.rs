use std::fs;
use std::path::PathBuf;

fn workflows() -> Vec<(String, String)> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows");
    fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| matches!(p.extension().and_then(|e| e.to_str()), Some("yml" | "yaml")))
        .map(|p| {
            let text = fs::read_to_string(&p).unwrap().replace("\r\n", "\n");
            (p.display().to_string(), text)
        })
        .collect()
}

#[test]
fn no_checkout_ref_comes_from_the_tag_input() {
    let files = workflows();
    assert!(!files.is_empty());
    for (name, text) in files {
        for (n, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.starts_with("ref:") {
                assert!(!line.contains("inputs.tag"), "{name}:{}: {line}", n + 1);
            }
        }
    }
}
