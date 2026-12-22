<p align="center"><img src="assets/icon.png" width="160" alt="Tables Logo"></p>

<h1 align="center">Tables</h1>

<p align="center">
<picture>
<source media="(prefers-color-scheme: dark)" srcset="assets/screenshot-dark.png">
<img src="assets/screenshot-light.png" width="1000" alt="Tables showing a monthly budget">
</picture>
</p>

## About Tables

Tables is a small, quick spreadsheet for the Mac. It is to Excel what Apple Notes is to Word: open it, type, and it is saved. It keeps the parts of a spreadsheet people use every day:

- Over 100 of the functions you already know, from `SUM` and `IF` to `XLOOKUP`.
- Currency, percent and date formats, text styles and cell colors.
- Sorting, filling and undo.
- CSV import and export.
- Tables kept on your Mac, or in Dropbox, iCloud Drive or any other folder you choose.
- A built-in MCP server, so your agents can work in your tables with you.

Tables is written in Rust with [Rune](https://github.com/anomalyco/rune).

## Installing Tables

You need a Mac with Xcode's command line tools and [Rust](https://rustup.rs). Build the app, then move it to your Applications folder:

```bash
git clone https://github.com/taylorotwell/tables
cd tables

scripts/mac-app.sh
mv dist/Tables.app /Applications
```

## Connecting Your Agents

Tables speaks [MCP](https://modelcontextprotocol.io), so an agent can read, create and edit your tables while you watch. Command-Z takes back an agent's edits one step at a time, and agents can't delete a table.

To add Tables to Claude Code:

```bash
claude mcp add --scope user tables -- /Applications/Tables.app/Contents/MacOS/Tables mcp
```

To add Tables to Codex:

```bash
codex mcp add tables -- /Applications/Tables.app/Contents/MacOS/Tables mcp
```

Then ask for something like "Make a table comparing these three quotes". Tables opens by itself if it is closed.

## Syncing Your Tables

Click the button at the bottom of the sidebar and choose a drive or folder. Tables keeps one file per table there, and Dropbox, iCloud Drive or whichever service owns the folder carries them to your other Macs. If a table changes in two places at once, Tables keeps both versions.

## Developing Tables

```bash
cargo run
cargo test
```

The formula engine lives in `src/engine` and knows nothing about the interface. `scripts/web.sh` builds a browser version into `dist/web`.
