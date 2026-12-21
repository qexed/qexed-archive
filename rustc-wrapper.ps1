# rustc-wrapper.ps1

# 获取参数
$arguments = $args

# 记录日志
$logFile = "rustc_calls.log"
$timestamp = Get-Date -Format "yyyy-MM-dd HH:mm:ss"
"[$timestamp] rustc called with arguments: $arguments" | Out-File -Append -FilePath $logFile

# 调用真正的rustc
& rustc $arguments