# image-meta-cli

ディレクトリ内の画像ファイルのメタデータを一括取得するRust製CLIツール

## 使い方
cargo run -- <ディレクトリパス>

## 出力例
```
filename             width    height   filesize(KB)
--------------------------------------------
sample1.jpg          1920     1080     55 KB
sample2.jpg          1280     720      25 KB
sample3.jpg          800      600      13 KB
合計: 3 ファイル
```

## 使用クレート
- image: 画像の解像度取得
- walkdir: ディレクトリの再帰走査

## 学んだこと
- 外部クレートの導入
- structによるデータ設計
- Option型の扱い
- イテレータとパターンマッチ