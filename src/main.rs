mod api;
mod config;

use anyhow::Result;
use clap::{Parser, Subcommand};
use std::process;

const TOKEN_URL: &str = "https://developer.monday.com/api-reference/docs/authentication";

#[derive(Parser)]
#[command(name = "monday", about = "Monday.com CLI")]
struct Cli {
    #[arg(long, global = true, help = "API token (overrides MONDAY_API_TOKEN and config)")]
    token: Option<String>,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Save API token to config (interactive)
    Auth,

    /// Show current user
    Me,

    /// Show API usage and limits
    Usage,

    /// List or show boards
    Boards {
        #[command(subcommand)]
        sub: BoardsSub,
    },

    /// List, show, create, delete items; manage column values
    Items {
        #[command(subcommand)]
        sub: ItemsSub,
    },

    /// List, create, reply to updates (comments)
    Updates {
        #[command(subcommand)]
        sub: UpdatesSub,
    },
}

#[derive(Subcommand)]
enum BoardsSub {
    /// List all boards
    List,

    /// Show a board by ID
    Show {
        #[arg(value_name = "BOARD_ID")]
        board_id: String,
    },
}

#[derive(Subcommand)]
enum ItemsSub {
    /// List items on a board
    List {
        #[arg(long, value_name = "BOARD_ID")]
        board: String,
        #[arg(long, help = "Max number of items to fetch")]
        limit: Option<u32>,
    },

    /// Show an item by ID
    Show {
        #[arg(value_name = "ITEM_ID")]
        item_id: String,
    },

    /// Create an item
    Create {
        #[arg(long, value_name = "BOARD_ID")]
        board: String,
        #[arg(long, value_name = "NAME")]
        name: String,
        #[arg(long, value_name = "GROUP_ID")]
        group: Option<String>,
        #[arg(long, value_name = "JSON", default_value = "{}")]
        column_values: String,
    },

    /// Delete an item (and nested children)
    Delete {
        #[arg(value_name = "ITEM_ID")]
        item_id: String,
    },

    /// Set or clear a single column; use 'column set' or 'column clear'
    Column {
        #[command(subcommand)]
        sub: ColumnSub,
    },

    /// Create a child item under a parent
    CreateSubitem {
        #[arg(long, value_name = "ITEM_ID")]
        parent: String,
        #[arg(long, value_name = "NAME")]
        name: String,
        #[arg(long, value_name = "JSON", default_value = "{}")]
        column_values: String,
    },
}

#[derive(Subcommand)]
enum ColumnSub {
    /// Set a single column value
    Set {
        #[arg(long, value_name = "BOARD_ID")]
        board: String,
        #[arg(long, value_name = "ITEM_ID")]
        item: String,
        #[arg(long, value_name = "COLUMN_ID")]
        column: String,
        #[arg(long, value_name = "VALUE")]
        value: String,
    },

    /// Clear a column value
    Clear {
        #[arg(long, value_name = "BOARD_ID")]
        board: String,
        #[arg(long, value_name = "ITEM_ID")]
        item: String,
        #[arg(long, value_name = "COLUMN_ID")]
        column: String,
    },

    /// Set multiple column values (JSON object)
    SetMultiple {
        #[arg(long, value_name = "BOARD_ID")]
        board: String,
        #[arg(long, value_name = "ITEM_ID")]
        item: String,
        #[arg(long, value_name = "JSON")]
        column_values: String,
    },
}

#[derive(Subcommand)]
enum UpdatesSub {
    /// List updates for an item or board
    List {
        #[arg(long, value_name = "ITEM_ID")]
        item: Option<String>,
        #[arg(long, value_name = "BOARD_ID")]
        board: Option<String>,
    },

    /// Create an update (comment) on an item
    Create {
        #[arg(long, value_name = "ITEM_ID")]
        item: String,
        #[arg(long, value_name = "TEXT")]
        body: String,
    },

    /// Reply to an update
    Reply {
        #[arg(long, value_name = "UPDATE_ID")]
        parent: String,
        #[arg(long, value_name = "TEXT")]
        body: String,
    },

    /// Edit an update
    Edit {
        #[arg(long, value_name = "UPDATE_ID")]
        id: String,
        #[arg(long, value_name = "TEXT")]
        body: String,
    },

    /// Delete an update
    Delete {
        #[arg(value_name = "UPDATE_ID")]
        id: String,
    },
}

#[tokio::main]
async fn main() {
    if let Err(e) = run().await {
        eprintln!("error: {}", e);
        process::exit(1);
    }
}

