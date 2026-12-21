### Tasklumen in Simplified Chinese: the sentences, buttons and reasons. The same names, marks and values as en-verdicts.ftl.
### The words of Windows in Simplified Chinese: 内存, 磁盘, 驱动器, 任务管理器, Windows 安全中心.
### Form of address: "你". Full-width punctuation, no space before it. A space between Chinese and a value.
### Chinese has one plural form; a selector stays only where English says something else for 0.
### U+2060, which cannot be seen, joins 占用 and 最多: a line never breaks inside them.

verdict-checking = 正在检查你的电脑在做什么…
verdict-calm = 你的电脑运行正常。<br/>我们能测量到的一切都没有拖慢它。
verdict-calm-with-note = 你的电脑运行正常。<br/>值得一提：
verdict-unsure-normal = 我们不知道是什么让人感觉慢。处理器、内存和磁盘看起来都正常。
verdict-unsure-busy = 你的电脑很忙，但看不出明显的原因。
verdict-unsure-missing = 我们不确定：现在缺少 { $count } 项测量。
verdict-unsure-back = 我们还不确定：刚才缺少了一些测量。

mem-low-named = 你的电脑<res>内存</res>不足：可用 { $free }，共 { $total }。<br/><lit>{ $app }</lit> 占⁠用最⁠多，{ $size }。
mem-low-growing = 你的电脑<res>内存</res>不足。<br/><lit>{ $app }</lit> 从 { $from } 增长到 { $to }。
mem-low = 你的电脑<lit>内存</lit>不足：可用 { $free }，共 { $total }。
mem-commit = 你的电脑<lit>内存</lit>几乎耗尽，包括用作额外内存的磁盘空间。
mem-commit-event = 你的电脑<lit>内存</lit>在最近几分钟几乎耗尽。
mem-growing-minutes = <lit>{ $app }</lit> 占⁠用的<res>内存</res>越来越多：{ $minutes } 分钟内从 { $from } 增长到 { $to }。
mem-growing-hours = <lit>{ $app }</lit> 占⁠用的<res>内存</res>越来越多：{ $hours } 小时内从 { $from } 增长到 { $to }。

cpu-named = <res>处理器</res>占⁠用 { $pct }。<br/><lit>{ $app }</lit> 用了其中 { $share }。
cpu-foreground = <lit>{ $app }</lit> 正在大量工作：它占⁠用了 { $share } 的<res>处理器</res>。
cpu-many = <lit>处理器</lit>占⁠用 { $pct }。{ $count } 个应用分担了大部分工作。
cpu-busy = <lit>处理器</lit>占⁠用 { $pct }。
cpu-driver = <lit>处理器</lit>正忙于处理硬件信号。某个设备或其驱动程序可能需要检查。

disk-busy-named = <res>磁盘</res>已满负荷。<br/><lit>{ $app }</lit> 读写最⁠多，{ $speed }。
disk-busy-likely = <lit>磁盘</lit>已满负荷。<br/>{ $app } 似乎读写最⁠多。
disk-busy = <lit>磁盘</lit>已满负荷，因此应用和文件打开得更慢。
disk-slow = <lit>一个磁盘</lit>响应很慢：每个请求需要 { $latency }。
disk-silent = <lit>一个磁盘</lit>没有响应。需要它的应用只能等待。

throttle-heat = <lit>你的电脑</lit>过热，已降速到正常速度的 { $pct }。
throttle-power = 电脑将<lit>处理器</lit>限制在正常速度的 { $pct }。
throttle-saver = <lit>你的电脑</lit>正在节能，因此变慢了。

update-installing = <lit>Windows</lit> 正在安装更新。<br/>它占⁠用了 { $pct } 的<res>处理器</res>。
update-installing-disk = <lit>Windows</lit> 正在安装更新。<br/>它承担了 { $pct } 的<res>读写</res>。
update-maintenance = <lit>Windows</lit> 正在维护更新。<br/>它占⁠用了 { $pct } 的<res>处理器</res>。
update-maintenance-disk = <lit>Windows</lit> 正在维护更新。<br/>它承担了 { $pct } 的<res>读写</res>。
update-running = <lit>Windows</lit> 正在安装更新。

