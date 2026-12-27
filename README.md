# hr

[![Rust](https://github.com/hakoroboken/hr/actions/workflows/rust.yml/badge.svg)](https://github.com/hakoroboken/hr/actions/workflows/rust.yml)

ROS 2（ament_cmake）パッケージの `package.xml` と `CMakeLists.txt` を生成するCLIです。
ノード名を渡すと、ビルドに必要な記述と最小の `.cpp` まで生成します。

## 使い方

ワークスペースのルート、または `src` の中で実行します。

```
hr pkg my_pkg -n my_node
```

| オプション | 内容 |
| --- | --- |
| `-n`, `--node <NAME>...` | 作成するノード（複数可） |
| `-d`, `--dep <PACKAGE>...` | 追加の依存パッケージ（複数可、通常は不要） |
| `-l`, `--license <NAME>` | ライセンス。既定値は `Apache-2.0` |

- `rclcpp`、`geometry_msgs`、`std_msgs`、`sensor_msgs`、`nav_msgs`、`tf2_ros`、`calamaro_msgs` は必ず依存に入ります。
- `-n` を省略すると、`CMakeLists.txt` にノードのテンプレートがコメントで入ります。
- maintainerには `git config` の `user.name` と `user.email` を使います。
- `Eigen3`、`OpenCV`、`PCL` は、`package.xml` に対応するrosdepキーを書きます。

## 生成されるファイル

```
my_pkg/
├── CMakeLists.txt
├── package.xml
├── include/my_pkg/
└── src/my_node.cpp
```
