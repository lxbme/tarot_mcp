use rmcp::{
    handler::server::wrapper::Parameters,
    schemars::{self, JsonSchema},
    tool, tool_router,
};
use serde::Deserialize;

#[derive(Deserialize, JsonSchema)]
pub struct GetTarotRequest {
    /// Number of cards to draw (1-78)
    pub count: u8,
}

#[derive(Debug, Clone)]
pub struct TarotService;

#[tool_router(server_handler)]
impl TarotService {
    #[tool(description = "Draw Tarot cards and return the specified number of cards with their upright or reversed positions.")]
    async fn get_tarot(&self, Parameters(req): Parameters<GetTarotRequest>) -> String {
        let n = (req.count as usize).clamp(1, 78);
        crate::tarot::draw(n).join("\n")
    }
}
