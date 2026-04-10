use rmcp::{ServerHandler, model::ServerInfo, tool};

#[derive(Clone)]
pub struct TarotService;

#[tool(tool_box)]
impl TarotService {
    #[tool(description = "Draw Tarot cards and return the specified number of cards with their upright or reversed positions.")]
    async fn get_tarot(
        &self,
        #[tool(param)]
        #[schemars(description = "Number of cards to draw (1-78)")]
        count: u8,
    ) -> String {
        let n = (count as usize).clamp(1, 78);
        crate::tarot::draw(n).join("\n")
    }
}

impl ServerHandler for TarotService {
    fn get_info(&self) -> ServerInfo {
        ServerInfo {
            instructions: Some("Tarot divination service: Use the `get_tarot` tool to draw Tarot cards.".into()),
            ..Default::default()
        }
    }
}
