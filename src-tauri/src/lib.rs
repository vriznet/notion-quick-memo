use serde::Deserialize;
use serde_json::json;
use std::path::PathBuf;

const NOTION_VERSION: &str = "2026-03-11";

#[derive(Deserialize)]
struct DatabaseResponse {
    data_sources: Vec<DataSourceSummary>,
}

#[derive(Deserialize)]
struct DataSourceSummary {
    id: String,
    name: String,
}

#[tauri::command]
async fn create_notion_page(
    title: String,
    content: String,
    api_key: Option<String>,
    database_id: Option<String>,
    data_source_id: Option<String>,
) -> Result<(), String> {
    let title = title.trim();

    if title.is_empty() {
        return Err("Title is required.".to_string());
    }

    load_dotenv_files();

    let api_key = config_value(api_key, "NOTION_API_KEY")?;
    let database_id = config_value(database_id, "NOTION_DATABASE_ID")?;
    let client = reqwest::Client::new();
    let data_source_id =
        data_source_id_for_database(&client, &api_key, &database_id, data_source_id).await?;

    let body = json!({
        "parent": {
            "type": "data_source_id",
            "data_source_id": data_source_id
        },
        "properties": {
            "Name": {
                "title": [
                    {
                        "text": {
                            "content": title
                        }
                    }
                ]
            }
        },
        "children": [
            {
                "object": "block",
                "type": "paragraph",
                "paragraph": {
                    "rich_text": rich_text_for(content.trim())
                }
            }
        ]
    });

    let response = client
        .post("https://api.notion.com/v1/pages")
        .bearer_auth(api_key)
        .header("Notion-Version", NOTION_VERSION)
        .json(&body)
        .send()
        .await
        .map_err(|error| format!("Could not reach Notion: {error}"))?;

    if response.status().is_success() {
        return Ok(());
    }

    let status = response.status();
    let message = response
        .text()
        .await
        .unwrap_or_else(|_| "No error details returned.".to_string());

    Err(format!("Notion returned {status}: {message}"))
}

async fn data_source_id_for_database(
    client: &reqwest::Client,
    api_key: &str,
    database_id: &str,
    configured_data_source_id: Option<String>,
) -> Result<String, String> {
    if let Some(data_source_id) = configured_data_source_id {
        let data_source_id = data_source_id.trim().to_string();
        if !data_source_id.is_empty() {
            return Ok(data_source_id);
        }
    }

    if let Ok(data_source_id) = std::env::var("NOTION_DATA_SOURCE_ID") {
        let data_source_id = data_source_id.trim().to_string();
        if !data_source_id.is_empty() {
            return Ok(data_source_id);
        }
    }

    let response = client
        .get(format!("https://api.notion.com/v1/databases/{database_id}"))
        .bearer_auth(api_key)
        .header("Notion-Version", NOTION_VERSION)
        .send()
        .await
        .map_err(|error| format!("Could not retrieve Notion database: {error}"))?;

    if !response.status().is_success() {
        let status = response.status();
        let message = response
            .text()
            .await
            .unwrap_or_else(|_| "No error details returned.".to_string());

        return Err(format!("Could not retrieve Notion database {status}: {message}"));
    }

    let database = response
        .json::<DatabaseResponse>()
        .await
        .map_err(|error| format!("Could not read Notion database response: {error}"))?;

    match database.data_sources.as_slice() {
        [data_source] => Ok(data_source.id.clone()),
        [] => Err("This Notion database has no data sources.".to_string()),
        data_sources => {
            let names = data_sources
                .iter()
                .map(|data_source| format!("{} ({})", data_source.name, data_source.id))
                .collect::<Vec<_>>()
                .join(", ");

            Err(format!(
                "This database has multiple data sources. Set NOTION_DATA_SOURCE_ID to one of: {names}"
            ))
        }
    }
}

fn load_dotenv_files() {
    for path in dotenv_paths() {
        let _ = dotenvy::from_path(path);
    }
}

fn dotenv_paths() -> Vec<PathBuf> {
    let mut paths = Vec::new();

    if let Ok(current_dir) = std::env::current_dir() {
        paths.push(current_dir.join(".env"));
    }

    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(exe_dir) = exe_path.parent() {
            paths.push(exe_dir.join(".env"));
        }
    }

    if let Some(home_dir) = std::env::var_os("HOME").map(PathBuf::from) {
        paths.push(
            home_dir
                .join("Library")
                .join("Application Support")
                .join("Notion Quick Memo")
                .join(".env"),
        );
        paths.push(
            home_dir
                .join("Library")
                .join("Application Support")
                .join("com.vriznet.notionquickmemo")
                .join(".env"),
        );
    }

    paths
}

fn config_value(value: Option<String>, env_name: &str) -> Result<String, String> {
    if let Some(value) = value {
        let value = value.trim().to_string();
        if !value.is_empty() {
            return Ok(value);
        }
    }

    std::env::var(env_name).map_err(|_| {
        format!("{env_name} is not set. Add it in Settings or configure the desktop .env file.")
    })
}

fn rich_text_for(content: &str) -> serde_json::Value {
    if content.is_empty() {
        json!([])
    } else {
        json!([
            {
                "type": "text",
                "text": {
                    "content": content
                }
            }
        ])
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![create_notion_page])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
