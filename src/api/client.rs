use anyhow::{Context, Result, bail};
use reqwest::Client;
use serde::de::DeserializeOwned;
use serde_json::Value;

use super::queries::*;
use super::types::*;

const API_URL: &str = "https://api.monday.com/v2";
const API_VERSION: &str = "2024-10";

pub struct MondayClient {
    http: Client,
    api_token: String,
}

impl MondayClient {
    pub fn new(api_token: String) -> Self {
        Self {
            http: Client::new(),
            api_token,
        }
    }

    pub async fn query<T: DeserializeOwned>(
        &self,
        query: &str,
        variables: Value,
    ) -> Result<T> {
        let body = serde_json::json!({
            "query": query,
            "variables": variables,
        });

        let resp = self
            .http
            .post(API_URL)
            .header("Authorization", &self.api_token)
            .header("API-Version", API_VERSION)
            .json(&body)
            .send()
            .await
            .context("failed to reach monday.com API")?;

        let status = resp.status();
        if status == 429 {
            bail!("monday.com rate limit exceeded (HTTP 429). Wait and retry.");
        }
        if !status.is_success() {
            let text = resp.text().await.unwrap_or_default();
            bail!("monday.com API returned HTTP {status}: {text}");
        }

        let json: Value = resp.json().await.context("failed to parse API response")?;

        if let Some(errors) = json.get("errors") {
            if let Some(arr) = errors.as_array() {
                if !arr.is_empty() {
                    let msgs: Vec<String> = arr
                        .iter()
                        .filter_map(|e| e.get("message").and_then(|m| m.as_str()))
                        .map(String::from)
                        .collect();
                    bail!("monday.com API errors: {}", msgs.join("; "));
                }
            }
        }

        let data = json
            .get("data")
            .context("monday.com API response missing `data` field")?
            .clone();

        serde_json::from_value(data).context("failed to deserialize monday.com API response")
    }

    // --- Boards ---
    pub async fn list_boards(&self) -> Result<Vec<Board>> {
        let r: BoardsResponse = self.query(LIST_BOARDS, serde_json::json!({})).await?;
        Ok(r.boards)
    }

    pub async fn get_board(&self, board_id: &str) -> Result<Board> {
        let r: BoardsResponse = self
            .query(GET_BOARD, serde_json::json!({ "boardId": [board_id] }))
            .await?;
        r.boards
            .into_iter()
            .next()
            .context("board not found")
    }

    // --- Items ---
    pub async fn list_items_page(
        &self,
        board_id: &str,
        cursor: Option<&str>,
    ) -> Result<ItemsPage> {
        let vars = match cursor {
            Some(c) => serde_json::json!({ "boardId": [board_id], "cursor": c }),
            None => serde_json::json!({ "boardId": [board_id] }),
        };
        let r: ItemsPageResponse = self.query(LIST_ITEMS, vars).await?;
        let board = r.boards.into_iter().next().context("board not found")?;
        Ok(board.items_page)
    }

    pub async fn get_item(&self, item_id: &str) -> Result<Item> {
        let r: SingleItemResponse = self
            .query(GET_ITEM, serde_json::json!({ "itemId": [item_id] }))
            .await?;
        r.items
            .into_iter()
            .next()
            .context("item not found")
    }

    pub async fn create_item(
        &self,
        board_id: &str,
        name: &str,
        group_id: Option<&str>,
        column_values: &Value,
    ) -> Result<Item> {
        let mut vars = serde_json::json!({
            "boardId": board_id,
            "itemName": name,
            "columnValues": column_values
        });
        if let Some(gid) = group_id {
            vars["groupId"] = serde_json::json!(gid);
        } else {
            vars["groupId"] = serde_json::Value::Null;
        }
        let r: CreateItemResponse = self.query(CREATE_ITEM, vars).await?;
        Ok(r.create_item)
    }

    pub async fn update_item(
        &self,
        board_id: &str,
        item_id: &str,
        column_values: &Value,
    ) -> Result<Item> {
        let r: ChangeColumnValuesResponse = self
            .query(
                UPDATE_ITEM,
                serde_json::json!({
                    "boardId": board_id,
                    "itemId": item_id,
                    "columnValues": column_values
                }),
            )
            .await?;
        Ok(r.change_multiple_column_values)
    }