av-scan = <lit>Windows 安全中心</lit>正在扫描你的文件。<br/>它占⁠用了 { $pct } 的<res>处理器</res>。
av-scan-disk = <lit>Windows 安全中心</lit>正在扫描你的文件。<br/>它承担了 { $pct } 的<res>读写</res>。
av-scan-plain = <lit>Windows 安全中心</lit>正在扫描你的文件。
av-busy = <lit>Windows 安全中心</lit>占⁠用了 { $pct } 的<res>处理器</res>。

gpu-busy = <res>显卡</res>占⁠用 { $pct }。<br/><lit>{ $app }</lit> 用得最⁠多。
gpu-busy-generic = <lit>显卡</lit>占⁠用 { $pct }。
gpu-memory = <lit>显存</lit>快满了：{ $size }，共 { $total }。

startup-busy = <lit>你的电脑</lit>仍在启动。有 { $count } 个应用正在打开。

space-critical = <lit>驱动器 { $drive }</lit> 已满：只剩 { $free } 可用。Windows 可能无法正常工作。

net-full = <lit>你的网络连接</lit>已满负荷，因此网页和下载可能会变慢。
net-full-named = 你的<res>网络连接</res>已满负荷。<br/><lit>{ $app }</lit> 用得最⁠多，{ $speed }。
net-loss = <lit>你的网络</lit>不稳定：有 { $pct } 的数据需要重发。
net-offline = <lit>你的电脑</lit>未连接到 Internet。

hung-named = <lit>{ $app }</lit> 没有响应。
hung-many = <lit>{ $count } 个应用</lit>没有响应。

## Only ever an "also" line. No subject, so no <lit>.

cpu-one-core = { $app } 让<res>处理器</res>的一部分满负荷运行。它可能无法更快了。
disk-busy-other = <res>驱动器 { $drive }</res> 已满负荷。
gpu-own = { $app } 占⁠用了整个<res>显卡</res>。对游戏和视频剪辑来说这很正常。
space-low = <res>驱动器 { $drive }</res> 快满了：可用 { $free }，共 { $total }。
update-restart = Windows 需要重启才能完成更新安装。

## The reason (proof.md 3). Never with the name of the app, because the sentence has it.

