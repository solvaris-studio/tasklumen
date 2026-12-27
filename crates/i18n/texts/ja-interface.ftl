### Tasklumen in Japanese: the texts of the interface. The same names, marks and values as en-interface.ftl.
### The words of Windows in Japanese, polite form. A button says what happens when it is pressed.
### A message that is missing here is shown in English. A test makes sure that none is.

## Navigation and title bar

nav-now = 現在
nav-processes = プロセス
nav-performance = パフォーマンス
nav-history = アプリの履歴
nav-startup = スタートアップ アプリ
nav-users = ユーザー
nav-details = 詳細
nav-services = サービス
nav-settings = 設定
nav-fold = アイコンのみ表示
nav-unfold = 名前を表示
search = プロセスを検索
search-history = アプリを検索
search-startup = スタートアップ アプリを検索
search-users = ユーザーを検索
search-services = サービスを検索
search-settings = 設定を検索
search-short = 検索
search-clear = 検索をクリア
window-minimize = 最小化
window-maximize = 最大化
window-restore = 元に戻す
window-close = 閉じる
# The demo in a browser. The second stands after "was not saved:", as the reason.
demo-opens-window = これはデモです。実際の PC では、ここで別のウィンドウが開きます。
demo-saves-nothing = デモではファイルを保存しません。

## Resources. The same five words everywhere.

resource-processor = プロセッサ
resource-memory = メモリ
resource-disk = ディスク
resource-network = ネットワーク
resource-graphics = グラフィックス

## Now

also = その他:
now-others = その他すべて
now-free = 空き
now-recommended = 推奨
now-now = 現在
now-ago = { $seconds } 秒前
now-hour = 直近 1 時間 (1 分ごと)
now-hour-event = { $time } { $title }、{ $length }
now-asked = 依頼しました。{ $app } が応答を待っているかもしれません。
now-closed = { $app } は終了しました。
evidence-open = 測定内容を表示
evidence-title = 測定内容
evidence-reading = 測定項目
evidence-value = 値
evidence-limit = しきい値
evidence-held = 継続
evidence-seconds = { $count } 秒
evidence-minutes = { $count } 分
evidence-hours = { $count } 時間

## The readings in this table.

evidence-processor = プロセッサ
evidence-interrupts = ハードウェアの信号
evidence-one-part = プロセッサの一部
evidence-speed = プロセッサの速度
evidence-free = 空きメモリ
evidence-paging = ディスクに移されたメモリ
evidence-taken = メモリ (ディスク分を含む)
evidence-grown = メモリの増加
evidence-disk = ディスク
evidence-latency = 要求ごとの時間
evidence-space = 空き領域
evidence-graphics = グラフィックス カード
evidence-graphics-memory = グラフィックス メモリ
evidence-down = 受信
evidence-up = 送信
evidence-resent = 再送されたデータ
evidence-work = プロセッサの占有率
evidence-work-disk = 読み書きの占有率
evidence-opening = 起動中のアプリ
evidence-hung = 応答なし

## The same, where Windows said it. They have no value and no limit.

evidence-offline = インターネット接続なし
evidence-restart = Windows が再起動を待っています
evidence-update = Windows が更新プログラムをインストール中
evidence-scan = Windows セキュリティがスキャン中
evidence-warned = Windows の警告: メモリ不足
evidence-slowed = Windows の記録: PC の速度低下
evidence-heat = Windows の記録: PC の高温

## The pictures on Now: their headings, and the words at a line.

chart-speed = 直近 1 分間の速度
chart-network = 直近 1 分間のネットワーク
chart-network-loss = 直近 1 分間に再送されたデータ
chart-interrupts = 直近 1 分間のハードウェアの信号
chart-latency = 直近 1 分間の要求ごとの時間
chart-graphics = 直近 1 分間のグラフィックス カード
chart-graphics-memory = グラフィックス メモリ
chart-memory-over = { $time }にわたる { $app } のメモリ
chart-space = ドライブ { $drive } の空き領域
line-normal-speed = 通常の速度
line-interrupts = ここから過多: { $limit }
line-loss = ここから不安定: { $limit }
device-disk = ディスク { $drive }

## One minute is recorded

now-recording = { $count } / { $total } 秒を記録しました
now-recording-stop = 停止
now-recording-show = 記録を表示
now-recording-save = ファイルとして保存

## Cooling tips, the page behind the button of throttle-heat

cooling-title = 冷却のヒント
cooling-surface = 空気が入るように、PC を硬くて平らな場所に置いてください。
cooling-vents = 通気口のほこりを取り除いてください。
cooling-fan = ファンが回っているか確認してください。
cooling-apps = PC が冷えるまで、最も忙しいアプリを閉じてください。

## Processes

processes-count = { $count } 個のプロセス
processes-none = { $count } 個のプロセスが { $size } のメモリを使っています。
processes-selected = { $count ->
    [one] { $app } が { $size } のメモリを使っています。
   *[other] { $app } が { $count } 個のプロセスで { $size } のメモリを使っています。
}
processes-selected-one = { $name } (PID { $pid }) が { $size } のメモリを使っています。
processes-selected-many = { $count } 個のアプリが合わせて { $size } のメモリを使っています。
processes-found = { $count ->
    [0] 「{ $text }」に一致するものはありません。
   *[other] 「{ $text }」に一致するプロセスは { $count } 個です。
}
processes-hits = { $hits } / { $total }
processes-show-all = { $count } 個のプロセスをすべて表示
processes-ask-close = 終了を依頼
processes-ask-close-many = { $count } 個のアプリに終了を依頼
processes-ask-none = 閉じられるウィンドウがありません。
processes-ask-not = Tasklumen はこのアプリに終了を依頼できません。
processes-end = タスクを終了する
processes-end-many = { $count } 個のタスクを終了する
processes-run = 新しいタスクを実行する
processes-columns = 列を選択
processes-part-of-windows = Windows の一部
processes-name = 名前
processes-group-apps = アプリ
processes-group-background = バックグラウンド プロセス
processes-group-windows = Windows
processes-more = ほか { $count } 個 (それぞれ { $size } 未満)
processes-shared = ドライバーと共有メモリ
role-page = ページ
role-extension = 拡張機能
role-graphics = グラフィックス
role-network = ネットワーク
role-storage = ストレージ
role-audio = サウンド
role-video = ビデオ
role-printing = 印刷
role-crash-reports = エラー報告
role-helper = ヘルパー
processes-state-efficiency = 効率モード
processes-state-paused = 一時停止中
processes-state-not-responding = 応答なし
processes-state-update = 更新プログラムをインストール中