async fn run() -> Result<()> {
    let cli = Cli::parse();

    match &cli.command {
        Commands::Auth => run_auth().await?,
        Commands::Me => {
            let token = config::resolve_token(cli.token.as_deref())?;
            run_me(&token).await?;
        }
        Commands::Usage => {
            let token = config::resolve_token(cli.token.as_deref())?;
            run_usage(&token).await?;
        }
        Commands::Boards { sub } => {
            let token = config::resolve_token(cli.token.as_deref())?;
            run_boards(&token, sub).await?;
        }
        Commands::Items { sub } => {
            let token = config::resolve_token(cli.token.as_deref())?;
            run_items(&token, sub).await?;
        }
        Commands::Updates { sub } => {
            let token = config::resolve_token(cli.token.as_deref())?;
            run_updates(&token, sub).await?;
        }
    }
    Ok(())
}

async fn run_auth() -> Result<()> {
    println!("Monday.com API token setup");
    println!();
    println!("1. Open: {}", TOKEN_URL);
    println!("2. Create or copy your API token from the Developer / API section.");
    println!("3. Paste the token below (input is hidden).");
    println!();
    print!("Token: ");
    std::io::Write::flush(&mut std::io::stdout())?;
    let token = rpassword::read_password()?;
    let token = token.trim();
    if token.is_empty() {
        anyhow::bail!("Empty token, not saved.");
    }
    let path = config::Config::save_token(token)?;
    println!();
    println!("Token saved to: {}", path.display());
    println!("You can now run other commands. Try: monday me");
    Ok(())
}

async fn run_me(token: &str) -> Result<()> {
    let client = api::client::MondayClient::new(token.to_string());
    let me = client.me().await?;
    println!("id:   {}", me.id);
    println!("name: {}", me.name);
    Ok(())
}

async fn run_usage(token: &str) -> Result<()> {
    let client = api::client::MondayClient::new(token.to_string());
    let api = client.platform_api().await?;
    println!("Daily limit: {} (base) / {} (total)", api.daily_limit.base, api.daily_limit.total);
    if let Some(analytics) = &api.daily_analytics {
        if let Some(lu) = &analytics.last_updated {
            println!("Last updated: {}", lu);
        }
        if !analytics.by_day.is_empty() {
            println!("\nBy day:");
            for d in analytics.by_day.iter().take(10) {
                println!("  {}: {}", d.day, d.usage);
            }
        }
        if !analytics.by_user.is_empty() {
            println!("\nBy user:");
            for u in analytics.by_user.iter().take(10) {
                let name = u.user.as_ref().and_then(|x| x.name.as_ref()).map(String::as_str).unwrap_or("");
                println!("  {}: {}", name, u.usage);
            }
        }
    }
    Ok(())
}

async fn run_boards(token: &str, sub: &BoardsSub) -> Result<()> {
    let client = api::client::MondayClient::new(token.to_string());
    match sub {
        BoardsSub::List => {
            let boards = client.list_boards().await?;
            for b in &boards {
                println!("{}  {}", b.id, b.name);
            }
            if boards.is_empty() {
                println!("No boards found.");
            }
        }
        BoardsSub::Show { board_id } => {
            let board = client.get_board(board_id).await?;
            println!("id:   {}", board.id);
            println!("name: {}", board.name);
            println!("groups: {}", board.groups.len());
            for g in &board.groups {
                println!("  - {}  {}", g.id, g.title);
            }
            println!("columns: {}", board.columns.len());
            for c in &board.columns {
                println!("  - {}  {}  ({:?})", c.id, c.title, c.type_);
            }
        }
    }
    Ok(())
}

