# Notion Quick Memo

A small macOS quick capture app built with Tauri v2, React, and TypeScript. It creates a new page in a Notion database with a `Name` title property and the memo content as the first paragraph block.

The same codebase also has an iOS target. On iOS, open **Set** in the app and enter your Notion API key, database ID, and data source ID on first launch.

## Setup

1. Install prerequisites:
   - Node.js
   - Rust
   - Tauri macOS prerequisites from the official Tauri setup guide
   - Xcode for iOS builds

2. Install dependencies:

   ```sh
   npm install
   ```

3. Create a local environment file:

   ```sh
   cp .env.example .env
   ```

4. Fill in `.env`:

   ```sh
   NOTION_API_KEY=secret_xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
   NOTION_DATABASE_ID=xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
   ```

   If the database has multiple data sources, also set:

   ```sh
   NOTION_DATA_SOURCE_ID=xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
   ```

   The app can find the data source automatically when the database only has one.

5. Make sure your Notion integration has access to the target database, and that the database has a title property named `Name`.

## Finding IDs

To find the target database in a large workspace, search by database title:

```sh
source .env
curl -X POST https://api.notion.com/v1/search \
  -H "Authorization: Bearer $NOTION_API_KEY" \
  -H "Notion-Version: 2026-03-11" \
  -H "Content-Type: application/json" \
  --data '{"query":"Your database title","filter":{"property":"object","value":"data_source"}}'
```

Copy the data source `id` into `NOTION_DATA_SOURCE_ID`, and copy `parent.database_id` into `NOTION_DATABASE_ID`.

If Notion says the database has multiple data sources, open the database in Notion, open its settings menu, choose **Manage data sources**, then copy the data source ID for the table you want and put it in `NOTION_DATA_SOURCE_ID`.

## Run

```sh
npm run tauri dev
```

## Build

```sh
npm run tauri build
```

For the built macOS app, put the same `.env` file here:

```sh
mkdir -p "$HOME/Library/Application Support/Notion Quick Memo"
cp .env "$HOME/Library/Application Support/Notion Quick Memo/.env"
```

The development app still reads `.env` from the project folder.

## iOS

The iOS target is generated under `src-tauri/gen/apple`.

Install the Rust iOS targets if needed:

```sh
rustup target add aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios
```

Run on an iOS simulator:

```sh
npm run tauri ios dev -- --target aarch64-sim
```

Build for an iOS simulator without code signing:

```sh
npm run tauri ios build -- --target aarch64-sim --debug --no-sign
```

Open the generated Xcode project:

```sh
npm run tauri ios build -- --open
```

For a real iPhone or App Store/TestFlight build, set your Apple development team in Xcode or in Tauri config, then build with signing enabled.

## Use

Enter a title and content, then click **Save** or press **Cmd+Enter**. After a successful save, the form clears and the app shows a success message.