## The menu of a row, and the question before "End task"

menu-ask-close = 終了を依頼
menu-end = タスクを終了する
menu-end-tree = タスクとそれが起動したすべてを終了する
menu-efficiency-on = 効率モードをオンにする
menu-efficiency-off = 効率モードをオフにする
menu-details = 詳細を表示
menu-file = ファイルの場所を開く
menu-copy = 名前と PID をコピー
end-title = { $app } を終了しますか?
end-title-one = { $app } (PID { $pid }) を終了しますか?
end-title-many = { $count } 個のタスクを終了しますか?
end-text = 保存するかどうかを確認できません。保存していない作業は失われます。
end-text-many = 保存するかどうかを確認できません。保存していない作業は失われます。
end-text-started = 起動したものもすべて終了します。プロセスは合計 { $count } 個です。保存するかどうかを確認できません。保存していない作業は失われます。
end-text-windows = これは Windows の一部です。Windows が動作を停止するか、再起動する可能性があります。
end-cancel = キャンセル
end-failed = { $app } を終了できませんでした。Windows が許可していません。
efficiency-failed = { $app } の効率モードを変更できませんでした。Windows が許可していません。
file-failed = { $app } のプログラム ファイルを表示できませんでした。

## A value that cannot be read: a dash, and these words on hover, on focus and for the screen reader

missing-title = { $reading } を読み取れません
missing-not-sampled = 測定中
missing-not-supported = この PC では利用できません
missing-needs-service = Tasklumen サービスが必要です
missing-access-denied = Windows が許可していません
missing-source-failed = 読み取れませんでした
missing-paused = 省電力のため一時停止中
missing-partial-title = 少なくとも { $value }
missing-partial = { $count } 個のプロセスを読み取れません: { $reason }

## Performance

range-minute = 1 分
range-ten-minutes = 10 分
range-hour = 1 時間
range-day = 24 時間
range-later = より長い期間は、直近 30 日間の履歴とともに追加されます。
performance-stat = 最小 { $low }、平均 { $mean }、最大 { $high }
performance-busiest = 現在最も忙しいもの
performance-show-processes = プロセスで表示
performance-cores = { $cores } コア (各 2 スレッド)
performance-cores-plain = { $cores } コア
performance-cores-fast = 高性能コア { $cores } 個
performance-cores-efficient = 高効率コア { $cores } 個
performance-cores-note = 列の上の線は、直近 1 分間の最大負荷です。
performance-nothing = この期間の測定値はありません
performance-minute = 直近 1 分間の{ $name }
performance-network-service = どのアプリがネットワークを使っているかは、Tasklumen サービスでしか表示できません。
performance-wifi = Wi-Fi の名前と信号を表示
performance-map = メモリの内容
performance-map-rest = ほか { $count } 個
performance-map-free = 空き
performance-map-shared = ドライバー、共有
fact-speed = 速度
fact-base-speed = 基本速度
fact-processes = プロセス
fact-threads = スレッド
fact-handles = ハンドル
fact-uptime = 稼働時間
fact-cache = L1、L2、L3 キャッシュ
fact-temperature = 温度
fact-available = 利用可能
fact-cached = キャッシュ済み
fact-committed = コミット済み
fact-read-back = ディスクから読み戻し
fact-paged-pool = ページ プール
fact-non-paged-pool = 非ページ プール
fact-slots = 使用中のスロット
fact-answer-time = 応答時間
fact-free-space = 空き領域
fact-type = 種類
fact-read = 読み取り
fact-written = 書き込み
fact-in-use = 使用中
fact-received = 受信
fact-sent = 送信
fact-link-speed = リンク速度
fact-adapter = アダプター
fact-ipv4 = IPv4 アドレス
fact-ipv6 = IPv6 アドレス
fact-graphics-memory = グラフィックス メモリ
fact-fan = ファン
fact-power = 電源

services-title = { $count } 個のサービスのうち { $running } 個が実行中です。
services-is-running = { $name } は実行中です。
services-is-stopped = { $name } は停止しています。
services-is-starting = { $name } は開始中です。
services-is-stopping = { $name } は停止中です。
services-is-paused = { $name } は一時停止しています。
services-count = { $count } 個のサービス
services-name = 名前
services-what = 内容
services-state = 状態
services-starts = 開始
services-pid = PID
services-start = 開始
services-stop = 停止
services-restart = 再起動
services-reading = サービスを読み取っています…
services-failed = サービスを読み取れませんでした。
services-unchanged = この PC では何も変更されていません。
services-no-pid = PID がありません。このサービスは実行されていません。
services-no-description = 説明がありません。このサービスの作成者が書いていません。
service-running = 実行中
service-stopped = 停止
service-starting = 開始中…
service-stopping = 停止中…
service-paused = 一時停止
service-pausing = 一時停止中…
service-resuming = 再開中…
service-start-automatic = 自動
service-start-delayed = 自動 (遅延開始)
service-start-manual = 必要なとき
service-start-disabled = 無効

## What the service of Tasklumen does for an administrator (service.md 6, 7). { $name } is the name of a service or of an app.

