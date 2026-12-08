# 交接

## 产品任务

用户在自己的 Windows 上关闭再打开 Defender，并且界面状态、备份和开机监视与实际选择一致。落地页要在下载前说明风险，并让监视任务的安装方式与程序一致。

## 已完成

- 关闭确认改成任务对话框：是/否决定是否关闭，勾选框决定关闭成功后是否安装开机监视。勾选状态写入 `%LOCALAPPDATA%\DefenderControl\watch.txt`，下次默认沿用。没有这个文件时仍默认安装，与原来的行为一致。关闭未成功时不安装也不删除监视任务。查询结果与选择不一致时，成功说明改为「已关闭，监视任务未按选择更新」。
- 「更多」里的关闭、开启、监视和 Windows 更新，在第一次状态读回之前，以及操作进行中，保持灰色。刷新和服务列表仍可点。
- 状态标题下：还没有快照时显示「正在读取状态」；实时保护和反病毒不一致且没有操作说明时，显示「实时保护和反病毒不一致」。
- 判定在 `app/src/logic.rs`：`watch_pref_from_text`、`watch_after_disable`、`menu_actions_enabled`、`status_hint`。界面接线在 `app/src/gui.rs`，偏好读写在 `app/src/lang.rs`。
- 落地页功能卡和工作原理改为「关闭确认时选择监视」，并修正第三步原先写的「开启时恢复全部默认值」。中文首屏和功能标题的逗号改为全角。

## 不要重做

- 不要把监视改回关闭成功后无条件安装。
- 不要在没有该服务自己的备份时，把关闭流程写下的 `Start=4` 当作原设置写回。
- 不要用 `schtasks` 输出的 UTF-8 解析判断监视任务是否存在；以查询退出码为准。
- 关闭 Defender 仍会降低安全性。这次只是把监视选择放到确认当下，没有改变压制本身。

## 验证

- `cargo test --manifest-path app/Cargo.toml`：15 通过。
- `cd landing && npx playwright test`：7 通过。下载仍在风险说明之后并指向 `/releases/latest`；功能卡含 “Chosen in the disable confirmation”；工作原理不再写 “restores every default”。
- `cd landing && npm run build`：通过。
- Win32 窗口和任务对话框没有在本环境执行。`cargo check --target x86_64-pc-windows-msvc` 仍会因 Cargo 1.83 无法解析 edition 2024 依赖而失败。

## 后续

- Windows 更新的计划任务是否真被禁用，成功判定仍只读服务 Start 和自动更新策略。需要在 Windows 上读回任务状态才能补上。
- 需要在 Windows 10 和 Windows 11 上走一遍：勾选与不勾选监视、取消对话框不改 `watch.txt`、部分开启时状态行、状态未返回时「更多」里的变更项为灰。
