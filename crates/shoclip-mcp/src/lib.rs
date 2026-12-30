//! エージェントから ShoClip を操作する、MCP の窓口。起動中の ShoClip との受け渡しは、コマンド（`shoclip-cli`）も使う。
//!
//! エージェントは `shoclip mcp` を起動し、標準入出力で話す。撮るのは起動中の ShoClip で、ここは頼みごとを
//! 1つずつ Unix ソケットで渡す。画面収録の許可は、エージェントを動かすターミナルではなく ShoClip のものを使う。

mod server;
mod wire;

pub use server::serve;
pub use wire::{Answer, Ask, Region, Target, answer, ask, hear, hears_stop, record, say, stop};
