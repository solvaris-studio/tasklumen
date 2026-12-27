### Tasklumen in Simplified Chinese: the texts of the interface. The same names, marks and values as en-interface.ftl.
### The words of Windows in Simplified Chinese, and "你". A button says what happens when it is pressed.
### A message that is missing here is shown in English. A test makes sure that none is.
### U+2060, which cannot be seen, joins 占用 and 最多: a line never breaks inside them.

## Navigation and title bar

nav-now = 现在
nav-processes = 进程
nav-performance = 性能
nav-history = 应用历史记录
nav-startup = 启动应用
nav-users = 用户
nav-details = 详细信息
nav-services = 服务
nav-settings = 设置
nav-fold = 只显示图标
nav-unfold = 显示名称
search = 搜索进程
search-history = 搜索应用
search-startup = 搜索启动应用
search-users = 搜索用户
search-services = 搜索服务
search-settings = 搜索设置
search-short = 搜索
search-clear = 清除搜索
window-minimize = 最小化
window-maximize = 最大化
window-restore = 还原
window-close = 关闭
# The demo in a browser. The second stands after "was not saved:", as the reason.
demo-opens-window = 这是演示。在真实的电脑上，这里会打开另一个窗口。
demo-saves-nothing = 演示不保存文件。

## Resources. The same five words everywhere.

resource-processor = 处理器
resource-memory = 内存
resource-disk = 磁盘
resource-network = 网络
resource-graphics = 显卡

## Now

also = 另外：
now-others = 其他所有
now-free = 可用
now-recommended = 推荐
now-now = 现在
now-ago = { $seconds } 秒前
now-hour = 最近一小时，逐分钟
now-hour-event = { $time } { $title }，{ $length }
now-asked = 已请求。{ $app } 可能在等你回应。
now-closed = { $app } 已关闭。
evidence-open = 显示测量内容
evidence-title = 测量内容
evidence-reading = 测量项
evidence-value = 数值
evidence-limit = 界限
evidence-held = 持续
evidence-seconds = { $count } 秒
evidence-minutes = { $count } 分钟
evidence-hours = { $count } 小时

## The readings in this table.

evidence-processor = 处理器
evidence-interrupts = 硬件信号
evidence-one-part = 处理器的一部分
evidence-speed = 处理器速度
evidence-free = 可用内存
evidence-paging = 移到磁盘的内存
evidence-taken = 内存，含磁盘部分
evidence-grown = 它的内存增长
evidence-disk = 磁盘
evidence-latency = 每个请求的时间
evidence-space = 可用空间
evidence-graphics = 显卡
evidence-graphics-memory = 显存
evidence-down = 接收
evidence-up = 发送
evidence-resent = 重发的数据
evidence-work = 它的处理器占比
evidence-work-disk = 它的读写占比
evidence-opening = 正在打开的应用
evidence-hung = 没有响应

## The same, where Windows said it. They have no value and no limit.

evidence-offline = 未连接 Internet
evidence-restart = Windows 等待重启
evidence-update = Windows 正在安装更新
evidence-scan = Windows 安全中心正在扫描
evidence-warned = Windows 警告：内存不足
evidence-slowed = Windows 记录：电脑在降速
evidence-heat = Windows 记录：电脑过热

## The pictures on Now: their headings, and the words at a line.

chart-speed = 最近一分钟的速度
chart-network = 最近一分钟的网络
chart-network-loss = 最近一分钟重发的数据
chart-interrupts = 最近一分钟的硬件信号
chart-latency = 最近一分钟每个请求的时间
chart-graphics = 最近一分钟的显卡
chart-graphics-memory = 显存
chart-memory-over = { $app } 在 { $time }内的内存
chart-space = 驱动器 { $drive } 的可用空间
line-normal-speed = 正常速度
line-interrupts = 从这里起过多：{ $limit }
line-loss = 从这里起不稳定：{ $limit }
device-disk = 磁盘 { $drive }

## One minute is recorded

now-recording = 已录制 { $count }/{ $total } 秒
now-recording-stop = 停止
now-recording-show = 显示录制内容
now-recording-save = 另存为文件

## Cooling tips, the page behind the button of throttle-heat

cooling-title = 散热提示
cooling-surface = 把电脑放在坚硬平整的表面上，让空气能够进入。
cooling-vents = 清除通风口的灰尘。
cooling-fan = 检查风扇是否在转。
cooling-apps = 在电脑冷却前，关闭最忙的应用。

## Processes

processes-count = { $count } 个进程
processes-none = { $count } 个进程使用了 { $size } 内存。
processes-selected = { $count ->
    [one] { $app } 使用了 { $size } 内存。
   *[other] { $app } 在 { $count } 个进程中使用了 { $size } 内存。
}
processes-selected-one = { $name }（PID { $pid }）使用了 { $size } 内存。
processes-selected-many = { $count } 个应用共使用了 { $size } 内存。
processes-found = { $count ->
    [0] 没有与“{ $text }”匹配的内容。
   *[other] 有 { $count } 个进程与“{ $text }”匹配。
}
processes-hits = { $hits }/{ $total }
processes-show-all = 显示全部 { $count } 个进程
processes-ask-close = 请求关闭
processes-ask-close-many = 请求 { $count } 个应用关闭
processes-ask-none = 它没有可以关闭的窗口。
processes-ask-not = Tasklumen 无法请求这个应用关闭。
processes-end = 结束任务
processes-end-many = 结束 { $count } 个任务
processes-run = 运行新任务
processes-columns = 选择列
processes-part-of-windows = Windows 的一部分
processes-name = 名称
processes-group-apps = 应用
processes-group-background = 后台进程
processes-group-windows = Windows
processes-more = 另外 { $count } 个，每个都低于 { $size }
processes-shared = 驱动程序和共享内存
role-page = 页面
role-extension = 扩展
role-graphics = 图形
role-network = 网络
role-storage = 存储
role-audio = 声音
role-video = 视频
role-printing = 打印
role-crash-reports = 错误报告
role-helper = 辅助
processes-state-efficiency = 效率模式
processes-state-paused = 已暂停
processes-state-not-responding = 没有响应
processes-state-update = 正在安装更新