admin-explain-title = Windows に管理者の許可を求めますか?
# { $what } is admin-explain-service or admin-explain-startup.
admin-explain-text = { $what } Windows が確認するのは、Tasklumen を終了するまでの 1 回だけです。許可が有効な間は、あなたのアカウントのほかのプログラムも Tasklumen を通じてそれを使える可能性があります: 終わったら、タイトル バーの盾かアイコンのメニューから手放してください。何かを変更する前に、何が変わるかが表示されます。
admin-explain-go = Windows に確認する
admin-explain-service = サービスの開始と停止には管理者の許可が必要です。
admin-explain-startup = すべてのユーザーに対して起動するアプリの切り替えには管理者の許可が必要です。
admin-go-start = 開始
admin-go-stop = 停止
admin-go-restart = 再起動
admin-go-enable = 有効にする
admin-go-disable = 無効にする
admin-title-start = { $name } を開始しますか?
admin-title-stop = { $name } を停止しますか?
admin-title-restart = { $name } を再起動しますか?
admin-title-enable = { $name } を Windows と一緒に起動しますか?
admin-title-disable = { $name } を Windows と一緒に起動しないようにしますか?
admin-text-start = Windows は、それが必要とするサービスも開始します。
admin-text-stop = それを使うプログラムは、再び実行されるまで動作しないことがあります。
admin-text-restart = それを使うプログラムが、少しの間動作を止めることがあります。
admin-text-enable = すべてのユーザーのサインイン時にこのアプリが起動します。
admin-text-disable = ユーザーのサインイン時にこのアプリは起動しなくなります。インストールはされたままです。
# { $names } are the names of services.
admin-also-start = ほかに { $count } 個のサービスも一緒に開始します: { $names }。
admin-also-stop = それを必要とする { $count } 個のサービスを先に停止します: { $names }。
admin-also-restart = それを必要とする { $count } 個のサービスがあります。先に停止し、その後に開始します: { $names }。
admin-names-more = { $names } ほか { $count } 個
admin-asking = Tasklumen サービスに確認しています…
admin-approving = 管理者が Windows の確認に答えるのを待っています…
admin-acting-start = { $name } を開始しています…
admin-acting-stop = { $name } を停止しています…
admin-acting-restart = { $name } を再起動しています…
admin-acting-enable = { $name } を有効にしています…
admin-acting-disable = { $name } を無効にしています…
admin-done-start = { $name } を開始しました。
admin-done-stop = { $name } を停止しました。
admin-done-restart = { $name } を再起動しました。
admin-done-enable = { $name } は再び Windows と一緒に起動します。
admin-done-disable = { $name } は Windows と一緒に起動しなくなりました。
admin-done-start-more = { $name } とほか { $count } 個のサービスを開始しました。
admin-done-stop-more = { $name } と、それを必要とする { $count } 個のサービスを停止しました。
admin-done-restart-more = { $name } と、それを必要とする { $count } 個のサービスを再起動しました。
# { $why } is one of the reasons below.
admin-not-start = { $name } を開始できませんでした。{ $why }
admin-not-stop = { $name } を停止できませんでした。{ $why }
admin-not-restart = { $name } を再起動できませんでした。{ $why }
admin-not-enable = { $name } を有効にできませんでした。{ $why }
admin-not-disable = { $name } を無効にできませんでした。{ $why }
admin-why-error = Windows がエラー { $code } を返しました。
admin-why-slow = 30 秒以内に終わりませんでした。
admin-why-critical = これがないと Windows が動作を停止します。
admin-why-protected = Windows が保護しています。
admin-why-core = Windows の中核部分です。
admin-why-security = この PC を保護しています。オフにできるのはそれ自身のプログラムだけです。
admin-why-self = Tasklumen の一部です。
admin-why-hosts = そのプロセスでほかのサービスも実行されています。
admin-why-too-many = それを必要とするサービスが多すぎます。
admin-why-gone = もう存在しません。
admin-why-changed = その間に変化がありました。一覧を確認してからもう一度お試しください。
admin-why-acl = 管理者であっても Windows が許可していません。
admin-why-unchecked = Tasklumen が確認できないため、触れません。
admin-refused = Tasklumen は { $name } に触れません。{ $why }
admin-not-approved = 何も変更していません: 管理者が承認しませんでした。
admin-missing-installed = Tasklumen サービスを通じた管理者の許可が必要ですが、この PC にはそのサービスがありません。
admin-missing-copy = 管理者の許可が必要ですが、それを求められるのはセットアップでインストールした Tasklumen だけです。このコピーではできません。
admin-no-answer = Tasklumen サービスが応答しませんでした。何も変更していません。
admin-grant-ended = 管理者の承認が終了しました。何も変更していません。
admin-expired = 確認が 1 分以上開いたままでした。何も変更していません。
admin-lost = 作業中に Tasklumen サービスとの接続が切れました。一覧には現在実行中のものが表示されています。
# The shield in the title bar while an administrator has approved. It cannot be turned off.
admin-shield = 管理者
admin-give-up = 手放す
admin-shield-tip = 終了するまで、Tasklumen は管理者として操作できます。「手放す」ですぐに終わります。
admin-tray = 終了するまで管理者として操作できます

startup-title = { $count ->
    [0] Windows と一緒に起動するアプリはありません。
   *[other] { $count } 個のアプリが Windows と一緒に起動します。
}
startup-count = { $count } 項目
startup-reading = Windows と一緒に起動するアプリを読み取っています…
startup-failed = Windows と一緒に起動するアプリを読み取れませんでした。
startup-nothing = Windows と一緒に起動するアプリはありません。
startup-on = Windows と一緒に起動
startup-off = 起動しない
startup-starts-with = { $app } は Windows と一緒に起動
startup-asks = Windows が許可を求めます
startup-name = 名前
startup-impact = 起動への影響
startup-publisher = 発行元
startup-starts = 起動
startup-high = 高
startup-medium = 中
startup-low = 低
startup-is-on = 有効
startup-is-off = 無効
startup-task = スケジュールされたタスク
startup-package = ストア アプリ
startup-admin = これを切り替えられるのは管理者だけで、Tasklumen はまだ管理者の許可を求められません。
startup-in-settings = ストア アプリは、Windows の設定の [アプリ] > [スタートアップ] で切り替えます。
startup-is-task = スケジュールされたタスクは、タスク スケジューラで切り替えます。
startup-unknown = Windows はこの項目が有効かどうかを示していません。
startup-gone = { $app } は Windows の一覧にもうありません。ページを開き直すと新しい一覧が表示されます。
startup-refused = { $app } を切り替えられませんでした。Windows が許可していません。
startup-no-impact = 起動がどれだけ遅くなるかはわかりません。
startup-no-publisher = 発行元は不明です。
users-title-you = { $name } が { $count } 個のプロセスで { $size } のメモリを使っています。
users-title-away = { $name } はサインインしたまま離れていて、{ $size } のメモリを使っています。
users-title-other = { $name } もサインインしていて、{ $size } のメモリを使っています。
users-title-windows = Windows とサービスが { $count } 個のプロセスで { $size } のメモリを使っています。
users-title-alone = この PC にサインインしているのはあなただけです。
users-session = セッション { $id }
users-you = あなた
users-disconnected = 切断
users-windows = Windows とサービス
users-more = ほか { $count } 個のプロセス
users-name = 名前
users-signed-in = サインイン
users-cpu = プロセッサ
users-memory = メモリ
users-disk = ディスク
users-network = ネットワーク
users-disconnect = 切断
users-sign-out = サインアウト
users-later = 切断とサインアウトは今後のバージョンで追加されます。
users-no-signin = サインインの時刻を読み取れません。
users-no-cpu = プロセッサの使用量を読み取れません。
users-no-disk = ディスクの使用量を読み取れません。
users-no-net = ネットワークの使用量を読み取れません。
details-title = { $name } (PID { $pid }) が { $size } のメモリを使っています。
details-title-all = { $count } 個のプロセスが { $size } のメモリを使っています。
details-none = 「{ $filter }」に一致するプロセスはありません。
details-name = 名前
details-pid = PID
details-status = 状態
details-user = ユーザー
details-cpu = プロセッサ
details-memory = メモリ (MB)
details-cpu-time = プロセッサ時間
details-running = 実行中
details-suspended = 中断
details-not-responding = 応答なし
details-efficiency = 効率モード
details-no-user = ユーザーを読み取れません。
details-no-cpu = プロセッサの使用量を読み取れません。
value-of = { $value } / { $total }
value-per-second = 1 秒あたり { $count }
value-active = 使用中 { $pct }
value-uptime = { $days } 日 { $hours } 時間

