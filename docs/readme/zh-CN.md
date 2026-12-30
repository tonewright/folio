<h1 align="center">Folio</h1>

<p align="center">看看 Unreal Engine 或 Unity 游戏里有什么：纹理、模型、材质和数据，再取出你需要的部分。</p>

<p align="center">
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/licence-MIT-d9c08a?labelColor=161920" alt="许可证：MIT"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-d9c08a?labelColor=161920" alt="Windows 10 和 11">
  <img src="https://img.shields.io/badge/Linux-x86__64-d9c08a?labelColor=161920" alt="Linux">
  <img src="https://img.shields.io/badge/Unreal%20Engine-4%20%7C%205-d9c08a?labelColor=161920" alt="Unreal Engine 4 和 5">
  <img src="https://img.shields.io/badge/Unity-2019%2B-d9c08a?labelColor=161920" alt="Unity 2019 或更高版本">
</p>

<p align="center">
  <a href="../../README.md">English</a> ·
  简体中文 ·
  <a href="ko.md">한국어</a> ·
  <a href="ja.md">日本語</a> ·
  <a href="de.md">Deutsch</a> ·
  <a href="fr.md">Français</a> ·
  <a href="es.md">Español</a> ·
  <a href="uk.md">Українська</a>
</p>

![在 Folio 中可以转动的上釉瓶子，旁边是它所在的文件夹](../images/zh-CN/model.webp)

- 按文件夹浏览游戏的全部文件，并显示缩略图，即使文件多达数十万个。
- 边输入边查找任何文件。
- 转动带纹理的模型，播放它的动画，查看材质、数据表和属性。
- 提取一个文件、一个文件夹或整个游戏：可以是图片、`.glb` 和 `.json`，也可以是原始文件。
- 查看补丁替换了哪些文件，以及它们之前的样子。

Folio 只读取文件。它从不修改游戏，也从不使用网络。

## 开始使用