## The menu of a row, and the question before "End task"

menu-ask-close = 请求关闭
menu-end = 结束任务
menu-end-tree = 结束任务及其启动的所有内容
menu-efficiency-on = 打开效率模式
menu-efficiency-off = 关闭效率模式
menu-details = 显示详细信息
menu-file = 打开文件所在的位置
menu-copy = 复制名称和 PID
end-title = 结束 { $app }？
end-title-one = 结束 { $app }（PID { $pid }）？
end-title-many = 结束 { $count } 个任务？
end-text = 它将无法提示你保存。未保存的工作会丢失。
end-text-many = 它们将无法提示你保存。未保存的工作会丢失。
end-text-started = 它启动的所有内容也会结束，共 { $count } 个进程。它们将无法提示你保存。其中未保存的工作会丢失。
end-text-windows = 这是 Windows 的一部分。Windows 可能会停止工作或重启。
end-cancel = 取消
end-failed = 无法结束 { $app }。Windows 不允许。
efficiency-failed = 无法更改 { $app } 的效率模式。Windows 不允许。
file-failed = 无法显示 { $app } 的程序文件。

## A value that cannot be read: a dash, and these words on hover, on focus and for the screen reader

missing-title = 无法读取{ $reading }
missing-not-sampled = 正在测量
missing-not-supported = 在这台电脑上不可用
missing-needs-service = 需要 Tasklumen 服务
missing-access-denied = Windows 不允许
missing-source-failed = 无法读取
missing-paused = 为节能已暂停
missing-partial-title = 至少 { $value }
missing-partial = 无法读取 { $count } 个进程：{ $reason }

## Performance

range-minute = 1 分钟
range-ten-minutes = 10 分钟
range-hour = 1 小时
range-day = 24 小时
range-later = 更长的时间段将随最近 30 天的历史记录一起提供。
performance-stat = 最低 { $low }，平均 { $mean }，最高 { $high }
performance-busiest = 现在最忙的
performance-show-processes = 在“进程”中显示
performance-cores = { $cores } 个内核，每个两个线程
performance-cores-plain = { $cores } 个内核
performance-cores-fast = { $cores } 个性能核
performance-cores-efficient = { $cores } 个能效核
performance-cores-note = 柱上方的线是最近一分钟内的最高负载。
performance-nothing = 这段时间没有测量
performance-minute = 最近一分钟：{ $name }
performance-network-service = 哪个应用在使用网络，只有 Tasklumen 服务能显示。
performance-wifi = 显示 WLAN 的名称和信号
performance-map = 内存中有什么
performance-map-rest = 另外 { $count } 个
performance-map-free = 可用
performance-map-shared = 驱动程序，共享
fact-speed = 速度
fact-base-speed = 基准速度
fact-processes = 进程
fact-threads = 线程
fact-handles = 句柄
fact-uptime = 正常运行时间
fact-cache = L1、L2、L3 缓存
fact-temperature = 温度
fact-available = 可用
fact-cached = 已缓存
fact-committed = 已提交
fact-read-back = 从磁盘读回
fact-paged-pool = 分页缓冲池
fact-non-paged-pool = 非分页缓冲池
fact-slots = 已使用的插槽
fact-answer-time = 响应时间
fact-free-space = 可用空间
fact-type = 类型
fact-read = 读取
fact-written = 写入
fact-in-use = 使用中
fact-received = 已接收
fact-sent = 已发送
fact-link-speed = 连接速度
fact-adapter = 适配器
fact-ipv4 = IPv4 地址
fact-ipv6 = IPv6 地址
fact-graphics-memory = 显存
fact-fan = 风扇
fact-power = 电源

services-title = { $count } 个服务中有 { $running } 个正在运行。
services-is-running = { $name } 正在运行。
services-is-stopped = { $name } 已停止。
services-is-starting = { $name } 正在启动。
services-is-stopping = { $name } 正在停止。
services-is-paused = { $name } 已暂停。
services-count = { $count } 个服务
services-name = 名称
services-what = 作用
services-state = 状态
services-starts = 启动
services-pid = PID
services-start = 启动
services-stop = 停止
services-restart = 重新启动
services-reading = 正在读取服务…
services-failed = 无法读取服务。
services-unchanged = 这台电脑上没有任何更改。
services-no-pid = 没有 PID。这个服务没有运行。
services-no-description = 没有描述。这个服务的制造商没有写。
service-running = 正在运行
service-stopped = 已停止
service-starting = 正在启动…
service-stopping = 正在停止…
service-paused = 已暂停
service-pausing = 正在暂停…
service-resuming = 正在恢复…
service-start-automatic = 自动
service-start-delayed = 自动（延迟启动）
service-start-manual = 需要时
service-start-disabled = 已禁用

## What the service of Tasklumen does for an administrator (service.md 6, 7). { $name } is the name of a service or of an app.