## Settings, what the page says about its own file. The second one also stands on Now, above what is said about the history.

settings-unreadable = 設定ファイルを読み取れないため、何も記録されず、ここでは何も変更できません。Tasklumen は数秒間再試行し、次回の起動時にもう一度試します。
settings-damaged = 設定ファイルが壊れていたため、Tasklumen は既定の設定に戻りました。記録しないアプリの一覧も空になっています。

## Settings, the group History (system-surfaces.md 2.3). A change works at once; there is no "Save".

settings-history = 履歴
settings-keep = この PC に履歴を保存する
settings-keep-text = アプリの名前と使用量。ウィンドウのタイトルやファイル名は含みません。何も送信されません。
settings-keep-for = 保存期間
# $size: the size of the file, with its unit.
settings-keep-for-text = ファイルは現在 { $size } です。暗号化されていません: あなたのアカウントで動くプログラムは読み取れます。
settings-keep-for-no-size = 暗号化されていません: あなたのアカウントで動くプログラムは読み取れます。
settings-days = { $days } 日
settings-pause = 履歴を一時停止
settings-pause-text = その時まで何も記録しません。振り返りには空白が表示されます。
settings-pause-hour = 1 時間
settings-pause-tomorrow = 明日まで
# { $time } is a time of day, such as 15:32.
settings-paused = 履歴は { $time } まで一時停止中です
settings-paused-tomorrow = 履歴は明日まで一時停止中です
settings-go-on = 再開
settings-not-recorded = 記録しないアプリ
settings-not-recorded-none = ありません。そのようなアプリの使用量は、これまでの分も含めて、ほかのすべてのアプリの合計にだけ数えられます。
settings-not-recorded-text = 使用量はほかのすべてのアプリの合計にだけ数えられます。名前は設定ファイルにだけ保存されます。
settings-not-recorded-add = アプリを追加
settings-not-recorded-again = 再び記録する
settings-not-recorded-choose = 直近 30 日間のアプリ
settings-not-recorded-reading = アプリを読み取っています…
settings-not-recorded-nothing = 直近 30 日間に記録されたアプリはありません。
# { $app } is the name of the app.
ask-not-record = { $app } を記録しないようにしますか?
ask-not-record-text = これまでの使用量はほかのすべてのアプリの合計に移され、二度と個別には表示できません。また、Tasklumen がこのアプリについて学んだことは削除されます。名前は設定にだけ残ります。
ask-not-record-button = 記録しない
settings-copy = コピーを保存
settings-copy-text = 表計算ソフトやプログラム用のファイルです。指定した場所にだけ保存されます。
settings-copy-button = 保存
settings-copy-saving = コピーを保存しています…
# { $file } is the name of the file, without its folder.
settings-copy-saved = { $file } として保存しました。
settings-copy-saved-table = { $file } として保存しました。名前を .json で終えると、プログラム用にすべてが保存されます。
settings-copy-empty = まだ何も記録されていません。
# { $why } is what Windows said.
settings-copy-failed = コピーを保存できませんでした: { $why }
settings-delete = 履歴を削除
settings-delete-text = 削除した履歴は元に戻せません。
settings-delete-off = オフの間は履歴がありません。
settings-deleting = 削除はまだ完了処理中です。
settings-deleted = 履歴を削除しました。
settings-last-hour = 直近 1 時間
settings-last-day = 直近 1 日
settings-delete-all = すべて
settings-cancel = キャンセル

## The questions before history is deleted. "Cancel" comes first and has the focus, so Enter never deletes.

ask-delete-all = すべての履歴を削除しますか?
ask-delete-all-text = 直近 { $days } 日間の履歴がこの PC から削除され、元に戻せません。設定はそのまま残ります。
ask-delete-hour = 直近 1 時間の履歴を削除しますか?
ask-delete-day = 直近 24 時間の履歴を削除しますか?
ask-delete-part-text = 「アプリの履歴」は 1 日単位で集計するため、この時間を含む日の分はすべて削除されます。削除した履歴は元に戻せません。設定はそのまま残ります。
ask-delete-button = 削除
ask-turn-off = 履歴をオフにしますか?
ask-turn-off-text = 直近 { $days } 日間の履歴がこの PC から削除され、今後は何も保存されません。元に戻せません。
ask-turn-off-button = オフにする

## Settings, the group Window, and what the title bar says while the numbers stand still.

settings-window = ウィンドウ
settings-speed = 更新の速度
speed-high = 高
speed-normal = 標準
speed-low = 低
speed-paused = 一時停止
# One line each: otherwise the choices move away from the mouse.
settings-speed-high = 数値は 1 秒に 2 回更新されます。プロセッサをより多く使います。
settings-speed-normal = 数値は 1 秒に 1 回更新されます。
settings-speed-low = 数値は 4 秒ごとに更新されます。F5 ですぐに測定します。
settings-speed-paused = 数値は止まったままです。F5 で 1 回測定します。
# { $time } is a time of day with seconds, such as 15:32:08.
speed-paused-at = { $time } に一時停止
speed-go-on = 再開
early-paused = 暫定の結果です。F5 でもう一度測定します。

## "Record one minute": what the title bar says about it, and the line under the button on Now.

# The short ones stand in a narrow window.
minute-runs = 記録中: { $count } / 60 秒
minute-runs-short = { $count } / 60 秒
minute-ready = 記録済み: { $count } 秒
minute-ready-short = 記録済み
minute-saving = 記録を保存しています…
minute-saving-short = 保存中…
minute-saved = { $file } として保存しました
minute-saved-short = 保存しました
# { $why } is what Windows says.
minute-failed = 記録を保存できませんでした: { $why }
minute-failed-short = 保存されていません
minute-stop = 停止
minute-save = 保存
minute-save-it = 記録を保存
minute-discard = 記録を破棄
minute-close = 閉じる
minute-note-runs = 記録中です ({ $count } / 60 秒)。PC が遅いときと同じように使い、このウィンドウは開いたままにしてください。
minute-note-ready = 保存するまで、記録はこのウィンドウの中にだけあります。ファイルでは、あなたのアプリは App-A、App-B などと呼ばれます。
minute-note-saved = { $file } として保存しました。誰かに渡す前に中身を確認してください。