why-easing = 比之前好了一点。持续明显好转后，这条消息会消失。
why-mem-paging = Windows 每秒需要从磁盘而不是内存读取 { $count } 次。在这台电脑上，剩余 { $limit } 或更少时内存就算不足。
why-mem-limit = 在这台电脑上，剩余 { $limit } 或更少时内存就算不足。这时应用可能响应缓慢。
why-mem-low-growing = 可用 { $free }，共 { $total }。在这台电脑上，剩余 { $limit } 或更少时内存就算不足。
why-mem-commit = 已使用 { $size }，共 { $total }，包括磁盘上的额外内存。如果用完，应用可能无法打开，或在没有警告的情况下关闭。
why-mem-commit-event = 这是 Windows 报告的。可能有应用自行关闭了。
why-mem-growing-service = 它的内存一直在增长，几乎没有释放。重启电脑可以释放这些内存。
why-mem-growing = 它的内存一直在增长，几乎没有释放。对某些工作来说这很正常。
why-cpu-foreground = 你正在使用这个应用，所以这可能是正常的。其他应用可能需要等待。
why-cpu-most = 这比其他所有应用加起来还多。其他应用可能需要等待。
why-cpu-busy = 处理器这么忙时，一切都可能响应缓慢。
why-app-unknown = 我们暂时看不出哪个应用用得最⁠多。
why-cpu-driver-one = 处理器的一部分把 { $pct } 的时间花在设备信号上。通常只有百分之几。
why-cpu-driver = 设备信号占⁠用了 { $pct } 的处理器时间。通常只有百分之几。
why-disk-silent = 磁盘已忙了 { $count } 秒，却没有完成任何请求。如果经常发生，请把重要文件复制到另一个磁盘。
why-disk-wait = 每个磁盘请求需要 { $latency }。对这个磁盘来说，低于 { $limit } 才算正常。
why-disk-likely = 每个磁盘请求需要 { $latency }，而低于 { $limit } 才算正常。Tasklumen 只能猜测是哪个应用。
why-disk-slow = 对磁盘 { $drive } 来说，低于 { $limit } 才算正常。如果经常发生，请把重要文件复制到另一个磁盘。
why-disk-slow-plain = 对这个磁盘来说，低于 { $limit } 才算正常。如果经常发生，请把重要文件复制到另一个磁盘。
why-throttle-heat = 处理器会降速直到冷却。在此期间，所有应用都会变慢。
why-throttle-power-battery = 电脑正在使用电池，很多笔记本电脑这时会变慢。插上充电器可能会有帮助。
why-throttle-power = 原因可能是过热、充电器功率不足、电源设置，或电脑制造商的限制。
why-throttle-power-desktop = 原因可能是过热、电源设置，或电脑制造商的限制。
why-throttle-saver = Windows 已设置为节能。电池电量为 { $pct }。
why-throttle-saver-on = Windows 已设置为节能。你可以随时更改。
why-update-long = 这比平时花的时间更长。重启电脑可能会有帮助。
why-update = 更新会占⁠用电脑一段时间，然后自行完成。你可以继续工作。
why-av-scan = 扫描会占⁠用电脑一段时间，然后自行完成。你可以继续工作。
why-av-busy = Windows 安全中心会检查应用打开或更改的每个文件，所以复制或解压大量文件会让它很忙。
why-gpu-shared = 没有哪个应用占⁠用了它的大部分。
why-gpu-busy-one = 在此期间，这块显卡上的视频和窗口可能会卡顿。你的电脑还有另一块显卡。
why-gpu-busy = 在此期间，视频和其他应用可能会卡顿。
why-gpu-memory = 如果用完，游戏和视频可能会卡顿。
why-startup = 通常几分钟后就会好转。
why-space = Windows 需要这里的可用空间来存放更新和它自己的文件。
why-space-memory = Windows 会把这里的可用空间用作额外内存。
why-net-full-service = 连接现在传输 { $speed }，上限为 { $limit }。哪个应用在用它，只有 Tasklumen 服务能显示。
why-net-full = 连接现在传输 { $speed }，上限为 { $limit }。
why-net-loss = 常见原因是 WLAN 信号弱、网线松动或路由器过载。
why-net-offline = 请检查网线或 WLAN 连接。不需要 Internet 的应用会继续工作。
why-hung-seconds = 它的窗口已经 { $count } 秒没有响应。这个应用可能仍会完成工作。
why-hung-minutes = 它的窗口已经 { $minutes } 分钟没有响应。这个应用可能仍会完成工作。
why-hung-hours = 它的窗口已经 { $hours } 小时没有响应。
why-hung-many = 它们可能仍会完成工作。
why-unsure-over = 处理器、内存和磁盘又恢复正常了。
why-unsure-cpu-one = 过去 20 秒内，处理器占⁠用 { $pct }，一半以上来自同一个应用。其他应用可能响应稍慢。
why-unsure-cpu = 过去 20 秒内，处理器平均占⁠用 { $pct }。应用可能响应稍慢。
why-unsure-disk = 过去 20 秒内，磁盘有 { $pct } 的时间在忙，每个请求需要 { $latency }。打开和保存文件可能更慢。
why-unsure-mem = 过去 20 秒内，可用内存为 { $free }，共 { $total }。切换应用可能更慢。
why-unsure-missing = 缺少：{ $names }。
why-unsure-back = 所有测量都已恢复。还需要几秒钟。
why-unsure-speed = 但电脑将处理器限制在正常速度的 { $pct }。你可能感觉得到。
why-unsure-low = 但处理器占⁠用 { $pct }，部分来自会给其他应用让路的工作。你可能感觉得到。
why-unsure-also = 下面这一行可能与此有关。如果无关，请在变慢时录制一分钟。
why-unsure-normal = 如果可以，请在变慢时录制一分钟。帮助你的人能从文件里看到发生了什么。

