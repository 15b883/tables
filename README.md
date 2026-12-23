## Tables

Tables 是 macOS 上的原生轻量表格，像是给 Excel 用的备忘录。

- 一百多个熟悉的函数，从 `SUM`、`IF` 到 `XLOOKUP`。
- 货币、百分比和日期格式，以及文字样式、单元格颜色。
- 排序、填充和撤销。
- 导入、导出 CSV。
- 表格可以只放在这台 Mac 上，也可以放在 Dropbox、iCloud 云盘，或你选择的任意文件夹。
- 内置 MCP 服务，可以用 Claude 或 ChatGPT 修改表格。

Tables 使用 Rust 和 [Rune](https://github.com/anomalyco/rune) 编写。

<p align="center">
<picture>
<source media="(prefers-color-scheme: dark)" srcset="assets/screenshot-dark.png">
<img src="assets/screenshot-light.png" width="750" alt="Tables 打开一份月度预算">
</picture>
</p>

## 安装

下载 [Tables.dmg](https://github.com/15b883/tables/releases/latest/download/Tables.dmg)，打开后把 Tables 拖进“应用程序”文件夹。需要 Apple 芯片的 Mac。

这个安装包没有 Apple 公证。如果系统拦截，在“应用程序”里按住 Control 点 Tables，再选择“打开”。

也可以自己构建：

```bash
scripts/mac-app.sh
```

[上游安装包](https://github.com/taylorotwell/tables/releases/latest/download/Tables.zip) 仍是英文界面。

## 连接助手

Tables 支持 [MCP](https://modelcontextprotocol.io)。助手可以在你看着的时候读取、新建和编辑表格。Command-Z 会把助手的修改一步步撤销，助手不能删除表格。

添加到 Claude Code：

```bash
claude mcp add --scope user tables -- /Applications/Tables.app/Contents/MacOS/Tables mcp
```

添加到 Codex：

```bash
codex mcp add tables -- /Applications/Tables.app/Contents/MacOS/Tables mcp
```

然后可以说“做一张表，比较这三份报价”。Tables 如果没打开，会自己打开。

## 说明

本项目参考原项目 [taylorotwell/tables](https://github.com/taylorotwell/tables) 进行汉化。菜单、提示和函数说明为简体中文。公式名保持英文，以便兼容现有表格、CSV 和 MCP。单元格中的日期和 `$` 货币格式仍按英文习惯显示。