admin-explain-title = 向 Windows 请求管理员权限？
# { $what } is admin-explain-service or admin-explain-startup.
admin-explain-text = { $what } Windows 现在会询问，在你退出 Tasklumen 之前只需一次。管理员权限有效期间，你帐户中的其他程序可能会通过 Tasklumen 使用它：完成后，请通过标题栏中的盾牌或图标菜单放弃它。在任何更改发生之前，你都会看到将要更改的内容。
admin-explain-go = 向 Windows 请求
admin-explain-service = 启动和停止服务需要管理员权限。
admin-explain-startup = 切换为所有用户启动的应用需要管理员权限。
admin-go-start = 启动
admin-go-stop = 停止
admin-go-restart = 重新启动
admin-go-enable = 启用
admin-go-disable = 禁用
admin-title-start = 启动 { $name }？
admin-title-stop = 停止 { $name }？
admin-title-restart = 重新启动 { $name }？
admin-title-enable = 让 { $name } 随 Windows 启动？
admin-title-disable = 不再让 { $name } 随 Windows 启动？
admin-text-start = Windows 也会启动它需要的服务。
admin-text-stop = 使用它的程序可能无法工作，直到它再次运行。
admin-text-restart = 使用它的程序可能会短暂停止工作。
admin-text-enable = 每个用户登录时都会启动这个应用。
admin-text-disable = 用户登录时不再启动这个应用。它仍然保持安装。
# { $names } are the names of services.
admin-also-start = 另外 { $count } 个服务会随之启动：{ $names }。
admin-also-stop = 有 { $count } 个服务需要它，会先停止：{ $names }。
admin-also-restart = 有 { $count } 个服务需要它。它们会先停止，之后再启动：{ $names }。
admin-names-more = { $names } 及另外 { $count } 个
admin-asking = 正在询问 Tasklumen 服务…
admin-approving = 正在等待管理员回答 Windows 的询问…
admin-acting-start = 正在启动 { $name }…
admin-acting-stop = 正在停止 { $name }…
admin-acting-restart = 正在重新启动 { $name }…
admin-acting-enable = 正在启用 { $name }…
admin-acting-disable = 正在禁用 { $name }…
admin-done-start = { $name } 已启动。
admin-done-stop = { $name } 已停止。
admin-done-restart = { $name } 已重新启动。
admin-done-enable = { $name } 将再次随 Windows 启动。
admin-done-disable = { $name } 不再随 Windows 启动。
admin-done-start-more = { $name } 及另外 { $count } 个服务已启动。
admin-done-stop-more = { $name } 及需要它的 { $count } 个服务已停止。
admin-done-restart-more = { $name } 及需要它的 { $count } 个服务已重新启动。
# { $why } is one of the reasons below.
admin-not-start = { $name } 未启动。{ $why }
admin-not-stop = { $name } 未停止。{ $why }
admin-not-restart = { $name } 未重新启动。{ $why }
admin-not-enable = { $name } 未启用。{ $why }
admin-not-disable = { $name } 未禁用。{ $why }
admin-why-error = Windows 返回了错误 { $code }。
admin-why-slow = 30 秒内没有完成。
admin-why-critical = 没有它 Windows 就会停止工作。
admin-why-protected = Windows 保护着它。
admin-why-core = 它是 Windows 的核心部分。
admin-why-security = 它保护着这台电脑。只有它自己的程序才能关闭它。
admin-why-self = 它是 Tasklumen 的一部分。
admin-why-hosts = 它的进程中还运行着其他服务。
admin-why-too-many = 需要它的服务太多。
admin-why-gone = 它已不存在。
admin-why-changed = 在此期间发生了变化。请查看列表后重试。
admin-why-acl = Windows 不允许，即使是管理员。
admin-why-unchecked = Tasklumen 无法检查它，所以不会动它。
admin-refused = Tasklumen 不会动 { $name }。{ $why }
admin-not-approved = 没有任何更改：没有管理员批准。
admin-missing-installed = 这需要通过 Tasklumen 服务获得管理员权限，而这台电脑上没有该服务。
admin-missing-copy = 这需要管理员权限，只有安装程序安装的 Tasklumen 副本才能请求。这个副本不能。
admin-no-answer = Tasklumen 服务没有回应。没有任何更改。
admin-grant-ended = 管理员的批准已结束。没有任何更改。
admin-expired = 询问已打开超过一分钟。没有任何更改。
admin-lost = 工作期间与 Tasklumen 服务的连接中断了。列表显示的是现在正在运行的内容。
# The shield in the title bar while an administrator has approved. It cannot be turned off.
admin-shield = 管理员
admin-give-up = 放弃
admin-shield-tip = 在退出之前，Tasklumen 可以以管理员身份操作。“放弃”会立即结束。
admin-tray = 在退出之前可以以管理员身份操作

startup-title = { $count ->
    [0] 没有应用随 Windows 启动。
   *[other] 有 { $count } 个应用随 Windows 启动。
}
startup-count = { $count } 个条目
startup-reading = 正在读取随 Windows 启动的应用…
startup-failed = 无法读取随 Windows 启动的应用。
startup-nothing = 没有应用随 Windows 启动。
startup-on = 随 Windows 启动
startup-off = 不启动
startup-starts-with = { $app } 随 Windows 启动
startup-asks = Windows 会请求批准
startup-name = 名称
startup-impact = 拖慢启动
startup-publisher = 发布者
startup-starts = 启动
startup-high = 高
startup-medium = 中
startup-low = 低
startup-is-on = 已启用
startup-is-off = 已禁用
startup-task = 计划任务
startup-package = 应用商店应用
startup-admin = 只有管理员才能切换这一项，而 Tasklumen 还不能请求管理员权限。
startup-in-settings = 应用商店应用在 Windows 设置的“应用”>“启动”中切换。
startup-is-task = 计划任务在任务计划程序中切换。
startup-unknown = Windows 没有说明这一项是否已启用。
startup-gone = { $app } 已不在 Windows 的列表中。请重新打开页面查看新列表。
startup-refused = 无法切换 { $app }。Windows 不允许。
startup-no-impact = 不知道它会让启动慢多少。
startup-no-publisher = 发布者未知。
users-title-you = { $name } 在 { $count } 个进程中使用了 { $size } 内存。
users-title-away = { $name } 已登录但不在，使用了 { $size } 内存。
users-title-other = { $name } 也已登录，使用了 { $size } 内存。
users-title-windows = Windows 和服务在 { $count } 个进程中使用了 { $size } 内存。
users-title-alone = 只有你登录了这台电脑。
users-session = 会话 { $id }
users-you = 你
users-disconnected = 已断开
users-windows = Windows 和服务
users-more = 另外 { $count } 个进程
users-name = 名称
users-signed-in = 登录时间
users-cpu = 处理器
users-memory = 内存
users-disk = 磁盘
users-network = 网络
users-disconnect = 断开连接
users-sign-out = 注销
users-later = 断开连接和注销将在以后的版本中提供。
users-no-signin = 无法读取登录时间。
users-no-cpu = 无法读取处理器使用情况。
users-no-disk = 无法读取磁盘使用情况。
users-no-net = 无法读取网络使用情况。
details-title = { $name }（PID { $pid }）使用了 { $size } 内存。
details-title-all = { $count } 个进程使用了 { $size } 内存。
details-none = 没有与“{ $filter }”匹配的进程。
details-name = 名称
details-pid = PID
details-status = 状态
details-user = 用户
details-cpu = 处理器
details-memory = 内存 (MB)
details-cpu-time = 处理器时间
details-running = 正在运行
details-suspended = 已挂起
details-not-responding = 没有响应
details-efficiency = 效率模式
details-no-user = 无法读取用户。
details-no-cpu = 无法读取处理器使用情况。
value-of = { $value }/{ $total }
value-per-second = 每秒 { $count }
value-active = 忙碌 { $pct }
value-uptime = { $days } 天 { $hours } 小时

