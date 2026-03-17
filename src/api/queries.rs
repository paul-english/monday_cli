pub const LIST_BOARDS: &str = r#"
{
  boards(limit: 50) {
    id
    name
    columns { id title type }
    groups  { id title }
  }
}
"#;

pub const GET_BOARD: &str = r#"
query($boardId: [ID!]!) {
  boards(ids: $boardId) {
    id
    name
    columns { id title type }
    groups  { id title }
  }
}
"#;

/// Board with column settings for resolving status labels to indices.
pub const GET_BOARD_COLUMN_SETTINGS: &str = r#"
query($boardId: [ID!]!) {
  boards(ids: $boardId) {
    id
    columns { id title type settings_str }
  }
}
"#;

pub const LIST_ITEMS: &str = r#"
query($boardId: [ID!]!, $cursor: String) {
  boards(ids: $boardId) {
    items_page(limit: 100, cursor: $cursor) {
      cursor
      items {
        id
        name
        updated_at
        group { id title }
        column_values { id text value }
        subitems { id name updated_at column_values { id text value } }
      }
    }
  }
}
"#;

pub const GET_ITEM: &str = r#"
query($itemId: [ID!]!) {
  items(ids: $itemId) {
    id
    name
    updated_at
    column_values { id text value }
    subitems { id name updated_at column_values { id text value } }
  }
}
"#;

/// Fetch item with its board id (required for updating sub-items: they use their own board_id).
pub const GET_ITEM_BOARD: &str = r#"
query($itemId: [ID!]!) {
  items(ids: $itemId) {
    id
    board { id }
  }
}
"#;

pub const CREATE_ITEM: &str = r#"
mutation($boardId: ID!, $groupId: String, $itemName: String!, $columnValues: JSON!) {
  create_item(board_id: $boardId, group_id: $groupId, item_name: $itemName, column_values: $columnValues) {
    id
    name
  }
}
"#;

pub const UPDATE_ITEM: &str = r#"
mutation($boardId: ID!, $itemId: ID!, $columnValues: JSON!) {
  change_multiple_column_values(board_id: $boardId, item_id: $itemId, column_values: $columnValues) {
    id
    name
  }
}
"#;

pub const CREATE_SUBITEM: &str = r#"
mutation($parentId: ID!, $itemName: String!, $columnValues: JSON!) {
  create_subitem(parent_item_id: $parentId, item_name: $itemName, column_values: $columnValues) {
    id
    name
  }
}
"#;

pub const ME: &str = r#"
{
  me { id name }
}
"#;

pub const DELETE_ITEM: &str = r#"
mutation($itemId: ID!) {
  delete_item(item_id: $itemId) {
    id
    name
  }
}
"#;

/// Single column update. Pass value: null in variables to clear the column.
pub const CHANGE_SIMPLE_COLUMN_VALUE: &str = r#"
mutation($boardId: ID!, $itemId: ID!, $columnId: String!, $value: String) {
  change_simple_column_value(board_id: $boardId, item_id: $itemId, column_id: $columnId, value: $value) {
    id
    name
  }
}
"#;

pub const GET_PLATFORM_API: &str = r#"
{
  platform_api {
    daily_limit {
      base
      total
    }
    daily_analytics {
      by_day {
        day
        usage
      }
      by_app {
        app { name }
        api_app_id
        usage
      }
      by_user {
        user { name }
        usage
      }
      last_updated
    }
  }
}
"#;

// --- Updates (comments) ---

pub const GET_UPDATES_BY_ITEM: &str = r#"
query($itemId: [ID!]!) {
  items(ids: $itemId) {
    id
    updates(limit: 100) {
      id
      body
      text_body
      created_at
      creator_id
      creator { id name }
      replies { id body text_body created_at creator_id creator { id name } }
    }
  }
}
"#;

pub const GET_UPDATES_BY_BOARD: &str = r#"
query($boardId: [ID!]!) {
  boards(ids: $boardId) {
    id
    updates(limit: 100) {
      id
      body
      text_body
      created_at
      creator_id
      item_id
      creator { id name }
      replies { id body text_body created_at creator_id creator { id name } }
    }
  }
}
"#;

pub const CREATE_UPDATE: &str = r#"
mutation($itemId: ID, $parentId: ID, $body: String!) {
  create_update(item_id: $itemId, parent_id: $parentId, body: $body) {
    id
    body
    created_at
  }
}
"#;

pub const EDIT_UPDATE: &str = r#"
mutation($id: ID!, $body: String!) {
  edit_update(id: $id, body: $body) {
    id
    body
  }
}
"#;

pub const DELETE_UPDATE: &str = r#"
mutation($id: ID!) {
  delete_update(id: $id) {
    id
  }
}
"#;