## Settings, the group Tray, and the question at the first close of the window (contracts.md 12.6).

settings-tray = 通知領域
settings-start = Windows と一緒に起動
settings-start-text = サインイン時に通知領域のアイコンだけを表示し、ウィンドウは開きません。
settings-start-refused = Windows がこの変更を許可しなかったため、そのままです。
settings-stay = ウィンドウを閉じても通知領域に残る
settings-stay-text = アイコンはプロセッサの忙しさを示し、PC を遅くしている原因が見つかると点灯します。
settings-stay-on = アイコンはプロセッサの忙しさを示し、PC を遅くしている原因が見つかると点灯します。Ctrl+Alt+Esc でウィンドウを開きます。
settings-stay-taken = アイコンはプロセッサの忙しさを示し、PC を遅くしている原因が見つかると点灯します。別のプログラムが Ctrl+Alt+Esc を使っているため、ウィンドウはアイコンのクリックでだけ開きます。
settings-widget = フローティング ウィジェット
settings-widget-off = 常に手前に表示される小さなウィンドウで、PC を遅くしているものを知らせます。
settings-widget-on = 常に手前に表示されます。好きな場所にドラッグでき、クリックすると Tasklumen が開きます。

# The group AI assistants. "tl mcp" is a command and stays as it is.
settings-assistants = AI アシスタント
settings-assistants-now = AI アシスタントが Tasklumen に問い合わせることを許可する
settings-assistants-now-text = 「tl mcp」で接続したアシスタントは、アプリの名前とその使用量を読み取れます。何かを変更することはできません。ほとんどのアシスタントは、読み取った内容を開発元に送信します。
settings-assistants-history = 履歴も含める
settings-assistants-history-text = 以前この PC を遅くしていたもの、そのとき最も使っていたアプリ。

# The group Task Manager: whether Ctrl+Shift+Esc opens Tasklumen. "Ctrl+Alt+Esc" stays as it is.
settings-task-manager = タスク マネージャー
settings-instead = 代わりに Tasklumen を開く
settings-instead-off = 通常は Ctrl+Alt+Esc で十分で、Windows では何も変更されません。
settings-instead-on = Ctrl+Shift+Esc とタスク バーのメニューは、Windows タスク マネージャーの代わりに Tasklumen を開きます。
settings-instead-other = 現在は Windows タスク マネージャーの代わりに { $tool } が開きます。
settings-instead-removed = プログラムがこの変更を元に戻したため、再び Windows タスク マネージャーが開きます。セキュリティ プログラムがよくこれを行います。Ctrl+Alt+Esc は変更なしで使えます。
settings-instead-portable = これにはインストールされたバージョンが必要です。
settings-instead-running = セットアップが変更を行っています。Windows が先に管理者の許可を求めます。
settings-instead-unchanged = 何も変更されていません。
settings-instead-safe-mode = 何も変更されていません。Windows がセーフ モードです。
settings-instead-unusual-path = 何も変更されていません。プログラム フォルダーのパスに、Windows のスケジュールされたタスクが扱えない文字があります。
settings-instead-path-filter = 何も変更されていません。別のツールが、Windows がタスク マネージャーを起動する方法を変更しています。
settings-instead-policy = 何も変更されていません。組織がタスク マネージャーを開くことを許可していません。
settings-instead-app-locker = 何も変更されていません。この PC には実行できるプログラムを決めるルールがあります。それがいつでも Tasklumen を止める可能性があり、その場合はどのタスク マネージャーも開きません。
settings-instead-blocked = 何も変更されていません。この PC では、Tasklumen を Windows タスク マネージャーの代わりに起動できません。セキュリティ プログラムか組織のルールが止めている可能性があります。
settings-own = Windows タスク マネージャー
settings-own-text = Tasklumen が代わりに開く場合でも、Windows タスク マネージャーを開きます。
settings-own-open = 開く
instead-ask = Windows タスク マネージャーの代わりに Tasklumen を開きますか?
instead-ask-other = 現在は { $tool } が開きます。Tasklumen がその代わりになり、これをオフにしたとき { $tool } がまだあれば元に戻します。
instead-ask-shortcut = Tasklumen が通知領域にある限り、Ctrl+Alt+Esc は Windows で何も変更せずに Tasklumen を開きます。それで十分なら、ここで終わりです。
instead-ask-change = これをオンにすると、Windows は自身のタスク マネージャーの代わりに Tasklumen を起動します。そのためにセットアップはレジストリに値を 1 つ設定し、Tasklumen が壊れた場合に Windows タスク マネージャーを元に戻すスケジュールされたタスクを 2 つ追加します。Windows タスク マネージャー自体は変更されません。
instead-ask-security = 一部のセキュリティ プログラム (Kaspersky や Malwarebytes など) は、マルウェアも使う値であるため、警告したり削除したりします。ここでいつでもオフにできます。Tasklumen がない場合は、[設定] > [アプリ] で Tasklumen を削除するか、管理者として実行したターミナルで次を入力してください: { $command }
instead-ask-go = オンにする