## Settings, what the page says about its own file. The second one also stands on Now, above what is said about the history.

settings-unreadable = 无法读取设置文件，因此不会录制任何内容，也无法在此处更改设置。Tasklumen 会继续重试几秒钟，并在下次启动时再次重试。
settings-damaged = 设置文件已损坏，因此 Tasklumen 恢复使用默认设置。不录制的应用列表也已清空。

## Settings, the group History (system-surfaces.md 2.3). A change works at once; there is no "Save".

settings-history = 历史记录
settings-keep = 在这台电脑上保留历史记录
settings-keep-text = 应用名称及其使用情况。不含窗口标题和文件名。不会发送任何内容。
settings-keep-for = 保留时间
# $size: the size of the file, with its unit.
settings-keep-for-text = 文件现在为 { $size }。它没有加密：以你的帐户运行的程序可以读取它。
settings-keep-for-no-size = 它没有加密：以你的帐户运行的程序可以读取它。
settings-days = { $days } 天
settings-pause = 暂停历史记录
settings-pause-text = 在此之前不会录制任何内容。回顾中会显示一段空白。
settings-pause-hour = 1 小时
settings-pause-tomorrow = 直到明天
# { $time } is a time of day, such as 15:32.
settings-paused = 历史记录已暂停，直到 { $time }
settings-paused-tomorrow = 历史记录已暂停，直到明天
settings-go-on = 继续
settings-not-recorded = 不录制的应用
settings-not-recorded-none = 无。这类应用的使用情况只计入其他所有应用的总和，包括它之前的使用情况。
settings-not-recorded-text = 它们的使用情况只计入其他所有应用的总和。它们的名称只保存在设置文件中。
settings-not-recorded-add = 添加应用
settings-not-recorded-again = 重新录制
settings-not-recorded-choose = 最近 30 天的应用
settings-not-recorded-reading = 正在读取应用…
settings-not-recorded-nothing = 最近 30 天没有录制任何应用。
# { $app } is the name of the app.
ask-not-record = 不再录制 { $app }？
ask-not-record-text = 它到目前为止的使用情况会计入其他所有应用的总和，以后无法再单独显示，Tasklumen 了解到的关于它的信息也会被删除。它的名称只保留在设置中。
ask-not-record-button = 不再录制
settings-copy = 保存副本
settings-copy-text = 供电子表格或程序使用的文件。它只会保存到你指定的位置。
settings-copy-button = 保存
settings-copy-saving = 正在保存副本…
# { $file } is the name of the file, without its folder.
settings-copy-saved = 已另存为 { $file }。
settings-copy-saved-table = 已另存为 { $file }。以 .json 结尾的名称会保存全部内容，供程序使用。
settings-copy-empty = 还没有录制任何内容。
# { $why } is what Windows said.
settings-copy-failed = 副本未保存：{ $why }
settings-delete = 删除历史记录
settings-delete-text = 删除的历史记录无法恢复。
settings-delete-off = 关闭期间没有历史记录。
settings-deleting = 删除仍在完成中。
settings-deleted = 历史记录已删除。
settings-last-hour = 最近一小时
settings-last-day = 最近一天
settings-delete-all = 全部删除
settings-cancel = 取消

## The questions before history is deleted. "Cancel" comes first and has the focus, so Enter never deletes.

ask-delete-all = 删除全部历史记录？
ask-delete-all-text = 最近 { $days } 天的历史记录将从这台电脑上移除，无法恢复。你的设置会保留。
ask-delete-hour = 删除最近一小时的历史记录？
ask-delete-day = 删除最近 24 小时的历史记录？
ask-delete-part-text = “应用历史记录”按整天累计，因此这段时间涉及的每一天在那里都会被完全删除。删除的历史记录无法恢复。你的设置会保留。
ask-delete-button = 删除
ask-turn-off = 关闭历史记录？
ask-turn-off-text = 最近 { $days } 天的历史记录将从这台电脑上移除，从现在起不再保存任何内容。它无法恢复。
ask-turn-off-button = 关闭

## Settings, the group Window, and what the title bar says while the numbers stand still.

settings-window = 窗口
settings-speed = 更新速度
speed-high = 高
speed-normal = 正常
speed-low = 低
speed-paused = 已暂停
# One line each: otherwise the choices move away from the mouse.
settings-speed-high = 数字每秒更新两次。占⁠用更多处理器。
settings-speed-normal = 数字每秒更新一次。
settings-speed-low = 数字每 4 秒更新一次。F5 立即测量。
settings-speed-paused = 数字保持不动。F5 测量一次。
# { $time } is a time of day with seconds, such as 15:32:08.
speed-paused-at = 于 { $time } 暂停
speed-go-on = 继续
early-paused = 初步结果。F5 重新测量。

## "Record one minute": what the title bar says about it, and the line under the button on Now.

# The short ones stand in a narrow window.
minute-runs = 正在录制：{ $count }/60 秒
minute-runs-short = { $count }/60 秒
minute-ready = 已录制：{ $count } 秒
minute-ready-short = 已录制
minute-saving = 正在保存录制内容…
minute-saving-short = 正在保存…
minute-saved = 已另存为 { $file }
minute-saved-short = 已保存
# { $why } is what Windows says.
minute-failed = 录制内容未保存：{ $why }
minute-failed-short = 未保存
minute-stop = 停止
minute-save = 保存
minute-save-it = 保存录制内容
minute-discard = 放弃录制内容
minute-close = 关闭
minute-note-runs = 正在录制，{ $count }/60 秒。像电脑变慢时那样使用它，并保持这个窗口打开。
minute-note-ready = 在你保存之前，它只存在于这个窗口中。在文件中，你的应用名为 App-A、App-B 等。
minute-note-saved = 已另存为 { $file }。交给别人之前请先看一下。

