## Tables

这是 [taylorotwell/tables](https://github.com/taylorotwell/tables) 的简体中文分支。菜单、提示和函数说明都是中文。`SUM`、`IF` 这类公式名保持英文，这样现有表格、CSV 和 MCP 都还能用。单元格里的日期和 `$` 货币格式仍按英文习惯显示。

Tables is a minimal, native spreadsheet app for macOS. It's like Apple Notes for Excel.

- Over 100 of the functions you already know, from `SUM` and `IF` to `XLOOKUP`.
- Currency, percent and date formats, text styles, and cell colors.
- Sorting, filling, and undo.
- CSV import and export.
- Tables kept on your Mac, or in Dropbox, iCloud Drive or any other folder you choose.
- A built-in MCP server, so you can modify tables from Claude or ChatGPT.

Tables is written in Rust with [Rune](https://github.com/anomalyco/rune).

<p align="center">
<picture>
<source media="(prefers-color-scheme: dark)" srcset="assets/screenshot-dark.png">
<img src="assets/screenshot-light.png" width="750" alt="Tables showing a monthly budget">
</picture>
</p>

## Installing Tables

上游的安装包仍是英文界面。这个分支要在 Apple 芯片的 Mac 上自己构建：

```bash
scripts/mac-app.sh
```

构建结果是 `dist/Tables.app`，拖进应用程序文件夹即可。

[Download Tables](https://github.com/taylorotwell/tables/releases/latest/download/Tables.zip) 下载到的是上游英文版。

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
