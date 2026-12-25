//! SKILL.md は、ツールが答えるバージョンを見て、入れ直すかどうかを決める。番号がずれると、毎回入れ直すことになる

#[test]
fn the_skill_and_its_tool_agree_on_the_version() {
    let version = env!("CARGO_PKG_VERSION");
    let skill = include_str!("../../SKILL.md");
    assert!(skill.contains(&format!("\n  version: \"{version}\"\n")), "SKILL.md の version が {version} ではありません");
    assert!(skill.contains(&format!("`ultra {version}` と答えなければ")), "SKILL.md の「ツールを入れる」の番号が {version} ではありません");
    assert!(include_str!("../../references/ci.md").contains(&format!("key: ultra-{version}-")), "references/ci.md の番号が {version} ではありません");
}