## Settings, the group Tray, and the question at the first close of the window (contracts.md 12.6).

settings-tray = 通知区域
settings-start = 随 Windows 启动
settings-start-text = 登录时只在通知区域显示图标，不打开窗口。
settings-start-refused = Windows 不允许此更改，所以保持原样。
settings-stay = 关闭窗口时留在通知区域
settings-stay-text = 图标显示处理器的繁忙程度，当 Tasklumen 找到拖慢电脑的原因时会亮起。
settings-stay-on = 图标显示处理器的繁忙程度，当 Tasklumen 找到拖慢电脑的原因时会亮起。Ctrl+Alt+Esc 打开窗口。
settings-stay-taken = 图标显示处理器的繁忙程度，当 Tasklumen 找到拖慢电脑的原因时会亮起。另一个程序占⁠用了 Ctrl+Alt+Esc，所以只能单击图标打开窗口。
settings-widget = 浮动小组件
settings-widget-off = 一个保持在最前面的小窗口，告诉你是什么拖慢了电脑。
settings-widget-on = 它保持在最前面。把它拖到任意位置；单击即可打开 Tasklumen。

# The group AI assistants. "tl mcp" is a command and stays as it is.
settings-assistants = AI 助手
settings-assistants-now = 允许 AI 助手询问 Tasklumen
settings-assistants-now-text = 你通过“tl mcp”连接的助手将能读取你的应用名称及其使用情况。它不能更改任何内容。大多数助手会把读到的内容发送给它们的开发者。
settings-assistants-history = 也包括历史记录
settings-assistants-history-text = 之前是什么拖慢了这台电脑，以及当时哪些应用用得最⁠多。

# The group Task Manager: whether Ctrl+Shift+Esc opens Tasklumen. "Ctrl+Alt+Esc" stays as it is.
settings-task-manager = 任务管理器
settings-instead = 改为打开 Tasklumen
settings-instead-off = 通常 Ctrl+Alt+Esc 就够了，而且不会更改 Windows 中的任何内容。
settings-instead-on = Ctrl+Shift+Esc 和任务栏菜单会打开 Tasklumen，而不是 Windows 任务管理器。
settings-instead-other = 现在打开的是 { $tool }，而不是 Windows 任务管理器。
settings-instead-removed = Windows 任务管理器又会打开了，因为有程序撤销了这项更改。安全程序经常这样做。Ctrl+Alt+Esc 不需要任何更改。
settings-instead-portable = 这需要安装版本。
settings-instead-running = 安装程序正在进行更改。Windows 会先请求管理员权限。
settings-instead-unchanged = 没有任何更改。
settings-instead-safe-mode = 没有任何更改。Windows 处于安全模式。
settings-instead-unusual-path = 没有任何更改。程序文件夹的路径中有 Windows 计划任务无法使用的字符。
settings-instead-path-filter = 没有任何更改。另一个工具更改了 Windows 启动其任务管理器的方式。
settings-instead-policy = 没有任何更改。你的组织不允许你打开任务管理器。
settings-instead-app-locker = 没有任何更改。这台电脑有规定哪些程序可以运行的规则。它们随时可能阻止 Tasklumen，那时任何任务管理器都打不开。
settings-instead-blocked = 没有任何更改。在这台电脑上，Tasklumen 无法代替 Windows 任务管理器启动。可能是安全程序或你所在组织的规则阻止了它。
settings-own = Windows 任务管理器
settings-own-text = 打开 Windows 任务管理器，即使 Tasklumen 代替它打开时也可以。
settings-own-open = 打开
instead-ask = 打开 Tasklumen 而不是 Windows 任务管理器？
instead-ask-other = 现在打开的是 { $tool }。Tasklumen 会取代它，关闭此选项后，如果 { $tool } 还在，就会恢复它。
instead-ask-shortcut = 只要 Tasklumen 留在通知区域，Ctrl+Alt+Esc 就能打开 Tasklumen，而不更改 Windows 中的任何内容。如果这对你来说已经足够，就到此为止。
instead-ask-change = 如果你打开此选项，Windows 将启动 Tasklumen 而不是它自己的任务管理器。为此，安装程序会在注册表中设置一个值并添加两个计划任务，如果 Tasklumen 损坏，它们会恢复 Windows 任务管理器。Windows 任务管理器本身不会被更改。
instead-ask-security = 一些安全程序（例如 Kaspersky 和 Malwarebytes）会对这个值发出警告或将其删除，因为恶意软件也会使用它。你可以随时在这里关闭它。如果没有 Tasklumen，请在“设置”>“应用”中删除 Tasklumen，或在以管理员身份运行的终端中输入：{ $command }
instead-ask-go = 打开

