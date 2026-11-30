# src/README.md — file_directory_copier 内部構成

本ドキュメントは `src/` 内のモジュール構成と公開APIの概要を説明します。

## モジュールの役割

| モジュール | 公開 | 役割 |
|---|---|---|
| `lib.rs` | - | クレートルートの再エクスポートのみ。処理は持たない。 |
| `file_copier.rs` | `pub` | `FileCopier`（単一ファイルの非同期コピー・移動）。 |
| `directory_copier.rs` | `pub` | `DirectoryCopier`（ディレクトリの非同期再帰コピー・移動）。 |
| `filtered_directory_copier.rs` | `pub` | `FilteredDirectoryCopier`（除外設定付きの非同期コピー・移動）。 |
| `options.rs` | `pub` | `FilteredDirectoryOptions`（除外正規表現の設定）。 |
| `error.rs` | `pub(crate)` | `std::io::Error` のメッセージ付与ヘルパー群。 |
| `asynchronous/mod.rs` | `pub(crate)` | 一時パス生成、バックアップ方式の置き換え、後始末など非同期共通コア。 |
| `asynchronous/file.rs` | `pub(crate)` | ファイル単位の非同期コピー・移動の実装（`tokio::fs`）。 |
| `asynchronous/directory.rs` | `pub(crate)` | ディレクトリツリーの非同期コピー・移動と除外判定の実装。 |

## 構造体の概要

### `FileCopier`
- 生成: `FileCopier::new(file_path, dir_path)`
  - `file_path`: コピー元ファイル
  - `dir_path`: 出力先ディレクトリ（コピー先ファイル名はコピー元と同じ）
- メソッド:
  - `copy_async(&self) -> impl Future<Output = io::Result<()>>`: 元ファイルを残して非同期コピー。
  - `move_file_async(&self) -> impl Future<Output = io::Result<()>>`: 非同期コピー後に元ファイルを削除。

### `DirectoryCopier`
- 生成: `DirectoryCopier::new(dir_path, dest_path)`
  - `dir_path`: コピー元ディレクトリ
  - `dest_path`: コピー後のディレクトリそのもの（親は自動作成）
- メソッド:
  - `copy_async(&self) -> impl Future<Output = io::Result<()>>`: 元ディレクトリを残して非同期コピー。
  - `move_dir_async(&self) -> impl Future<Output = io::Result<()>>`: 非同期コピー後に元ディレクトリを削除。

### `FilteredDirectoryCopier`
- 生成:
  - `FilteredDirectoryCopier::new(dir_path, dest_path)`
  - `FilteredDirectoryCopier::new_with(dir_path, dest_path, options)`
- メソッド（メソッドチェーンで除外設定を追加）:
  - `exclude_file(self, pattern) -> io::Result<Self>`: ファイル名の除外パターンを追加。
  - `exclude_dir(self, pattern) -> io::Result<Self>`: ディレクトリ名の除外パターンを追加。
  - `copy_async(&self)` / `move_dir_async(&self)`: 除外設定に従った非同期コピー・移動。

### `FilteredDirectoryOptions`
- `new()` / `Default`: パターンなしの初期状態。
- `add_exclude_file(self, pattern) -> io::Result<Self>`
- `add_exclude_dir(self, pattern) -> io::Result<Self>`
- `file_patterns()` / `dir_patterns()`: コンパイル済み正規表現の読み取り専用アクセサ。

## 使用例

### FileCopier

```rust
use std::path::PathBuf;

use file_directory_copier::FileCopier;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    // data/report.txt -> backup/report.txt
    FileCopier::new(PathBuf::from("data/report.txt"), PathBuf::from("backup"))
        .copy_async()
        .await?;
    Ok(())
}
```

### DirectoryCopier

```rust
use std::path::PathBuf;

use file_directory_copier::DirectoryCopier;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    // project/ -> backup/project/
    DirectoryCopier::new(PathBuf::from("project"), PathBuf::from("backup/project"))
        .move_dir_async()
        .await?;
    Ok(())
}
```

### FilteredDirectoryCopier と除外設定

```rust
use std::path::PathBuf;

use file_directory_copier::FilteredDirectoryCopier;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    FilteredDirectoryCopier::new(PathBuf::from("project"), PathBuf::from("backup/project"))
        .exclude_file(r"\.log$")?   // *.log ファイルを除外
        .exclude_dir(r"^target$")?  // target/ とその配下を除外
        .exclude_dir(r"^\.git$")?   // .git/ とその配下を除外
        .copy_async()
        .await?;
    Ok(())
}
```

## コピーと移動の違い

- `copy_async` 系: 元データを保持したまま出力先に反映する。
- `move_file_async` / `move_dir_async`: 非同期コピーと最終出力先へのリネームが成功した**後**に元データを削除する。
  - 元データの削除に失敗した場合はエラーを返し、**すでに確定した出力先は維持される**。

## 一時ファイル・一時ディレクトリの動作

1. 出力先の親ディレクトリを作成する。
2. 同名の古い一時データ（`.temp` / `_temp`）があれば削除する。
   - 種類が想定と異なる場合はエラーとして処理を続行しない。
3. 一時パスにコピーする。
4. 成功を確認してから、既存の出力先をバックアップパス（`__backup_<pid>_<n>`）にリネームし、
   一時パスを正式な出力先にリネームする。
5. リネームが成功したらバックアップを削除する。
   - 一時パスのリネームに失敗した場合はバックアップを元の出力先に復元する。
   - 復元にも失敗した場合は、両方のエラー内容と対象パスをエラーメッセージに含める。
6. 移動処理の場合、最後に元データを削除する。

## Tokioランタイムの必要性

全公開メソッドは `async fn` であり、`await` するためにTokioランタイムが必要です。
テストは `#[tokio::test]`、実行可能ファイルは `#[tokio::main]` を使用します。
