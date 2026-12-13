//! The tools of the MCP server.

use rmcp::handler::server::wrapper::Parameters;
use rmcp::{tool, tool_router};
use serde::Deserialize;

/// The tools of the shop.
#[derive(Clone, Default)]
pub struct ShopTools;

/// The question of `find_product`.
#[derive(Deserialize)]
pub struct FindProduct {
    pub name: String,
}

#[tool_router]
impl ShopTools {
    /// Finds a product by its name.
    #[tool(description = "Find a product by its name")]
    async fn find_product(&self, Parameters(question): Parameters<FindProduct>) -> String {
        question.name
    }

    /// Places an order. The name of the tool is not the name of the
    /// function.
    #[tool(name = "place_order")]
    async fn order(&self) -> String {
        String::from("placed")
    }

    /// Cancels an order.
    #[rmcp::tool]
    async fn r#cancel(&self) -> String {
        String::from("cancelled")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tool in a test item is not an entry point.
    #[tool]
    async fn only_in_tests() {}

    #[test]
    fn makes_the_tools() {
        let _ = ShopTools;
    }
}
