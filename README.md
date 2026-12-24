# JSON 文本工具

> 原生、轻量的 macOS JSON 编辑器，使用 Rust 与 egui 构建。

A native, lightweight JSON text editor for macOS built with Rust and egui.
No Electron, no web view, no telemetry, no network access — everything stays on your Mac.

![JSON 文本工具](assets/screenshot.png)

## 功能

### 编辑与查看

- **多标签页**：每个标签独立保存文本、解析结果和折叠状态。关闭最后一个标签会回到空白的「标签 1」。
- **文件打开与保存**：从 Finder 打开 `.json` 文件时，标签显示文件名。再次打开同一文件会切回已有标签。
- **行号**：左侧常显行号，软换行续行不重复编号，只绘制可见行。
- **代码折叠**：格式化后，行号栏为多行对象和数组显示折叠箭头；可单独折叠或一键全部折叠 / 展开，收起后显示单行摘要。
- **只读折叠视图**：折叠后的摘要视图不可编辑；复制、搜索和压缩始终使用完整原文。
- **错误定位**：无效 JSON 显示行、列信息，格式化失败不会覆盖原文。

### JSON 工具

- **格式化**：使用两个空格缩进，保持字段顺序。自动识别单引号字符串和尾随逗号，格式化与压缩输出标准 JSON。
- **压缩**：原地压缩为单行 JSON，不改变字段顺序。
- **复制 / 压缩复制**：原样复制全文，或复制去除无意义空白后的单行 JSON，不修改编辑区。
- **转义 / 去转义**：在原始文本和带外层双引号的 JSON 字符串字面量之间转换，支持换行、制表符、引号、反斜杠和 Unicode。
- **重复键**：格式化、压缩和压缩复制按原顺序保留同名字段及各自的值。

### 搜索与替换

- `⌘F` 打开搜索，`⌘H` 展开替换；搜索框以浮层显示在编辑区右上角，不占布局高度。
- 纯文本匹配，支持大小写敏感切换、循环导航、替换当前和全部替换。
- 搜索时临时显示完整文本并保留折叠状态，关闭后恢复折叠视图。

### 原生与隐私

- 使用 macOS 系统字体（Hiragino Sans GB、Menlo），不打包额外字体。
- 所有解析、格式化和搜索都在本地完成，不上传任何内容。
- 支持嵌套对象和数组、中文、Emoji、Unicode，以及超出 64 位范围的 JSON 数字。

## 截图

### 搜索与替换

![搜索与替换](assets/search.png)

## 下载与安装