# The group Updates: whether Tasklumen asks GitHub once a day for a new version (PRIVACY.md). "GitHub",
# "Scoop" and "scoop update tasklumen" stay as they are. { $version } is a number such as 0.2.0.
settings-updates = 更新
settings-updates-check = 每天检查一次新版本
settings-updates-not-asked = 在你打开此选项之前，Tasklumen 不会询问任何内容。之后它会询问 GitHub，与任何下载一样，GitHub 能看到你的 IP 地址。
settings-updates-off = Tasklumen 不会询问任何内容。版本页面上的安装程序可以安装更新的版本。
settings-updates-on = Tasklumen 每天询问 GitHub 一次，与任何下载一样，GitHub 能看到你的 IP 地址。
settings-updates-no-keys = 这个版本还没有用于验证新版本的密钥，所以不会询问任何内容。版本页面上的安装程序可以安装更新的版本。
settings-updates-asking = 正在向 GitHub 询问最新版本。
settings-updates-newest = 这是最新版本。
settings-updates-newer = 版本 { $version } 已发布。版本页面上它的安装程序会把它安装在这个版本之上。
settings-updates-scoop = 版本 { $version } 已发布。Scoop 会更新这个副本：scoop update tasklumen
settings-updates-unverified = 无法验证更新信息，所以没有保存任何内容。
settings-updates-unconfirmed = 无法确认这是最新版本。
settings-updates-unpublished = GitHub 上目前没有更新信息。Tasklumen 稍后会再次询问。
settings-updates-unreachable = 无法连接到 GitHub。Tasklumen 稍后会再次询问。
settings-updates-now = 立即检查
settings-updates-here = 版本 { $version } 已发布，这个副本可以安装它。
# The row of a newer version that this copy installs. { $percent } is a whole number from 0 to 100.
settings-update = 版本 { $version }
settings-update-ready = “安装”会从 GitHub 下载它，Windows 批准后由安装程序安装。Tasklumen 会短暂关闭，然后重新打开。
settings-update-ready-app = “安装”会从 GitHub 下载它，并替换这个副本。Tasklumen 会短暂关闭，然后以新版本重新打开。
settings-update-downloading = 正在下载：已完成 { $percent }%。
settings-update-setup = 安装程序正在安装。Windows 会先请求管理员权限，其余内容显示在安装程序的窗口中。
settings-update-exchanging = 新文件正在替换旧文件，新版本正在启动。它的窗口会出现在这个窗口的位置。
settings-update-download-failed = 下载没有完成，没有任何更改。“安装”会重试。
settings-update-damaged = 下载的内容与版本不符，第二次也是如此，所以已删除，没有任何更改。
settings-update-no-setup = 这个副本的安装程序缺失或无法启动。版本页面上的安装程序会修复 Tasklumen 并安装新版本。
settings-update-not-installed = 安装程序没有安装它，没有任何更改：它的窗口说明了原因，或者没有人在 Windows 中批准。
settings-update-not-exchanged = 新文件无法替换旧文件，没有任何更改：文件夹可能是只读的，磁盘可能已满，或者某个文件正在使用。版本页面上也有新版本。
settings-update-not-proven = 新版本没有及时在这里显示它的数据，所以它的文件已被移除，这个版本已恢复。没有其他更改。
settings-update-install = 安装
settings-update-cancel = 取消
settings-releases = 版本
settings-releases-text = GitHub 上 Tasklumen 的每个版本，包括其安装程序和更改内容。
settings-releases-open = 打开
settings-crashes = 崩溃报告
settings-crashes-send = 崩溃后发送报告
settings-crashes-no-server = 此版本还没有接收崩溃报告的地址。它不会写入、询问或发送任何内容。
settings-crashes-never-text = 不发送任何内容。崩溃在这台电脑上留下的内容会在下次启动时删除。
settings-crashes-ask-text = 崩溃后，下次启动会显示完整的报告，只有在你同意时才发送。
settings-crashes-always-text = 崩溃后，下次启动会直接发送报告，不再询问：Tasklumen 的版本、Windows 的版本和代码中的位置。
settings-crashes-sending = 正在发送报告…
settings-crashes-sent = 报告已发送。
settings-crashes-not-sent = 无法发送报告。它会留在这台电脑上，直到下次启动。
settings-crashes-refused = 服务器没有接受报告，因此已将其删除。
settings-crashes-never = 从不
settings-crashes-ask = 每次询问
settings-crashes-always = 始终
crash-ask = Tasklumen 意外关闭。要发送报告吗？
crash-ask-text = 这是完整的报告。它会发送给 Tasklumen 的开发者 Solvaris，其中不包含你的应用、文件或任何人的名称。
crash-ask-send = 发送
crash-ask-delete = 不发送
widget-off = 关闭
widget-small = 小
widget-medium = 中
widget-large = 大
widget-hide = 隐藏小组件
ask-stay = 让 Tasklumen 留在通知区域？
ask-stay-text = 它的图标显示处理器的繁忙程度，当 Tasklumen 找到拖慢电脑的原因时会亮起。单击它或按 Ctrl+Alt+Esc 可以重新打开这个窗口。你可以在“设置”中更改。
ask-stay-text-taken = 它的图标显示处理器的繁忙程度，当 Tasklumen 找到拖慢电脑的原因时会亮起。单击它可以重新打开这个窗口。你可以在“设置”中更改。
ask-stay-button = 留在通知区域
ask-stay-quit = 退出

## The menu of the icon in the tray, and what it says when no window opens.

tray-open = 打开 Tasklumen
tray-windows = 打开 Windows 任务管理器
tray-give-up-admin = 放弃管理员权限
tray-quit = 退出
tray-no-window = 无法打开窗口。将改为打开 Windows 任务管理器。

## App history (system-pages.md 2.1): what each app used over whole days. "Approximate" is part of the label, because the time is added up from samples.

history-today = 今天
history-clear = 清除历史记录
history-name = 名称
history-apps = { $count } 个应用
history-cpu = 处理器时间（约）
history-io = 读取和写入
history-net = 网络
history-more = { $count ->
    [0] 其他应用和 Windows 组件
   *[other] 另外 { $count } 个应用和 Windows 组件
}
history-no-net = 无法读取网络使用情况。这需要 Tasklumen 服务，而使用这个应用时该服务没有运行。
history-net-part = 只有在 Tasklumen 服务运行时才测量了网络使用情况。
history-nothing = { $days ->
    [1] 今天还没有录制任何内容。
   *[other] 最近 { $days } 天还没有录制任何内容。
}
history-off = 关闭期间没有历史记录。可以在“设置”中打开。
history-since = 自 { $month } 月 { $day } 日起在这台电脑上录制。之前的情况未知。

## Look back (system-surfaces.md 2.2). <b>...</b> is the number that the title stresses.

