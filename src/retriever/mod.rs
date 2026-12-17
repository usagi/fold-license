//! Ecosystem dependency license retrievers (`cargo metadata` and Node.js `node_modules` / Yarn).

use retrieve::retrieve;

retrieve! {
	mod pub use cargo, node, yarn;
}