# The group Updates: whether Tasklumen asks GitHub once a day for a new version (PRIVACY.md). "GitHub",
# "Scoop" and "scoop update tasklumen" stay as they are. { $version } is a number such as 0.2.0.
settings-updates = 更新
settings-updates-check = 1 日に 1 回新しいバージョンを確認する
settings-updates-not-asked = これをオンにするまで、Tasklumen は何も問い合わせません。オンにすると GitHub に問い合わせ、ほかのダウンロードと同じく GitHub はあなたの IP アドレスを見ることができます。
settings-updates-off = Tasklumen は何も問い合わせません。リリース ページのセットアップで新しいバージョンをインストールできます。
settings-updates-on = Tasklumen は 1 日に 1 回 GitHub に問い合わせ、ほかのダウンロードと同じく GitHub はあなたの IP アドレスを見ることができます。
settings-updates-no-keys = このバージョンにはまだ新しいバージョンを検証する鍵がないため、何も問い合わせません。リリース ページのセットアップで新しいバージョンをインストールできます。
settings-updates-asking = GitHub に最新バージョンを問い合わせています。
settings-updates-newest = これが最新バージョンです。
settings-updates-newer = バージョン { $version } が公開されています。リリース ページのセットアップで、このバージョンの上にインストールできます。
settings-updates-scoop = バージョン { $version } が公開されています。Scoop でこのコピーを更新できます: scoop update tasklumen
settings-updates-unverified = 更新の情報を検証できなかったため、何も保存していません。
settings-updates-unconfirmed = これが最新バージョンかどうかを確認できませんでした。
settings-updates-unpublished = 現在、GitHub に更新の情報はありません。Tasklumen は後でもう一度問い合わせます。
settings-updates-unreachable = GitHub に接続できませんでした。Tasklumen は後でもう一度問い合わせます。
settings-updates-now = 今すぐ確認
settings-updates-here = バージョン { $version } が公開されていて、このコピーにインストールできます。
# The row of a newer version that this copy installs. { $percent } is a whole number from 0 to 100.
settings-update = バージョン { $version }
settings-update-ready = 「インストール」で GitHub からダウンロードし、Windows の承認後にセットアップがインストールします。Tasklumen は一度閉じて、また開きます。
settings-update-ready-app = 「インストール」で GitHub からダウンロードし、このコピーと置き換えます。Tasklumen は一度閉じて、新しいバージョンで開きます。
settings-update-downloading = ダウンロード中: { $percent }% 完了。
settings-update-setup = セットアップがインストールしています。Windows が先に管理者の許可を求め、残りはセットアップのウィンドウに表示されます。
settings-update-exchanging = 新しいファイルが古いファイルと置き換わり、新しいバージョンが起動します。そのウィンドウがこのウィンドウの位置に開きます。
settings-update-download-failed = ダウンロードが完了しなかったため、何も変更していません。「インストール」でもう一度試せます。
settings-update-damaged = ダウンロードした内容がリリースと一致せず、2 回目も同じだったため削除しました。何も変更していません。
settings-update-no-setup = このコピーのセットアップが見つからないか、起動できません。リリース ページのセットアップで Tasklumen を修復し、新しいバージョンをインストールできます。
settings-update-not-installed = セットアップがインストールしなかったため、何も変更していません: 理由はそのウィンドウに表示されているか、Windows で誰も承認しませんでした。
settings-update-not-exchanged = 新しいファイルで古いファイルを置き換えられなかったため、何も変更していません: フォルダーが読み取り専用か、ディスクがいっぱいか、ファイルが使用中の可能性があります。新しいバージョンはリリース ページにもあります。
settings-update-not-proven = 新しいバージョンがここで時間内にデータを表示しなかったため、そのファイルを削除してこのバージョンに戻しました。ほかは何も変更していません。
settings-update-install = インストール
settings-update-cancel = キャンセル
settings-releases = リリース
settings-releases-text = GitHub 上の Tasklumen のすべてのバージョンと、そのセットアップと変更点。
settings-releases-open = 開く
settings-crashes = クラッシュ レポート
settings-crashes-send = クラッシュの後にレポートを送信する
settings-crashes-no-server = このバージョンには、クラッシュ レポートの送信先がまだありません。書き込みも、確認も、送信もしません。
settings-crashes-never-text = 何も送信しません。クラッシュがこの PC に残したものは、次の起動時に削除されます。
settings-crashes-ask-text = クラッシュの後、次の起動時にレポートの全体を表示し、同意した場合にだけ送信します。
settings-crashes-always-text = クラッシュの後、次の起動時に確認なしでレポートを送信します。内容は Tasklumen のバージョン、Windows のバージョン、コード内の場所です。
settings-crashes-sending = レポートを送信しています…
settings-crashes-sent = レポートを送信しました。
settings-crashes-not-sent = レポートを送信できませんでした。次の起動までこの PC に残ります。
settings-crashes-refused = サーバーがレポートを受け付けなかったため、削除しました。
settings-crashes-never = しない
settings-crashes-ask = 毎回確認する
settings-crashes-always = 常に送信する
crash-ask = Tasklumen が予期せず終了しました。レポートを送信しますか?
crash-ask-text = これがレポートの全体です。Tasklumen を作っている Solvaris に送信されます。アプリ、ファイル、人の名前は含まれません。
crash-ask-send = 送信する
crash-ask-delete = 送信しない
widget-off = オフ
widget-small = 小
widget-medium = 中
widget-large = 大
widget-hide = ウィジェットを隠す
ask-stay = Tasklumen を通知領域に残しますか?
ask-stay-text = アイコンはプロセッサの忙しさを示し、PC を遅くしている原因が見つかると点灯します。クリックするか Ctrl+Alt+Esc を押すと、このウィンドウが再び開きます。[設定] で変更できます。
ask-stay-text-taken = アイコンはプロセッサの忙しさを示し、PC を遅くしている原因が見つかると点灯します。クリックすると、このウィンドウが再び開きます。[設定] で変更できます。
ask-stay-button = 通知領域に残す
ask-stay-quit = 終了

## The menu of the icon in the tray, and what it says when no window opens.

tray-open = Tasklumen を開く
tray-windows = Windows タスク マネージャーを開く
tray-give-up-admin = 管理者の許可を手放す
tray-quit = 終了
tray-no-window = ウィンドウを開けませんでした。代わりに Windows タスク マネージャーを開きます。

## App history (system-pages.md 2.1): what each app used over whole days. "Approximate" is part of the label, because the time is added up from samples.

history-today = 今日
history-clear = 履歴をクリア
history-name = 名前
history-apps = { $count } 個のアプリ
history-cpu = プロセッサ時間 (概算)
history-io = 読み書き
history-net = ネットワーク
history-more = { $count ->
    [0] ほかのアプリと Windows の一部
   *[other] ほか { $count } 個のアプリと Windows の一部
}
history-no-net = ネットワークの使用量を読み取れません。Tasklumen サービスが必要ですが、このアプリの使用中は実行されていませんでした。
history-net-part = ネットワークは Tasklumen サービスの実行中だけ測定されました。
history-nothing = { $days ->
    [1] 今日はまだ何も記録されていません。
   *[other] 直近 { $days } 日間はまだ何も記録されていません。
}
history-off = オフの間は履歴がありません。[設定] でオンにできます。
history-since = { $month } 月 { $day } 日からこの PC で記録しています。それ以前のことはわかりません。

## Look back (system-surfaces.md 2.2). <b>...</b> is the number that the title stresses.