## The names of missing readings, for $names and for the full list.

list-join = { $first }、{ $second }
reading-processor = 处理器
reading-memory = 内存
reading-disk = 磁盘
reading-network = 网络
reading-graphics = 显卡
reading-hung = 没有响应的应用
reading-services = Windows 服务
reading-events = Windows 事件
reading-power = 电源和速度限制

## How sure (proof.md 4): how certain Tasklumen is of its answer. Nothing about security.

sure-high-seconds = 非常确定，测量了 { $count } 秒。
sure-medium-seconds = 比较确定，测量了 { $count } 秒。
sure-high-minutes = 非常确定，测量了 { $count } 分钟。
sure-medium-minutes = 比较确定，测量了 { $count } 分钟。
sure-high-hours = 非常确定，测量了 { $count } 小时。
sure-medium-hours = 比较确定，测量了 { $count } 小时。
sure-high-reported = 非常确定，由 Windows 报告。
sure-medium-reported = 比较确定，由 Windows 报告。
sure-early = 初步结果，仍在测量：{ $count }/{ $needed } 秒。
sure-early-once = 初步结果，只测量了 { $count } 秒。
label-early = 初步结果，仍在测量
label-ended = 这是刚才的情况，正在重新测量
measured-seconds = 测量了 { $count } 秒。
measured-minutes = 测量了 { $count } 分钟。
measured-hours = 测量了 { $count } 小时。
checking-progress = { $count }/{ $needed } 秒

## The note under the button (proof.md 5), and labels of buttons and links.

note-close-memory = 可释放约 { $size }。请先在应用中保存你的工作：并非所有应用都会询问。
note-close-processor = 可释放约 { $share } 的处理器。请先在应用中保存你的工作：并非所有应用都会询问。
note-close = 请先在应用中保存你的工作：并非所有应用都会询问。
note-reopen = 请先在应用中保存你的工作：并非所有应用都会询问。重新打开后，它通常会占⁠用更少的内存。
note-hung-explorer = 最好再等一会儿。如果关闭它，任务栏和桌面也会关闭。
note-hung = 你可以在那里关闭它。未保存的工作会丢失。
note-hung-many = 你可以在那里关闭它们。未保存的工作会丢失。
note-processes = 显示所有应用，最忙的排在最前。
note-processes-plain = 显示所有应用以及它们的占⁠用。
note-startup = 你可以在那里选择登录时启动哪些应用。
note-settings-update = 你可以在那里暂停更新。
note-settings-maintenance = 你可以在那里查看已安装的更新。
note-settings-scan = 你可以在那里查看 Windows 安全中心的扫描。
note-settings-security = 你可以在那里查看 Windows 安全中心在做什么。
note-settings-saver = 你可以在那里关闭节能模式。
note-settings-storage = Windows 会在那里显示是什么占⁠用了空间。
note-settings-network = 你可以在那里检查连接。
note-cooling = 显示几个可能有帮助的简单步骤。
note-record = 不会发送任何内容。只有在你保存时才会保留录制。
action-ask-close = 请求 { $app } 关闭
action-show-app = 显示此应用
action-about-service = 关于服务
action-show-memory = 显示占⁠用内存的内容
action-show-processes = 按占⁠用显示应用
action-show-details = 显示进程详细信息
action-show-performance = 显示性能
action-show-startup = 显示启动应用
action-open-settings = 打开 Windows 设置
action-open-security = 打开 Windows 安全中心
action-cooling-help = 显示散热提示
action-record = 在这台电脑上录制一分钟
action-feels-slow = 仍然觉得慢
nav-look-back = 回顾

## The picture (proof.md 6).

title-windows-update = Windows 更新
title-windows-security = Windows 安全中心
chart-disk = 最近一分钟的磁盘
now-in-all = 总计
now-no-app = 没有应用使用
now-ago-minutes = { $minutes } 分钟前
now-ago-hours = { $hours } 小时前

## The last hour on the calm page (proof.md 7).