1. 从[最新版本](https://github.com/tonewright/folio/releases/latest)下载 Folio 并解压：Windows 用 `Folio-*-windows.zip`，Linux 用 `Folio-*-linux.tar.gz`。
2. 退出游戏。Folio 不会读取正在运行的游戏。
3. 启动 `Folio.exe`（Linux 上是 `folio`）并选择你的游戏。如果没有列出，请[添加它](#添加游戏)。
4. 在左侧选择文件夹，然后选择文件。

> [!NOTE]
> Folio 没有签名，因此首次启动前 Windows 可能会发出警告。发布页面说明了该怎么做（英文）。

Folio 启动时会打开上次的游戏。在右上角可以选择其他游戏。

在 Windows 上，Folio 需要 [WebView2](https://developer.microsoft.com/microsoft-edge/webview2)，Windows 11 已经自带。在 Linux 上需要 [WebKitGTK 4.1](https://webkitgtk.org)：Debian 12、Ubuntu 22.04 及更高版本的软件包是 `libwebkit2gtk-4.1-0`，Fedora 是 `webkit2gtk4.1`，Arch 是 `webkit2gtk-4.1`。

## 浏览

![一个文件夹中的文件及其缩略图](../images/zh-CN/browse.webp)

**文件夹** 显示游戏实际加载的文件。**归档** 显示每个归档中的内容，包括已被补丁替换的文件。开始玩游戏之前，请在那里选择 **关闭归档**。

| 文件 | 你会看到 |
| :--- | :--- |
| 纹理 | 最宽 4096 像素的图片，可以看整体或单个通道 |
| 模型 | 可以转动的形状：带纹理、纯色、线框或法线 |
| 动画 | 在适合它的模型上播放。要查看某个模型的动画，请在模型下方选择 **查找动画** |
| 材质 | 它的纹理、颜色、数值和开关，以及父材质 |
| 数据表 | 可以筛选的行 |
| 其他任何资产 | 可以搜索的属性，以及它引用的文件 |
| 文本或图片 | 完整的文件：不超过 32 MB 的文本，以及 `.png` 等图片 |
| 任何文件 | 它的字节 |

点击金色的名称，会打开它所指的文件。

<table>
  <tr>
    <td width="50%"><img src="../images/zh-CN/material.webp" alt="一个材质及其纹理、颜色和数值"></td>
    <td width="50%"><img src="../images/zh-CN/table.webp" alt="一个数据表，各行链接到纹理"></td>
  </tr>
</table>

| 想要做什么 | 怎么做 |
| :--- | :--- |
| 在所有位置查找文件 | 直接输入，按 **Enter** 打开第一个结果 |
| 同时搜索文件、游戏和页面 | **Ctrl+K** |
| 在打开的文件中查找 | **Ctrl+F** |
| 打开下一个或上一个文件 | **↓** 和 **↑** |
| 后退和前进 | **Alt+←** 和 **Alt+→** |
| 转动、移动或拉近模型 | 拖动、按住 **Shift** 拖动，或滚动滚轮 |
| 选择多个文件 | 按住 **Ctrl** 或 **Shift** 点击，或按 **Ctrl+A** |
| 调整窗格宽度 | 拖动旁边的分隔线。双击分隔线可恢复默认宽度 |
| 离开搜索、选择或文件 | **Escape** |

## 提取文件

![队列中等待的文件和文件夹，以及保存位置](../images/zh-CN/queue.webp)

1. 右键点击文件、文件夹或归档。你也可以先选择多个文件。
2. 选择 **提取**，或选择 **加入队列** 以收集更多文件。队列是左侧边缘的第三个按钮。
3. 选择保存位置和格式，然后选择 **提取**。提取时你可以继续浏览。

| 格式 | 你会得到 |
| :--- | :--- |
| **可直接使用** | 纹理为 `.png` 或 `.dds`，模型为带骨骼和颜色纹理的 `.glb`，其余为 `.json` |
| **原始文件** | 游戏自己的文件，没有改动 |

文件会保留在游戏中的文件夹结构，并替换所选文件夹中的同名文件。声音、动画和表情形状不会转换。如果某个文件无法转换，你会得到它的原始文件，Folio 也会说明原因。

## 插件

![纹理旁边的插件面板，显示其哈希值](../images/zh-CN/plugin.webp)

插件会在已打开的文件旁边添加一个面板。第一个插件 [哈希值](../../plugins/hashes) 显示模组用来识别纹理或模型的哈希值。可以从[最新版本](https://github.com/tonewright/folio/releases/latest)下载。

1. 将 `.folioplugin` 文件拖放到 Folio 窗口，或在**设置**中选择**添加插件**。
2. 查看插件可以读取什么，然后选择**添加插件**。
3. 打开一个文件，在右上角的**插件**中选择插件。一次只显示一个面板。

插件只能读取你允许的内容。它无法联网、更改文件或查看你的密钥。Folio 不会核实它的作者。

你可以用几行 JavaScript [编写自己的插件](../PLUGINS.md)（英文）。

## 添加游戏

Folio 会在 Steam、Epic Games 和库洛启动器所记录的位置，以及每个磁盘根目录的 `Games` 文件夹中，自动查找《鸣潮》（Wuthering Waves）、Neverness to Everness、Silver Palace 和《绝区零》（Zenless Zone Zero）。对于其他游戏，请选择 **添加游戏**：

| 设置 | 填写内容 |
| :--- | :--- |
| **归档文件夹** | 存放游戏 `.pak` 或 `.utoc` 文件的文件夹，通常是 `Content\Paks`。对于 Unity 游戏，则是名称以 `_Data` 结尾的文件夹。其中的子文件夹也会读取。 |
| **引擎预设** | Unreal Engine 游戏保留第一项即可，除非你的游戏是《鸣潮》，或它的文件打不开。Unity 游戏请选择 **Unity 2019 或更高版本**。 |
| **AES 密钥文件** | 游戏的密钥，仅在文件已加密时需要。 |
| **属性映射** | 适用于这个游戏版本的 `.usmap` 文件。大多数 Unreal Engine 5 游戏都需要。 |
| **密钥文件** | 仅限 Unity：如果游戏打乱了归档数据（例如《绝区零》），这里填写以十六进制写有置换表的 `.txt` 文件。 |
| **类型布局** | 仅限 Unity：写有每种类型字段的 `.txt` 文件，只有少数未包含它们的游戏才需要。 |
| **游戏进程** | 游戏的 `.exe` 文件名，让 Folio 知道游戏何时在运行。 |

对于《鸣潮》，请依次添加两个文件夹：`Client\Content` 和 `Client\Saved\Resources`。第二个文件夹存放游戏的更新。

### 密钥

Folio 不附带密钥，也不会下载密钥。请使用你自己的文件：

- `.json`，采用 FModel 能读取的格式。
- `.txt` 或 `.keys`，每行一个由 64 位十六进制数字组成的密钥。

Folio 只记住文件的位置，从不保存其中的内容。

## 遇到问题

| 你看到 | 怎么办 |
| :--- | :--- |
| 归档旁边显示 **已锁定** | 它需要密钥。游戏更新后，请获取新的密钥文件，然后重新打开游戏。 |
| Folio 要求你退出游戏 | 游戏运行时它不会读取任何内容。如果你刚刚退出，请稍等片刻。 |
| 模型或属性打不开 | 添加适用于这个游戏版本的 **属性映射**，或尝试其他 **引擎预设**。 |
| 模型未安装 | 游戏还没有下载这一部分。 |
| 模型看起来偏白或单调 | Folio 显示模型的颜色纹理，不显示游戏添加的效果。 |
| 游戏很新，或改动很大 | 它可能使用了 Folio 无法读取的自有格式。[请告诉我们](https://github.com/tonewright/folio/issues/new/choose)。 |
| 出现其他问题 | 选择**详细信息**，再选择**复制详细信息**，然后[告诉我们](https://github.com/tonewright/folio/issues/new/choose)。 |

## 语言

Folio 支持英语、中文、韩语、日语、德语、法语、西班牙语和乌克兰语。请在 **设置** 中选择你的语言。这些翻译尚未经母语者检查，欢迎[指正](../../CONTRIBUTING.md#translate)。

## 参与

[CONTRIBUTING](../../CONTRIBUTING.md) 说明如何构建和修改 Folio，[ARCHITECTURE](../ARCHITECTURE.md) 说明它的结构，[CHANGELOG](../../CHANGELOG.md) 列出新变化。所有人都应遵守[行为准则](https://github.com/tonewright/.github/blob/main/CODE_OF_CONDUCT.md)。这些页面为英文。

## 许可证

Folio 自己的代码采用 [MIT 许可证](../../LICENSE)。构建出的 Folio 包含采用 GPL-3.0-or-later 的库，因此分发它需要遵守 GPL。详情见 [NOTICES](../../NOTICES.md)。

Unreal Engine 是 Epic Games 的商标，Unity 是 Unity Technologies 的商标。Folio 与这两家公司以及它所读取游戏的工作室均无关联。请只用它打开你有权打开的文件。
