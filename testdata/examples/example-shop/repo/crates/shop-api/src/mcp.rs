//! The MCP server.

use shop_core::Order;
use crate::auth::Caller;
use crate::error::ApiError;
use crate::state::AppState;

use rmcp::handler::server::wrapper::Parameters;
use rmcp::{tool, tool_router};
use serde::Deserialize;

/// The tools that an agent can call.
#[derive(Clone)]
pub struct ShopTools {
    state: AppState,
    caller: Caller,
}

/// The question of `find_product`.
#[derive(Deserialize)]
pub struct FindProduct {
    pub name: String,
}

#[tool_router]
impl ShopTools {
    /// Finds a product by its name, and gives its order line.
    ///
    /// The search compares the names of the products, with no case. It
    /// gives an error when no product has the name.
    #[tool]
    async fn find_product(
        &self,
        Parameters(question): Parameters<FindProduct>,
    ) -> Result<String, ApiError> {
        let wanted = question.name.to_lowercase();
        let found: Option<Order> = self
            .state
            .store
            .products()
            .into_iter()
            .find(|product| product.name.to_lowercase() == wanted)
            .map(|product| product.order_line(1));
        match found {
            Some(order) => Ok(order.summary()),
            None => Err(format!("no product has the name {}", question.name).into()),
        }
    }

    /// Places an order for a product, for the caller of the session.
    ///
    /// Only an agent can place an order with this tool. The order starts
    /// in the state "placed", and the shop confirms it later.
    ///
    /// The quantity must be one or more.
    ///
    /// It gives the number of the new order.
    #[tool(name = "place_order")]
    async fn order(&self, Parameters(question): Parameters<PlaceOrder>) -> Result<String, ApiError> {
        if !self.caller.is_agent() || question.quantity == 0 {
            return Err(String::from("the order is not valid").into());
        }
        let order: Order = self.state.store.place(&question.product, question.quantity)?;
        Ok(order.number())
    }
}

/// The question of `place_order`.
#[derive(Deserialize)]
pub struct PlaceOrder {
    pub product: String,
    pub quantity: u32,
}
