//! 絵の部品は、スキルだけで動くように、付属のツールの中に置いてある

#[path = "../../skills/ultra-optimization/tool/src/draw/mod.rs"]
mod draw;
#[path = "../../skills/ultra-optimization/tool/src/card.rs"]
pub mod card;
pub use draw::*;