look-title-hour = { $count ->
    [0] 最近一小时没有任何东西拖慢你的电脑。
   *[other] 最近一小时有东西拖慢了你的电脑 <b>{ $count } 次</b>。
}
look-title-day = { $count ->
    [0] 最近 24 小时没有任何东西拖慢你的电脑。
   *[other] 最近 24 小时有东西拖慢了你的电脑 <b>{ $count } 次</b>。
}
look-title-week = { $count ->
    [0] 最近 7 天没有任何东西拖慢你的电脑。
   *[other] 最近 7 天有东西拖慢了你的电脑 <b>{ $count } 次</b>。
}
look-title-month = { $count ->
    [0] 最近 30 天没有任何东西拖慢你的电脑。
   *[other] 最近 30 天有东西拖慢了你的电脑 <b>{ $count } 次</b>。
}
look-off = 回顾需要历史记录。
look-open-settings = 打开设置
look-back = 返回
look-yesterday = 昨天
look-at-yesterday = 昨天 { $time }
look-date = { $month } 月 { $day } 日
look-seconds = { $seconds } 秒
look-minutes = { $minutes } 分钟
look-hours = { $minutes ->
    [0] { $hours } 小时
   *[other] { $hours } 小时 { $minutes } 分钟
}
look-gap-times = { $from } 至 { $to }
look-gap-off = 电脑已关机
look-gap-asleep = 电脑处于睡眠状态
look-gap-paused = 历史记录已暂停
look-gap-not-running = Tasklumen 没有运行
look-gap-unknown = 这里没有测量
look-said = Tasklumen 在 { $time } 说的话
look-when = { $from } 至 { $to }，{ $length }。
look-show-app = 在“进程”中显示 { $app }
look-app-gone = { $app } 现在没有运行。
look-open = 回顾
look-range-off = 历史记录没有保留这么久。
look-list = 拖慢电脑的原因
look-row = { $time }，{ $title }，{ $length }
look-row-day = { $day }，{ $time }，{ $title }，{ $length }
look-picture = { $range }。{ $times }。{ $count ->
    [0] 没有任何内容高于这条线。
   *[other] { $count } 次高于这条线。
}
look-picture-gap = { $times }，{ $words }。
look-picture-at = { $day } { $time }
look-picture-waiting = { $range }。{ $times }。

## The command line: `tl history` and `tl ps`.

past-processor = 平均处理器占⁠用最⁠多
past-memory = 平均内存占⁠用最⁠多
past-nothing = 这段时间没有录制任何内容。
past-since = 录制开始：{ $day } { $time }
past-until = 录制结束：{ $day } { $time }
ps-more = 还有 { $count } 个。添加 --all 以查看。

## Themes, in Settings. The names of the six further themes are names and are not translated.

theme-title = 主题
theme-windows = 与 Windows 相同
theme-light = 浅色
theme-dark = 深色
theme-accent = 使用 Windows 的主题色
theme-contrast = Windows 的对比度主题已打开。将使用它来代替这个选择。
theme-replaced = 有 { $count } 种颜色因难以阅读而被替换：{ $names }
theme-refused = 这个文件不是 Tasklumen 主题。

## For the screen reader only

a11y-head = { $head }。{ $text }
a11y-percent = 百分之 { $value }
a11y-kilobytes = { $value } 千字节
a11y-megabytes = { $value } 兆字节
a11y-gigabytes = { $value } 吉字节
a11y-kilobits = { $value } 千比特
a11y-megabits = { $value } 兆比特
a11y-gigabits = { $value } 吉比特
a11y-per-second = 每秒 { $value }
a11y-hours = { $count } 小时
a11y-minutes = { $count } 分钟
a11y-seconds = { $count } 秒
a11y-column = { $app }，{ $value }
a11y-column-lit = { $app }，{ $value }，句中提到
a11y-row-lit = { $name }，句中提到
a11y-show-in = { $words }，在{ $page }中显示
a11y-others = 其他所有加起来，{ $value }
a11y-free = 可用，{ $value }
a11y-reading = { $resource }，{ $value }
a11y-reading-of = { $resource }，{ $pct }，{ $value }/{ $total }
a11y-reading-over = { $resource }，{ $value }，高于 { $limit } 的标记
a11y-series = { $title }。现在 { $now }，最低 { $low }，最高 { $high }。
a11y-series-limit = { $title }。现在 { $now }，最低 { $low }，最高 { $high }。标记在 { $limit }。
a11y-series-none = { $title }。这段时间没有测量。
a11y-no-reading = 没有测量
a11y-hour = 最近一小时。{ $count ->
    [0] 没有任何一分钟高于这条线。
   *[other] 有 { $count } 分钟高于这条线。
}
a11y-tile = { $app }，{ $value }/{ $total }
a11y-missing = 无法读取{ $reading }，{ $why }
a11y-by-app = 各应用的{ $resource }
a11y-devices = 设备
a11y-device-lit = { $reading }，已在“{ $page }”页面中报告
a11y-adapter = { $name }，接收 { $down }，发送 { $up }
a11y-range = 显示的时间段
a11y-core = 内核 { $core }，现在 { $now }，最高 { $high }
a11y-core-two = 内核 { $core }，第一个线程现在 { $now }，最高 { $high }，第二个线程现在 { $other }，最高 { $other-high }
a11y-thread = 线程 { $core }，现在 { $now }，最高 { $high }
a11y-sorted-a = 按{ $column }排序，从 A 到 Z
a11y-sorted = 按{ $column }排序，从大到小
a11y-sorted-up = 按{ $column }排序，从小到大

## The names of groups that are parts of Windows
title-shared-host = 服务主机（{ $count } 个服务）
title-nothing-to-see = （没有可见字符的名称）
title-virtual-machines = 虚拟机

## The command palette (system-pages.md 2.7). { $app } is the name of an app.
palette-field = 应用、页面、命令、文件或端口
palette-esc = Esc
palette-find = 查找
palette-apps = 应用和进程
palette-commands = 命令
palette-pages = 页面
palette-history = 历史记录
palette-numbers = 数字
palette-services = 服务
palette-last = 最近使用
palette-find-path = 哪个应用在使用这个文件或文件夹？
palette-find-port = 哪个应用在使用端口 { $port }？
palette-ask-close = 请求 { $app } 关闭
palette-end = 结束 { $app }…
palette-file = 打开 { $app } 的文件所在位置
palette-ended = 已结束
palette-pause-hour = 暂停历史记录一小时
palette-pause-tomorrow = 暂停历史记录直到明天
palette-save-copy = 保存历史记录的副本
palette-measure = 立即测量
palette-pause = 暂停数字
palette-go-on = 让数字继续
# { $text } is what was typed.
palette-nothing = 没有名为“{ $text }”的内容。
palette-what = 输入应用、页面、命令或服务的名称，文件的路径，或端口号。

