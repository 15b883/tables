# Tables

<p align="center">
<picture>
<source media="(prefers-color-scheme: dark)" srcset="assets/screenshot-dark.png">
<img src="assets/screenshot-light.png" width="1000" alt="Tables showing a monthly budget">
</picture>
</p>

## About Tables

Tables is a small, quick spreadsheet for the Mac. It is to Excel what Apple Notes is to Word.

- Over 100 of the functions you already know, from `SUM` and `IF` to `XLOOKUP`.
- Currency, percent and date formats, text styles and cell colors.
- Sorting, filling, and undo.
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