look-title-hour = { $count ->
    [0] 直近 1 時間に PC を遅くしたものはありません。
   *[other] 直近 1 時間に PC が遅くなったのは <b>{ $count } 回</b>です。
}
look-title-day = { $count ->
    [0] 直近 24 時間に PC を遅くしたものはありません。
   *[other] 直近 24 時間に PC が遅くなったのは <b>{ $count } 回</b>です。
}
look-title-week = { $count ->
    [0] 直近 7 日間に PC を遅くしたものはありません。
   *[other] 直近 7 日間に PC が遅くなったのは <b>{ $count } 回</b>です。
}
look-title-month = { $count ->
    [0] 直近 30 日間に PC を遅くしたものはありません。
   *[other] 直近 30 日間に PC が遅くなったのは <b>{ $count } 回</b>です。
}
look-off = 振り返りには履歴が必要です。
look-open-settings = 設定を開く
look-back = 戻る
look-yesterday = 昨日
look-at-yesterday = 昨日 { $time }
look-date = { $month } 月 { $day } 日
look-seconds = { $seconds } 秒
look-minutes = { $minutes } 分
look-hours = { $minutes ->
    [0] { $hours } 時間
   *[other] { $hours } 時間 { $minutes } 分
}
look-gap-times = { $from } – { $to }
look-gap-off = PC の電源がオフでした
look-gap-asleep = PC がスリープ中でした
look-gap-paused = 履歴が一時停止中でした
look-gap-not-running = Tasklumen は実行されていませんでした
look-gap-unknown = ここでは測定していません
look-said = { $time } に Tasklumen が伝えたこと
look-when = { $from } – { $to }、{ $length }。
look-show-app = { $app } を [プロセス] で表示
look-app-gone = { $app } は現在実行されていません。
look-open = 振り返り
look-range-off = 履歴はそれほど長く保存されません。
look-list = PC を遅くしたもの
look-row = { $time }、{ $title }、{ $length }
look-row-day = { $day }、{ $time }、{ $title }、{ $length }
look-picture = { $range }。{ $times }。{ $count ->
    [0] 線より上になったことはありません。
   *[other] 線より上になったのは { $count } 回です。
}
look-picture-gap = { $times }、{ $words }。
look-picture-at = { $day } { $time }
look-picture-waiting = { $range }。{ $times }。

## The command line: `tl history` and `tl ps`.

past-processor = 平均でプロセッサを最も使ったもの
past-memory = 平均でメモリを最も使ったもの
past-nothing = この期間は何も記録されていません。
past-since = 記録開始: { $day } { $time }
past-until = 記録終了: { $day } { $time }
ps-more = ほかに { $count } 個あります。--all を付けると表示します。

## Themes, in Settings. The names of the six further themes are names and are not translated.

theme-title = テーマ
theme-windows = Windows と同じ
theme-light = ライト
theme-dark = ダーク
theme-accent = Windows のアクセント カラーを使う
theme-contrast = Windows のコントラスト テーマがオンです。この選択の代わりにそれが使われます。
theme-replaced = 読みにくいため { $count } 色を置き換えました: { $names }
theme-refused = このファイルは Tasklumen のテーマではありません。

## For the screen reader only

a11y-head = { $head }。{ $text }
a11y-percent = { $value } パーセント
a11y-kilobytes = { $value } キロバイト
a11y-megabytes = { $value } メガバイト
a11y-gigabytes = { $value } ギガバイト
a11y-kilobits = { $value } キロビット
a11y-megabits = { $value } メガビット
a11y-gigabits = { $value } ギガビット
a11y-per-second = 毎秒 { $value }
a11y-hours = { $count } 時間
a11y-minutes = { $count } 分
a11y-seconds = { $count } 秒
a11y-column = { $app }、{ $value }
a11y-column-lit = { $app }、{ $value }、文中で言及
a11y-row-lit = { $name }、文中で言及
a11y-show-in = { $words }、{ $page }で表示
a11y-others = その他すべての合計、{ $value }
a11y-free = 空き、{ $value }
a11y-reading = { $resource }、{ $value }
a11y-reading-of = { $resource }、{ $pct }、{ $value } / { $total }
a11y-reading-over = { $resource }、{ $value }、{ $limit } の線より上
a11y-series = { $title }。現在 { $now }、最小 { $low }、最大 { $high }。
a11y-series-limit = { $title }。現在 { $now }、最小 { $low }、最大 { $high }。線は { $limit }。
a11y-series-none = { $title }。この期間の測定値はありません。
a11y-no-reading = 測定値なし
a11y-hour = 直近 1 時間。{ $count ->
    [0] 線より上の分はありません。
   *[other] 線より上の分は { $count } 分です。
}
a11y-tile = { $app }、{ $value } / { $total }
a11y-missing = { $reading } を読み取れません、{ $why }
a11y-by-app = アプリごとの{ $resource }
a11y-devices = デバイス
a11y-device-lit = { $reading }、「{ $page }」ページで報告
a11y-adapter = { $name }、受信 { $down }、送信 { $up }
a11y-range = 表示する期間
a11y-core = コア { $core }、現在 { $now }、最大 { $high }
a11y-core-two = コア { $core }、1 つ目のスレッドは現在 { $now }、最大 { $high }、2 つ目のスレッドは現在 { $other }、最大 { $other-high }
a11y-thread = スレッド { $core }、現在 { $now }、最大 { $high }
a11y-sorted-a = { $column }で並べ替え、昇順
a11y-sorted = { $column }で並べ替え、大きい順
a11y-sorted-up = { $column }で並べ替え、小さい順

## The names of groups that are parts of Windows
title-shared-host = サービス ホスト ({ $count } 個のサービス)
title-nothing-to-see = （見える文字のない名前）
title-virtual-machines = 仮想マシン

## The command palette (system-pages.md 2.7). { $app } is the name of an app.
palette-field = アプリ、ページ、コマンド、ファイル、ポート
palette-esc = Esc
palette-find = 検索
palette-apps = アプリとプロセス
palette-commands = コマンド
palette-pages = ページ
palette-history = 履歴
palette-numbers = 数値
palette-services = サービス
palette-last = 最近使ったもの
palette-find-path = このファイルやフォルダーを使っているアプリは?
palette-find-port = ポート { $port } を使っているアプリは?
palette-ask-close = { $app } に終了を依頼
palette-end = { $app } を終了…
palette-file = { $app } のファイルの場所を開く
palette-ended = 終了済み
palette-pause-hour = 履歴を 1 時間一時停止
palette-pause-tomorrow = 履歴を明日まで一時停止
palette-save-copy = 履歴のコピーを保存
palette-measure = 今すぐ測定
palette-pause = 数値を一時停止
palette-go-on = 数値を再開
# { $text } is what was typed.
palette-nothing = 「{ $text }」という名前のものはありません。
palette-what = アプリ、ページ、コマンド、サービスの名前、ファイルのパス、またはポート番号を入力してください。

