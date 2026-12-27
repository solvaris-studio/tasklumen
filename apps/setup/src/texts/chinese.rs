use super::{Language, Texts};

pub(super) static TEXTS: Texts = Texts {
    language: Language::Chinese,
    title: "Tasklumen 安装程序",

    install: "安装 Tasklumen {version}",
    update: "将 Tasklumen {installed} 更新到 {version}",
    mend: "检查并修复 Tasklumen {version}",
    about_install: "Tasklumen 显示是什么拖慢了这台电脑。如果仅为你安装的副本正在运行，安装程序会将\
                    其关闭。",
    about_service: "为所有人安装时，安装程序会把 Tasklumen 放入程序文件夹，并添加一个服务。它只在 \
                    Tasklumen 需要时运行，读取 Windows 不向其他人显示的内容。",
    about_replacement: "Windows 任务管理器保持不变。在供所有用户使用的副本中，你可以在设置中选择按 \
                        Ctrl+Shift+Esc 时打开哪一个。",
    about_update: "安装程序在替换文件时会关闭 Tasklumen。如果新版本在这台电脑上无法工作，会恢复旧版\
                   本。",
    about_mend: "安装程序会将此版本的每个文件与自带的副本进行比较，并替换损坏或缺失的文件。",
    privacy: "隐私政策",
    for_all: "为这台电脑上的所有人安装",
    for_me: "仅为我安装",
    for_me_note: "不需要管理员。这个副本能看到的 Windows 和其他用户的信息较少。",
    start_update: "更新",
    start_mend: "检查并修复",
    administrator: "Windows 会请求管理员权限。",
    update_check: "每天检查一次新版本",

    installing: "正在安装 Tasklumen",
    updating: "正在更新 Tasklumen",
    mending: "正在检查 Tasklumen",
    removing: "正在删除 Tasklumen",
    replacing: "正在更改 Windows 的一项设置",
    copying: "正在复制文件",
    service: "正在设置服务",
    launcher: "正在替换用来打开 Tasklumen 的程序",
    closing: "正在关闭 Tasklumen",
    starting: "正在启动 Tasklumen",
    finishing: "正在完成",
    going_back: "操作没有成功。一切都会恢复原样。",
    taking_away: "正在删除文件",
    stay_on: "安装程序正在更改 Tasklumen 的文件，需要一点时间。",

    held_open: "另一个程序正在使用 Tasklumen 的文件",
    held_open_by: "{programs} 打开了 {file}。请关闭该程序，然后重试。",
    held_open_by_unknown: "有程序打开了 {file}，但 Windows 不知道是哪一个。请关闭其他程序，然后重\
                           试。",
    try_again: "重试",
    stop: "停止并撤销所有更改",
    other_copy: "Tasklumen 的另一个副本正在运行",
    other_copy_text: "它不属于这次安装。请将其关闭：用鼠标右键单击时钟旁边的图标，然后单击“退出”。",
    is_closed: "现在已关闭",
    app_stays: "Tasklumen 没有关闭",
    app_stays_text: "请再等一会儿，或在 Windows 任务管理器中结束它。如果仍要继续，它的设置和历史记\
                     录会留在这台电脑上。",
    wait_longer: "继续等待",
    open_task_manager: "打开 Windows 任务管理器",
    go_on: "仍要继续",
    older: "已安装较新的版本",
    older_text: "这台电脑上的版本是 {installed}，而 {version} 较旧。旧版本可能无法识别所有设置。",
    install_older: "安装旧版本",

    installed: "Tasklumen {version} 已安装",
    in_start_menu: "你可以在“开始”菜单中找到它。",
    close_other_first: "Tasklumen 的另一个副本仍在运行。请先将其关闭，再从“开始”菜单打开这个副本。",
    in_order: "Tasklumen {version} 一切正常",
    in_order_text: "所有文件都正确，服务也有响应。",
    removed: "Tasklumen 已删除",
    data_stays: "它的设置和历史记录仍在这个文件夹中，你可以删除它们：{folder}",
    later: "仍在使用的文件会在 Windows 下次启动时删除。",
    previous_is_gone: "Windows 已恢复使用自带的任务管理器。在 Tasklumen 之前打开的工具已不存\
                       在：{tool}",
    other_tool_stays: "现在打开的是另一个工具，而不是 Windows 任务管理器，安装程序没有更改\
                       它：{tool}",
    for_all_already: "Tasklumen 已为这台电脑上的所有人安装",
    for_all_already_text: "仅供你使用的第二个副本永远不会打开。请使用“开始”菜单中的副本。",

    not_installed: "无法安装 Tasklumen",
    not_updated: "无法更新 Tasklumen",
    not_mended: "无法修复 Tasklumen",
    not_removed: "无法删除 Tasklumen",
    not_replaced: "Tasklumen 无法代替 Windows 任务管理器打开",
    not_given_back: "无法恢复 Windows 任务管理器",
    nothing_changed: "没有任何更改。",
    unfinished: "尚未全部就绪。请重新启动安装程序，或打开 Windows 设置，转到应用，然后为 Tasklumen \
                 选择“修改”。",
    by_hand: "如果 Ctrl+Shift+Esc 打不开任何内容，请以管理员身份打开终端并运行以下命令。之后 \
              Windows 会恢复使用自带的任务管理器：",
    misuse: "安装程序不知道要做什么",
    misuse_text: "启动它时，请不要在名称后面加任何内容。",
    show_details: "显示详细信息",
    hide_details: "隐藏详细信息",

    busy: "安装程序已在运行。请等它完成后再试。",
    no_administrator: "这需要管理员权限，而 Windows 在这台电脑上不会请求该权限。请用管理员帐户登\
                       录，然后在那里启动安装程序。",
    windows_says: "Windows 的消息：{message}",
    journal_of: "版本 {version} 的安装程序在这里开始了某项操作，但没有完成。请重新启动该版本或更高\
                 版本的安装程序。",
    journal_of_unknown: "更高版本的安装程序在这里开始了某项操作，但没有完成。请下载最新版本的安装程\
                         序并启动它。",
    not_ours: "这不是安装程序创建的，所以保持原样：{path}",
    damaged: "Tasklumen 的文件已损坏或缺失。请重新下载安装程序并启动它。",
    blocked: "{file} 无法在这台电脑上运行。可能是安全程序或你所在组织的规则阻止了它。",
    service_is_silent: "Tasklumen 服务没有响应。",
    app_stayed: "无法关闭 Tasklumen。",
    no_user: "这里没有人登录，所以新版本无法证明自己能正常工作。",
    not_proven: "新版本在这台电脑上没有正常工作。",
    package: "更新已损坏，或者不是来自 Tasklumen 的开发者。",
    not_local: "更新必须位于这台电脑的驱动器上。",
    too_old: "不能再安装此版本。请下载最新版本。",
    newer_is_there: "已安装较新的版本 {installed}。",
    step_failed: "其中一个步骤没有成功。",
    only_installed: "只有程序文件夹中的副本才能执行此操作。",
    only_without_administrator: "仅供你使用的副本无需管理员权限即可安装。请以正常方式启动安装程\
                                 序。",
    safe_mode: "Windows 处于安全模式。",
    unusual_path: "程序文件夹的路径中有 Windows 计划任务无法使用的字符。",
    path_filter: "另一个工具更改了 Windows 启动其任务管理器的方式。",
    policy: "你的组织不允许你打开任务管理器。",
    app_locker: "这台电脑有规定哪些程序可以运行的规则。它们随时可能阻止 Tasklumen，那时任何任务管理\
                 器都打不开。",
    other_tool: "现在打开的是这个工具，而不是 Windows 任务管理器，而你没有同意放弃它：{tool}",
};
