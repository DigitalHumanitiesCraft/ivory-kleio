//! Every case file in `cases/` gives the answers written down in it.

use std::fs;
use std::path::Path;

use ivory_kleio::script;

#[test]
fn every_case_gives_the_expected_answers() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("cases");
    let mut files: Vec<_> = fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|end| end == "ivory"))
        .collect();
    files.sort();
    assert!(!files.is_empty());
    let mut failures = String::new();
    for file in &files {
        let name = file.file_name().unwrap().to_string_lossy();
        let text = fs::read_to_string(file).unwrap();
        match script::parse(&text).and_then(|script| script.check()) {
            Err(error) => failures += &format!("{name}: {error}\n"),
            Ok(results) => {
                assert!(!results.is_empty(), "{name} asks nothing");
                for result in results
                    .iter()
                    .filter(|result| !result.differences.is_empty())
                {
                    let differences = result.differences.join("\n  ");
                    failures +=
                        &format!("{name}:{} {}\n  {differences}\n", result.line, result.title);
                }
            }
        }
    }
    assert!(failures.is_empty(), "{failures}");
}