async fn run_items(token: &str, sub: &ItemsSub) -> Result<()> {
    let client = api::client::MondayClient::new(token.to_string());
    match sub {
        ItemsSub::List { board, limit } => {
            let mut cursor: Option<String> = None;
            let mut total: u32 = 0;
            let limit_val = limit.unwrap_or(500);
            loop {
                let page = client.list_items_page(board, cursor.as_deref()).await?;
                for item in &page.items {
                    total += 1;
                    let group = item.group.as_ref().map(|g| g.title.as_str()).unwrap_or("-");
                    println!("{}  {}  [{}]", item.id, item.name, group);
                }
                if page.items.is_empty() || total >= limit_val {
                    break;
                }
                cursor = page.cursor;
                if cursor.is_none() {
                    break;
                }
            }
            println!("\nTotal: {} items", total);
        }
        ItemsSub::Show { item_id } => {
            let item = client.get_item(item_id).await?;
            println!("id:   {}", item.id);
            println!("name: {}", item.name);
            if let Some(ref g) = item.group {
                println!("group: {}  {}", g.id, g.title);
            }
            println!("column values:");
            for cv in &item.column_values {
                let text = cv.text.as_deref().unwrap_or(cv.value.as_deref().unwrap_or("-"));
                println!("  {}: {}", cv.id, text);
            }
            if let Some(ref subitems) = item.subitems {
                println!("subitems: {}", subitems.len());
                for s in subitems.iter().take(20) {
                    println!("  - {}  {}", s.id, s.name);
                }
                if subitems.len() > 20 {
                    println!("  ... and {} more", subitems.len() - 20);
                }
            }
        }
        ItemsSub::Create {
            board,
            name,
            group,
            column_values,
        } => {
            let cv: serde_json::Value = serde_json::from_str(column_values)?;
            let item = client.create_item(board, name, group.as_deref(), &cv).await?;
            println!("Created item: {}  {}", item.id, item.name);
        }
        ItemsSub::Delete { item_id } => {
            let item = client.delete_item(item_id).await?;
            println!("Deleted: {}  {}", item.id, item.name);
        }
        ItemsSub::Column { sub: col_sub } => match col_sub {
            ColumnSub::Set {
                board,
                item,
                column,
                value,
            } => {
                let item = client
                    .change_simple_column_value(board, item, column, Some(value))
                    .await?;
                println!("Updated: {}  {}", item.id, item.name);
            }
            ColumnSub::Clear { board, item, column } => {
                let item = client
                    .change_simple_column_value(board, item, column, None)
                    .await?;
                println!("Cleared column: {}  {}", item.id, item.name);
            }
            ColumnSub::SetMultiple {
                board,
                item,
                column_values,
            } => {
                let cv: serde_json::Value = serde_json::from_str(column_values)?;
                let item = client.change_multiple_column_values(board, item, &cv).await?;
                println!("Updated: {}  {}", item.id, item.name);
            }
        },
        ItemsSub::CreateSubitem {
            parent,
            name,
            column_values,
        } => {
            let cv: serde_json::Value = serde_json::from_str(column_values)?;
            let item = client.create_subitem(parent, name, &cv).await?;
            println!("Created subitem: {}  {}", item.id, item.name);
        }
    }
    Ok(())
}

async fn run_updates(token: &str, sub: &UpdatesSub) -> Result<()> {
    let client = api::client::MondayClient::new(token.to_string());
    match sub {
        UpdatesSub::List { item, board } => {
            let updates = if let Some(item_id) = item {
                client.get_updates_by_item(item_id).await?
            } else if let Some(board_id) = board {
                client.get_updates_by_board(board_id).await?
            } else {
                anyhow::bail!("Specify --item <ITEM_ID> or --board <BOARD_ID>");
            };
            for u in &updates {
                let body = u.text_body.as_deref().or(u.body.as_deref()).unwrap_or("-");
                let preview = if body.len() > 60 { &body[..60] } else { body };
                println!("{}  {}  {}", u.id, u.created_at.as_deref().unwrap_or("-"), preview);
                for r in &u.replies {
                    let rbody = r.text_body.as_deref().or(r.body.as_deref()).unwrap_or("-");
                    let rpreview = if rbody.len() > 50 { &rbody[..50] } else { rbody };
                    println!("  -> {}  {}", r.id, rpreview);
                }
            }
            if updates.is_empty() {
                println!("No updates found.");
            }
        }
        UpdatesSub::Create { item, body } => {
            let u = client.create_update(Some(item), None, body).await?;
            println!("Created update: {}  {}", u.id, u.created_at.as_deref().unwrap_or("-"));
        }
        UpdatesSub::Reply { parent, body } => {
            let u = client.create_update(None, Some(parent), body).await?;
            println!("Created reply: {}  {}", u.id, u.created_at.as_deref().unwrap_or("-"));
        }
        UpdatesSub::Edit { id, body } => {
            let u = client.edit_update(id, body).await?;
            println!("Updated: {}  {}", u.id, u.body.as_deref().unwrap_or("-"));
        }
        UpdatesSub::Delete { id } => {
            let u = client.delete_update(id).await?;
            println!("Deleted update: {}", u.id);
        }
    }
    Ok(())
}
