# Path Provider

[English](https://github.com/maui-rs/path_provider/blob/main/README.md) · 简体中文

在 [MAUI](https://maui.rs) 中按用途获取应用目录和用户目录。

## 开始使用

在 MAUI 项目目录下运行以下命令：

```sh
maui add path_provider
```

## 用法

在视图中通过 `cx.service` 取得插件服务。以下代码使用 MAUI 的应用上下文 `cx`。

```rust
use path_provider::{Directory, PathProvider};

let paths = cx.service::<PathProvider>().expect("path_provider");
let cache = paths.cache().await?;
let documents = paths.documents().await?;
if let Some(downloads) = paths.find(Directory::Downloads).await? {
    println!("{}", downloads.display());
}
```

Web 端的下载位置由浏览器管理，`find(Directory::Downloads)` 返回 `None`。站点私有存储不可用时，依赖它的目录查询会返回错误。

## 平台与配置

支持 Android、iOS、macOS、tvOS、watchOS、Windows、Linux、FreeBSD、鸿蒙、Web 和微信小程序。

`require` 用于必需目录，`find` 用于可选目录，`directories` 可返回多个存储卷。需要长期保存的文档不要放在临时目录或缓存目录。

- Android 通过 `Directory::ExternalFiles` 和 `Directory::ExternalCache` 获取外部存储目录，可用 `Storage` 指定媒体类型。
- Apple 平台支持 Library 目录。访问 App Group 容器前要配置对应的授权。
- Windows 可按已知文件夹的 GUID 查询。Linux 和 FreeBSD 使用 XDG 目录。桌面应用可用 `scoped` 指定稳定的目录名。
- Web 返回 `opfs:/cache` 等站点私有存储路径，微信小程序返回沙箱路径。可通过平台文件接口或 `file_manager` 访问。