## Find (system-pages.md 2.6): which app uses a file, a folder or a port. <b>...</b> is what the title stresses.
nav-find = ファイル、フォルダー、ポートを使っているものを検索
find-open = ファイルまたはポートを検索
find-back = [プロセス] に戻る
find-title = どのアプリが使っていますか?
find-field = ファイル、フォルダー、またはポート番号
find-choose-file = ファイルを選択
find-choose-folder = フォルダーを選択
find-wrong = パスでもポート番号でもありません。
find-hint-file = ファイルまたはフォルダー
find-hint-file-what = ファイルを削除、移動、名前変更できない理由。ここにドラッグすることもできます。
find-hint-port = ポート番号
find-hint-port-what = この PC でどのアプリが応答しているか (例: 5173)。
find-not-kept = Tasklumen は検索した内容を保存しません。
find-looking = 使っているアプリを探しています…
find-looking-file = このファイルを使っているアプリを探しています…
find-looking-folder = このフォルダーを使っているアプリを探しています…
find-looking-port = ポート { $port } を使っているアプリを探しています…
find-stop = 検索を停止
find-seconds = 最大 3 秒かかります。
find-file = { $app } がこのファイルを開いています。
find-file-many = <b>{ $count } 個のアプリ</b>がこのファイルを開いています。
find-folder = { $app } がこのフォルダー内のものを使っています。
find-folder-many = <b>{ $count } 個のアプリ</b>がこのフォルダー内のものを使っています。
find-port = { $app } がポート { $port } を使っています。
find-port-many = <b>{ $count } 個のアプリ</b>がポート { $port } を使っています。
find-nobody-file = このファイルを開いている<b>アプリはありません</b>。
find-nobody-folder = このフォルダーを使っている<b>アプリはありません</b>。
# Some processes could not be checked, so nothing is said about all apps.
find-nobody-partial = <b>アプリは見つかりませんでした</b>。
find-nobody-port = ポート { $port } を使っている<b>アプリはありません</b>。
find-nobody-port-why = このページは探し続けるため、使い始めたアプリはここに表示されます。
find-port-left = あるアプリがここで接続を閉じました。その後、Windows はポートを数分間保持します。
find-permissions-file = それでも Windows が削除や移動をさせない場合は、ファイルのアクセス許可が原因かもしれません。
find-permissions-folder = それでも Windows が削除や移動をさせない場合は、フォルダーのアクセス許可が原因かもしれません。
find-partial = 一覧が完全ではない可能性があります。
find-partial-file = Windows やほかのユーザーのプロセスの一部は確認できませんでした。
find-partial-folder = Windows やほかのユーザーのプロセスの一部は確認できず、大きなフォルダーは 3 秒以上かかることがあります。
find-partial-stopped = 検索は完了する前に停止しました。
find-only-this-pc = 見えるのはこの PC のアプリだけで、別の PC のアプリは見えません。
find-likely-means = 「おそらく」は、Windows がファイルをこのアプリに関連付けているものの、アプリ自身がそのファイルを必要とすると確認していないことを意味します。
find-again = もう一度確認
find-location = ファイルの場所を開く
find-location-failed = この場所を表示できませんでした。
find-nothing-there = このパスには何もありません。
find-nothing-there-why = 移動、名前変更、または削除された可能性があります。
find-denied = Windows が Tasklumen に確認させません。
find-denied-why = Windows かほかのユーザーのものかもしれません。
find-failed = Tasklumen は確認できませんでした。
find-failed-why = Windows がエラー { $code } を報告しました。
find-ports-failed = ポートを読み取れませんでした。
find-server = このパスは別のコンピューターを指しています: <b>{ $server }</b>。
find-server-why = そこを確認するために、Windows はあなたの名前で { $server } にサインインします。信頼できないサーバーはこれを悪用する可能性があります。
find-server-not-yet = Tasklumen はまだ接続していません。また、見えるのはこの PC のアプリだけで、{ $server } のアプリは見えません。
find-server-no = 確認しない
find-server-yes = { $server } で確認
find-app = アプリ
find-uses = 使用中のもの
find-sure = 確実さ
find-protocol = プロトコル
find-here = この PC
find-there = 相手側
find-certain = 確実
find-likely = おそらく
find-folder-itself = フォルダー自体
# { $file } is the first one, { $count } how many more there are.
find-uses-more = { $file } ほか { $count } 個
find-more = ほか { $count } 個
find-rows-more = ほかに表示していない接続が { $count } 件あります。
find-so-far = これまでに { $count } 個
find-entries = { $count } 項目
find-state-waiting = 接続待ち
find-state-connected = 接続済み
find-state-connecting = 接続中
find-state-closing = 終了中
# UDP, which has no connections.
find-state-open = 開いている
find-no-app = アプリを読み取れません。Tasklumen が確認する前に終了したか、起動したばかりです。
find-no-other-side = まだ相手側はありません。アプリは接続を待っています。
find-no-other-side-udp = UDP には決まった相手側は必要ありません。

## The question of the app while setup removes Tasklumen.

uninstall-ask = 設定と履歴も削除しますか?
uninstall-text = それらは { $folder } にあります。削除した履歴は元に戻せません。残したものは、次に Tasklumen をインストールしたときに再び表示されます。
# A copy for one user removes itself: Windows' own buttons はい, いいえ and キャンセル answer it.
uninstall-own-ask = この PC から Tasklumen を削除しますか?
uninstall-own-data = 設定と履歴は { $folder } にあります。「はい」でそれらも削除し、削除した履歴は元に戻せません。「いいえ」では次に Tasklumen をインストールするときのために残します。「キャンセル」では何も変更しません。
uninstall-own-running = Tasklumen が終了しなかったため、何も削除していません。Windows タスク マネージャーを開いて終了させますか?
uninstall-own-in-use = 次の Tasklumen のファイルをプログラムが使っています: { $files }。ほかは何も削除していません。そのプログラムを閉じてから、もう一度 Tasklumen を削除してください。
uninstall-own-program = Tasklumen を削除しましたが、そのフォルダーは削除できませんでした: { $folder }。自分で削除できます。

## The page Now at the first start.

first-title = お知らせ
first-history = 履歴はこの PC に { $days } 日間保存されます
first-history-text = アプリの名前とその使用量。何も送信されません。
first-off = オフにする
first-settings = すべての設定