从 [Releases](https://github.com/dhshenc/json-text-tool/releases/latest) 下载最新版本：

1. 下载 `JSON-Text-Tool-*-arm64.zip`（当前仅支持 Apple Silicon）。
2. 解压后，将 `JSON Text Tool.app` 拖入「应用程序」。
3. 首次启动请右键点击应用并选择「打开」；如果仍被拦截，请到「系统设置 → 隐私与安全性」选择「仍要打开」。

当前版本未使用 Apple Developer ID 签名和公证，仅做 ad-hoc 签名，因此首次启动仍可能触发 Gatekeeper 提示。应用完全在本地运行，不联网，也不会上传任何内容。

如果提示「已损坏，无法打开」，通常是下载或解压后签名校验失败。发布包已做 ad-hoc 签名；仍遇到时可在终端执行一次：

```bash
xattr -cr "/Applications/JSON Text Tool.app"
```

然后重新打开应用。

## 快捷键

| 功能 | 快捷键 |
|---|---|
| 新建 / 关闭当前标签 | `⌘T` / `⌘W` |
| 保存当前标签 | `⌘S` |
| 上一个 / 下一个标签 | `⌘⇧[` / `⌘⇧]` |
| 格式化 | `⌘⇧F` |
| 压缩为单行 | `⌘⌥M` |
| 复制全文 / 压缩复制 | `⌘⌥C` / `⌘⌥⇧C` |
| 转义 / 去转义 | `⌘⌥E` / `⌘⌥U` |
| 全部折叠 / 展开 | `⌘⌥[` / `⌘⌥]` |
| 搜索 / 搜索并替换 | `⌘F` / `⌘H` |
| 下一个 / 上一个匹配 | `⌘G` 或 Enter / `⌘⇧G` 或 Shift+Enter |
| 关闭搜索栏 | `Esc` |

搜索为纯文本匹配，不支持正则、全词匹配或替换表达式；编辑器原有的 `⌘C` 选区复制保持不变。

## 环境要求

- macOS（当前在 macOS 15 上开发与验证）
- Rust 工具链（`rustc`、`cargo`）
- 构建 `.app` 时需要 `cargo-bundle`

可通过 Homebrew 安装 Rust：

```bash
brew install rust
cargo install cargo-bundle --version 0.6.1 --locked
```

## 从源码运行

```bash
cargo run
```

## 测试与静态检查

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## 构建 macOS 应用

```bash
sh macos/bundle.sh
open "target/release/bundle/osx/JSON Text Tool.app"
```

生成的应用位于：

```text
target/release/bundle/osx/JSON Text Tool.app
```

脚本在应用包中登记 `.json` 文件关联并完成 ad-hoc 签名。分发时用 `ditto -c -k --keepParent --norsrc` 打包，保留应用目录结构。

## 使用说明

1. 启动应用，粘贴或输入 JSON 文本。也可以在 Finder 中右键点击 `.json` 文件，选择「打开方式 → JSON Text Tool」，读取 UTF-8 文本。
2. 按 `⌘⇧F` 格式化，或使用工具栏按钮。
3. 格式化后，点击行号栏箭头折叠对象 / 数组；折叠视图只读。
4. 按 `⌘F` 搜索，`⌘H` 搜索并替换；`Esc` 关闭搜索。
5. 点击「保存」或按 `⌘S` 写回原文件。临时标签首次保存时可以选择目录与文件名。

正常退出时自动保存所有打开的标签页。下次启动会恢复原文、当前标签页和折叠状态，包括未写完的 JSON。会话文件位于 `~/Library/Application Support/io.github.dhshenc.json-text-tool/session.json`。

## 已知限制

- 搜索不支持正则表达式、全词匹配或替换表达式。
- 折叠区域在格式化后生成；继续编辑会重建或清除过期区域。
- 折叠视图按只读处理，避免摘要文本与原文的字节位置混用。

## 设计与性能

- 单栏编辑器占满窗口，行号栏和折叠箭头由同一份文本布局驱动，不维护第二份文本。
- 格式化先校验语法，再调整字符串外的空白，保留原始字段顺序和数字精度。
- 搜索匹配按标签、文本版本和查询条件缓存，导航不重复扫描全文。
- 行号复用 egui 行布局并只绘制可见行；折叠区域按格式化后的文本一次性扫描。
- Release 构建使用 `opt-level = "z"`、fat LTO、单 codegen unit、`panic = "abort"` 和符号裁剪，本地 `.app` 约 3 MB。

## 项目结构

| 路径 | 说明 |
|---|---|
| `src/json.rs` | JSON 解析、重复键保留、格式化、压缩、转义与错误类型 |
| `src/search.rs` | 纯文本匹配、大小写映射和范围替换 |
| `src/shortcuts.rs` | 快捷键映射和输入消费 |
| `src/folding.rs` | 对象 / 数组区域扫描、折叠状态和只读摘要视图 |
| `src/editor.rs` | 编辑器选区、匹配滚动、行号缓存、折叠箭头与可见行绘制 |
| `src/workspace.rs` | 单个标签的编辑文本、文本版本和当前文档 |
| `src/tabs.rs` | 标签编号、活动标签、新增切换关闭及工作区隔离 |
| `src/fonts.rs` | macOS 中文与等宽字体加载 |
| `src/app.rs` | 工具栏、单栏编辑器、搜索浮层、剪贴板与状态栏 |
| `src/session.rs` | 本地会话保存与恢复 |
| `src/documents.rs`、`macos/open_documents.m` | Finder 文件打开与原生保存 |
| `macos/bundle.sh` | 应用打包、文件关联和 ad-hoc 签名 |

## 贡献

欢迎提交 Issue 和 Pull Request。提交前请确保以下命令通过：

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

CI 会在 macOS 上运行同样的检查。

## 许可证

本项目使用 [MIT License](LICENSE) 开源。