    pub async fn create_subitem(
        &self,
        parent_item_id: &str,
        name: &str,
        column_values: &Value,
    ) -> Result<Item> {
        let r: CreateSubitemResponse = self
            .query(
                CREATE_SUBITEM,
                serde_json::json!({
                    "parentId": parent_item_id,
                    "itemName": name,
                    "columnValues": column_values
                }),
            )
            .await?;
        Ok(r.create_subitem)
    }

    pub async fn delete_item(&self, item_id: &str) -> Result<Item> {
        let r: DeleteItemResponse = self
            .query(DELETE_ITEM, serde_json::json!({ "itemId": item_id }))
            .await?;
        Ok(r.delete_item)
    }

    /// Set or clear a single column. Pass `None` for value to clear the column.
    pub async fn change_simple_column_value(
        &self,
        board_id: &str,
        item_id: &str,
        column_id: &str,
        value: Option<&str>,
    ) -> Result<Item> {
        let mut vars = serde_json::json!({
            "boardId": board_id,
            "itemId": item_id,
            "columnId": column_id
        });
        vars["value"] = value
            .map(|s| serde_json::Value::String(s.to_string()))
            .unwrap_or(serde_json::Value::Null);
        let r: ChangeSimpleColumnValueResponse = self.query(CHANGE_SIMPLE_COLUMN_VALUE, vars).await?;
        Ok(r.change_simple_column_value)
    }

    pub async fn change_multiple_column_values(
        &self,
        board_id: &str,
        item_id: &str,
        column_values: &Value,
    ) -> Result<Item> {
        self.update_item(board_id, item_id, column_values).await
    }

    // --- Me & Platform API ---
    pub async fn me(&self) -> Result<MeUser> {
        let r: MeResponse = self.query(ME, serde_json::json!({})).await?;
        Ok(r.me)
    }

    pub async fn platform_api(&self) -> Result<PlatformApi> {
        let r: PlatformApiResponse = self.query(GET_PLATFORM_API, serde_json::json!({})).await?;
        Ok(r.platform_api)
    }

    // --- Updates (comments) ---
    pub async fn get_updates_by_item(&self, item_id: &str) -> Result<Vec<Update>> {
        let r: ItemsWithUpdatesResponse = self
            .query(GET_UPDATES_BY_ITEM, serde_json::json!({ "itemId": [item_id] }))
            .await?;
        let item = r.items.into_iter().next().context("item not found")?;
        Ok(item.updates)
    }

    pub async fn get_updates_by_board(&self, board_id: &str) -> Result<Vec<Update>> {
        let r: BoardsWithUpdatesResponse = self
            .query(GET_UPDATES_BY_BOARD, serde_json::json!({ "boardId": [board_id] }))
            .await?;
        let board = r.boards.into_iter().next().context("board not found")?;
        Ok(board.updates)
    }

    /// Create an update (post) on an item, or a reply to an update when parent_id is set.
    pub async fn create_update(
        &self,
        item_id: Option<&str>,
        parent_id: Option<&str>,
        body: &str,
    ) -> Result<Update> {
        let mut vars = serde_json::json!({ "body": body });
        vars["itemId"] = item_id
            .map(|s| serde_json::Value::String(s.to_string()))
            .unwrap_or(serde_json::Value::Null);
        vars["parentId"] = parent_id
            .map(|s| serde_json::Value::String(s.to_string()))
            .unwrap_or(serde_json::Value::Null);
        let r: CreateUpdateResponse = self.query(CREATE_UPDATE, vars).await?;
        Ok(r.create_update)
    }

    pub async fn edit_update(&self, update_id: &str, body: &str) -> Result<Update> {
        let r: EditUpdateResponse = self
            .query(EDIT_UPDATE, serde_json::json!({ "id": update_id, "body": body }))
            .await?;
        Ok(r.edit_update)
    }

    pub async fn delete_update(&self, update_id: &str) -> Result<Update> {
        let r: DeleteUpdateResponse = self
            .query(DELETE_UPDATE, serde_json::json!({ "id": update_id }))
            .await?;
        Ok(r.delete_update)
    }
}
