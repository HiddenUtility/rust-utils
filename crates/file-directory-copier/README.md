# file_directory_copier

Rustでファイルおよびディレクトリを安全にコピー・移動する同期型ライブラリクレートです。

コピー途中でエラーが発生した場合でも、既存の出力データを可能な限り維持することを最優先とする設計です。すべてのコピーはまず一時パス（ファイルは `.temp`、ディレクトリは `_temp` 接尾辞）に書き込み、完了後にのみ最終出力先にリネームして反映します。

## 提供する3種類のオブジェクト

| オブジェクト | 役割 |
|---|---|
| `FileCopier` | 単一ファイルのコピー・移動 |
| `DirectoryCopier` | ディレクトリの再帰的なコピー・移動 |
| `FilteredDirectoryCopier` | 正規表現による除外設定が可能なディレクトリコピー・移動 |

## 特徴

- 全APIが同期処理（`std::fs` ベース）。非同期依存クレートなし。
- 既存の出力先はコピーが完全に成功するまで維持される（バックアップ方式の置き換え）。
- コピー失敗時は一時データを可能な限り削除し、元データと既存出力先を保持する。
- シンボリックリンクはリンクそのものをコピーし、リンク先を追跡しない（循環参照の無限再帰を防止）。
- 除外正規表現は設定時に一度だけコンパイルされ、コピー処理中に再コンパイルしない。

## インストール

本ワークスペース内のクレートとして利用する場合は、`Cargo.toml` に以下を追加します。

```toml
[dependencies]
file_directory_copier = { path = "crates/file-directory-copier" }
```

## 基本的な使用例

単一ファイルのコピー：

```rust
use std::path::PathBuf;

use file_directory_copier::FileCopier;

fn main() -> std::io::Result<()> {
    FileCopier::new(PathBuf::from("data/report.txt"), PathBuf::from("backup"))
        .copy()?;
    Ok(())
}
```

ディレクトリのコピー：

```rust
use std::path::PathBuf;

use file_directory_copier::DirectoryCopier;

fn main() -> std::io::Result<()> {
    DirectoryCopier::new(PathBuf::from("project"), PathBuf::from("backup/project"))
        .copy()?;
    Ok(())
}
```

除外設定付きディレクトリコピー：

```rust
use std::path::PathBuf;

use file_directory_copier::FilteredDirectoryCopier;

fn main() -> std::io::Result<()> {
    FilteredDirectoryCopier::new(PathBuf::from("project"), PathBuf::from("backup/project"))
        .exclude_file(r"\.log$")?
        .exclude_dir(r"^target$")?
        .exclude_dir(r"^\.git$")?
        .copy()?;
    Ok(())
}
```

モジュールごとの詳細な説明とサンプルは [`src/README.md`](src/README.md) を参照してください。

## ライセンス

MIT License
