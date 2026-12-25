# Path Provider

English · [简体中文](https://github.com/maui-rs/path_provider/blob/main/README-ZH.md)

Find application and user directories in [MAUI](https://maui.rs). Choose a location by purpose and let the platform supply its path.

## Getting started

Run this command in your MAUI project directory.

```sh
maui add path_provider
```

## Usage

Use `cx.service` in a MAUI view to obtain the plugin service. The snippet uses the application context `cx`.

```rust
use path_provider::{Directory, PathProvider};

let paths = cx.service::<PathProvider>().expect("path_provider");
let cache = paths.cache().await?;
let documents = paths.documents().await?;
if let Some(downloads) = paths.find(Directory::Downloads).await? {
    println!("{}", downloads.display());
}
```

On Web, `find(Directory::Downloads)` returns `None`. The browser chooses where downloads are saved. Directory lookups that require origin-private storage fail when it is unavailable.

## Platforms and configuration

This plugin supports Android, iOS, macOS, tvOS, watchOS, Windows, Linux, FreeBSD, HarmonyOS, Web and WeChat Mini Programs.

Use `require` for a mandatory directory, `find` for an optional location and `directories` for multiple storage volumes. Keep user documents out of temporary and cache directories.

- Android exposes external files and cache locations through `Directory::ExternalFiles` and `Directory::ExternalCache`. Use `Storage` to choose a media type.
- Apple platforms expose the Library directory. App Group containers require the matching entitlement.
- Windows accepts a Known Folder GUID. Linux and FreeBSD use XDG locations. Call `scoped` to give your desktop app a stable directory name.
- Web paths such as `opfs:/cache` address origin-private storage. WeChat paths refer to its sandbox. Use the platform filesystem or `file_manager` to read them.
