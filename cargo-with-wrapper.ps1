# monitor-build.ps1

# 设置临时环境变量
$env:RUSTC_WRAPPER = ".\rustc-wrapper.ps1"

# 运行cargo，并传递所有参数给cargo
cargo @args

# 移除环境变量（可选，因为脚本结束后环境变量不会影响父Shell）
Remove-Item Env:RUSTC_WRAPPER