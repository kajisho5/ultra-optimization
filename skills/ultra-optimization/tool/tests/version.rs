//! install.sh は SKILL.md の番号のファイルを落とし、ツールの答えと比べる。番号がずれると、入らない

#[test]
fn the_skill_and_its_tool_agree_on_the_version() {
    let version = env!("CARGO_PKG_VERSION");
    assert!(include_str!("../../SKILL.md").contains(&format!("\n  version: \"{version}\"\n")), "SKILL.md の version が {version} ではありません");
    assert!(include_str!("../../references/ci.md").contains(&format!("VERSION: {version}\n")), "references/ci.md の番号が {version} ではありません");
}