now-hour-line = 高于这条线时，电脑可能会让人感觉慢
now-hour-gap-before = 没有录制内容
now-hour-gap = Tasklumen 没有运行
now-hour-gap-inside = 这里没有测量
span-seconds = { $count } 秒
span-minutes = { $count } 分钟
span-hours = { $count } 小时

## Short titles (proof.md 8). They have no tense: they are right for now and for last week.

short-with-app = { $what }：{ $app }
short-with-app-likely = { $what }，可能是 { $app }
short-memory = 内存不足
short-commit = 内存几乎耗尽
short-growing = 内存增长
short-processor = 处理器繁忙
short-driver = 处理器忙于设备
short-one-core = 处理器一部分满负荷
short-disk = 磁盘繁忙
short-drive-busy = 驱动器 { $drive } 繁忙
short-disk-slow = 磁盘缓慢
short-heat = 因过热降速
short-power = 因电源限制降速
short-saver = 节能模式已开启
short-update = Windows 更新
short-restart = 需要重启以完成更新
short-scan = 安全扫描
short-security = Windows 安全中心繁忙
short-graphics = 显卡繁忙
short-graphics-memory = 显存快满了
short-startup = 电脑正在启动
short-space-low = 驱动器 { $drive } 快满了
short-space = 驱动器 { $drive } 已满
short-network = 网络满负荷
short-loss = 网络不稳定
short-offline = 未连接 Internet
short-hung = 应用没有响应
short-hung-many = 多个应用没有响应
short-calm = 运行正常
short-unsure = 繁忙，原因不明
short-no-reading = 缺少测量
short-marked-slow = 已标记为慢
short-checking = 正在检查

## The first line of a Performance page (proof.md 11). $name and $drive come from the page.

head-processor-slowed = <res>处理器</res>占⁠用 { $pct }，并被限制在正常速度的 { $limit }。
head-processor-low = <res>处理器</res>占⁠用 { $pct }，部分来自会给其他应用让路的工作。
head-processor-normal = <res>处理器</res>占⁠用 { $pct }。这很正常。
head-processor = <res>处理器</res>占⁠用 { $pct }。
head-memory-low = <res>内存</res>快不够了：可用 { $free }，共 { $total }。
head-memory-commit = <res>内存</res>几乎耗尽：已使用 { $size }，共 { $total }，包括磁盘上的额外内存。
head-memory-normal = <res>内存</res>：可用 { $free }，共 { $total }。这足够了。
head-memory = <res>内存</res>：可用 { $free }，共 { $total }。
head-disk-silent = <res>磁盘 { $drive }</res> 已忙了 { $count } 秒，却没有完成任何请求。
head-disk-plain = <res>磁盘 { $drive }</res> 有 { $pct } 的时间在忙。
head-disk-fast = <res>磁盘 { $drive }</res> 有 { $pct } 的时间在忙，响应很快：每个请求 { $latency }。
head-disk-normal = <res>磁盘 { $drive }</res> 有 { $pct } 的时间在忙。这很正常。
head-disk = <res>磁盘 { $drive }</res> 有 { $pct } 的时间在忙。每个请求需要 { $latency }。
head-network-full = <res>{ $name }</res> 正在传输 { $speed }，上限为 { $limit }。
head-network-loss = <res>{ $name }</res> 不稳定：有 { $pct } 的数据需要重发。
head-network = <res>{ $name }</res>：接收 { $down }，发送 { $up }。
head-graphics-memory = <res>{ $name }</res> 显存不足：已使用 { $size }，共 { $total }。
head-graphics-normal = <res>{ $name }</res> 占⁠用 { $pct }。这很正常。
head-graphics = <res>{ $name }</res> 占⁠用 { $pct }。
head-missing = <res>{ $name }</res>：现在没有测量。

## The lines in the charts (proof.md 11).

line-busy = 从这里起非常繁忙
line-low = 从这里起几乎满了
line-slow = 从这里起变慢：{ $limit }
line-full = 从这里起视为满负荷：{ $limit }

## The processes inside an app (proof.md 12).

role-main = 主进程
row-window-more = { $title } 及另外 { $count } 个
row-more = 另外 { $count } 个进程