## Find (system-pages.md 2.6): which app uses a file, a folder or a port. <b>...</b> is what the title stresses.
nav-find = 查找谁在使用文件、文件夹或端口
find-open = 查找文件或端口
find-back = 返回“进程”
find-title = 哪个应用在使用它？
find-field = 文件、文件夹或端口号
find-choose-file = 选择文件
find-choose-folder = 选择文件夹
find-wrong = 这不是路径，也不是端口号。
find-hint-file = 文件或文件夹
find-hint-file-what = 文件为什么无法删除、移动或重命名。你也可以把它拖到这里。
find-hint-port = 端口号
find-hint-port-what = 这台电脑上哪个应用在响应，例如 5173。
find-not-kept = Tasklumen 不会保存你查找的内容。
find-looking = 正在查找使用它的应用…
find-looking-file = 正在查找使用这个文件的应用…
find-looking-folder = 正在查找使用这个文件夹的应用…
find-looking-port = 正在查找使用端口 { $port } 的应用…
find-stop = 停止查找
find-seconds = 最⁠多需要 3 秒。
find-file = { $app } 打开了这个文件。
find-file-many = <b>{ $count } 个应用</b>打开了这个文件。
find-folder = { $app } 在使用这个文件夹中的内容。
find-folder-many = <b>{ $count } 个应用</b>在使用这个文件夹中的内容。
find-port = { $app } 在使用端口 { $port }。
find-port-many = <b>{ $count } 个应用</b>在使用端口 { $port }。
find-nobody-file = <b>没有应用</b>打开这个文件。
find-nobody-folder = <b>没有应用</b>在使用这个文件夹。
# Some processes could not be checked, so nothing is said about all apps.
find-nobody-partial = <b>没有找到应用</b>。
find-nobody-port = <b>没有应用</b>在使用端口 { $port }。
find-nobody-port-why = 这个页面会继续查找，所以开始使用它的应用会显示在这里。
find-port-left = 有应用在它上面关闭了一个连接。之后 Windows 会将端口保留几分钟。
find-permissions-file = 如果 Windows 仍然不让你删除或移动它，原因可能是文件的权限。
find-permissions-folder = 如果 Windows 仍然不让你删除或移动它，原因可能是文件夹的权限。
find-partial = 列表可能不完整。
find-partial-file = 有些进程属于 Windows 或其他用户，无法检查。
find-partial-folder = 有些进程属于 Windows 或其他用户，无法检查，而且大文件夹可能需要超过 3 秒。
find-partial-stopped = 查找在完成前停止了。
find-only-this-pc = 只能看到这台电脑上的应用，看不到另一台电脑上的。
find-likely-means = “可能”表示 Windows 将文件与这个应用关联，但这个应用没有确认它需要该文件。
find-again = 重新检查
find-location = 打开文件所在的位置
find-location-failed = 无法显示这个位置。
find-nothing-there = 这个路径上什么都没有。
find-nothing-there-why = 它可能已被移动、重命名或删除。
find-denied = Windows 不允许 Tasklumen 查看。
find-denied-why = 它可能属于 Windows 或其他用户。
find-failed = Tasklumen 无法查看。
find-failed-why = Windows 报告了错误 { $code }。
find-ports-failed = 无法读取端口。
find-server = 这个路径指向另一台电脑：<b>{ $server }</b>。
find-server-why = 要在那里查看，Windows 会以你的名义登录 { $server }。你不信任的服务器可能会利用这一点。
find-server-not-yet = Tasklumen 还没有联系它。而且它只能看到这台电脑上的应用，看不到 { $server } 上的。
find-server-no = 不查看
find-server-yes = 在 { $server } 上查看
find-app = 应用
find-uses = 使用
find-sure = 确定程度
find-protocol = 协议
find-here = 这台电脑
find-there = 另一端
find-certain = 确定
find-likely = 可能
find-folder-itself = 文件夹本身
# { $file } is the first one, { $count } how many more there are.
find-uses-more = { $file } 及另外 { $count } 个
find-more = 及另外 { $count } 个
find-rows-more = 还有 { $count } 个连接未显示。
find-so-far = 目前 { $count } 个
find-entries = { $count } 个条目
find-state-waiting = 等待连接
find-state-connected = 已连接
find-state-connecting = 正在连接
find-state-closing = 正在关闭
# UDP, which has no connections.
find-state-open = 打开
find-no-app = 无法读取应用。它在 Tasklumen 询问之前就结束了，或者刚刚启动。
find-no-other-side = 还没有另一端。应用在等待连接。
find-no-other-side-udp = UDP 不需要固定的另一端。

## The question of the app while setup removes Tasklumen.

uninstall-ask = 同时删除你的设置和历史记录？
uninstall-text = 它们位于 { $folder }。删除的历史记录无法恢复。你保留的内容会在下次安装 Tasklumen 时重新出现。
# A copy for one user removes itself: Windows' own buttons 是, 否 and 取消 answer it.
uninstall-own-ask = 从这台电脑上删除 Tasklumen？
uninstall-own-data = 你的设置和历史记录位于 { $folder }。“是”也会删除它们，删除的历史记录无法恢复。“否”会保留它们，供下次安装 Tasklumen 时使用。“取消”不会更改任何内容。
uninstall-own-running = Tasklumen 没有关闭，所以没有删除任何内容。打开 Windows 任务管理器来结束它？
uninstall-own-in-use = 有程序正在使用这些 Tasklumen 文件：{ $files }。没有删除其他内容。请关闭这些程序，然后再次删除 Tasklumen。
uninstall-own-program = Tasklumen 已删除，但无法删除它的文件夹：{ $folder }。你可以自己删除它。

## The page Now at the first start.

first-title = 值得一提
first-history = 历史记录在这台电脑上保留 { $days } 天
first-history-text = 应用名称及其使用情况。不会发送任何内容。
first-off = 关闭
first-settings = 所有设置
