### Tasklumen in Japanese: the sentences, buttons and reasons. The same names, marks and values as en-verdicts.ftl.
### The words of Windows in Japanese: メモリ, ディスク, ドライブ, タスク マネージャー, Windows セキュリティ.
### Polite form (です・ます). Full-width punctuation, no space before it. A space between Japanese and a value.
### Japanese has one plural form; a selector stays only where English says something else for 0.

verdict-checking = PC の状態を確認しています…
verdict-calm = PC は正常に動作しています。<br/>測定できる範囲で、遅くしているものはありません。
verdict-calm-with-note = PC は正常に動作しています。<br/>お知らせ:
verdict-unsure-normal = 何が遅く感じられるのかわかりません。プロセッサ、メモリ、ディスクは正常に見えます。
verdict-unsure-busy = PC は忙しいですが、目立った原因は見当たりません。
verdict-unsure-missing = 確かではありません: 現在 { $count } 件の測定値がありません。
verdict-unsure-back = まだ確かではありません: 少し前まで一部の測定値がありませんでした。

mem-low-named = PC の<res>メモリ</res>が不足しています: 空き { $free } / { $total }。<br/><lit>{ $app }</lit> が最も多く使っています ({ $size })。
mem-low-growing = PC の<res>メモリ</res>が不足しています。<br/><lit>{ $app }</lit> が { $from } から { $to } に増えました。
mem-low = PC の<lit>メモリ</lit>が不足しています: 空き { $free } / { $total }。
mem-commit = PC の<lit>メモリ</lit>がほぼ使い切られています。追加のメモリとして使われるディスク領域も含みます。
mem-commit-event = PC の<lit>メモリ</lit>がこの数分間、ほぼ使い切られていました。
mem-growing-minutes = <lit>{ $app }</lit> が使う<res>メモリ</res>が増え続けています: { $minutes } 分間で { $from } から { $to } に。
mem-growing-hours = <lit>{ $app }</lit> が使う<res>メモリ</res>が増え続けています: { $hours } 時間で { $from } から { $to } に。

cpu-named = <res>プロセッサ</res>の使用率は { $pct } です。<br/><lit>{ $app }</lit> がそのうち { $share } を使っています。
cpu-foreground = <lit>{ $app }</lit> が多くの処理をしています: <res>プロセッサ</res>の { $share } を使っています。
cpu-many = <lit>プロセッサ</lit>の使用率は { $pct } です。{ $count } 個のアプリが大部分の処理を分け合っています。
cpu-busy = <lit>プロセッサ</lit>の使用率は { $pct } です。
cpu-driver = <lit>プロセッサ</lit>がハードウェアの信号の処理で忙しくなっています。デバイスかそのドライバーを確認する必要があるかもしれません。

disk-busy-named = <res>ディスク</res>が限界まで使われています。<br/><lit>{ $app }</lit> が最も多く読み書きしています ({ $speed })。
disk-busy-likely = <lit>ディスク</lit>が限界まで使われています。<br/>{ $app } が最も多く読み書きしているようです。
disk-busy = <lit>ディスク</lit>が限界まで使われているため、アプリやファイルを開くのに時間がかかります。
disk-slow = <lit>ディスク</lit>の応答がとても遅くなっています: 要求ごとに { $latency } かかります。
disk-silent = <lit>ディスク</lit>が応答していません。それを必要とするアプリは待つしかありません。

throttle-heat = <lit>PC</lit> が熱くなり、通常の { $pct } の速度に落ちています。
throttle-power = PC が<lit>プロセッサ</lit>を通常の速度の { $pct } に抑えています。
throttle-saver = <lit>PC</lit> が省電力のため、遅くなっています。

update-installing = <lit>Windows</lit> が更新プログラムをインストールしています。<br/><res>プロセッサ</res>の { $pct } を使っています。
update-installing-disk = <lit>Windows</lit> が更新プログラムをインストールしています。<br/><res>読み書き</res>の { $pct } を占めています。
update-maintenance = <lit>Windows</lit> が更新プログラムのメンテナンスをしています。<br/><res>プロセッサ</res>の { $pct } を使っています。
update-maintenance-disk = <lit>Windows</lit> が更新プログラムのメンテナンスをしています。<br/><res>読み書き</res>の { $pct } を占めています。
update-running = <lit>Windows</lit> が更新プログラムをインストールしています。

av-scan = <lit>Windows セキュリティ</lit>がファイルをスキャンしています。<br/><res>プロセッサ</res>の { $pct } を使っています。
av-scan-disk = <lit>Windows セキュリティ</lit>がファイルをスキャンしています。<br/><res>読み書き</res>の { $pct } を占めています。
av-scan-plain = <lit>Windows セキュリティ</lit>がファイルをスキャンしています。
av-busy = <lit>Windows セキュリティ</lit>が<res>プロセッサ</res>の { $pct } を使っています。

gpu-busy = <res>グラフィックス カード</res>の使用率は { $pct } です。<br/><lit>{ $app }</lit> が最も多く使っています。
gpu-busy-generic = <lit>グラフィックス カード</lit>の使用率は { $pct } です。
gpu-memory = <lit>グラフィックス メモリ</lit>がほぼいっぱいです: { $size } / { $total }。

startup-busy = <lit>PC</lit> はまだ起動中です。{ $count } 個のアプリが開いています。

space-critical = <lit>ドライブ { $drive }</lit> がいっぱいです: 空きは { $free } だけです。Windows が正しく動作しない可能性があります。

net-full = <lit>ネットワーク接続</lit>が限界まで使われているため、ページやダウンロードが遅くなることがあります。
net-full-named = <res>ネットワーク接続</res>が限界まで使われています。<br/><lit>{ $app }</lit> が最も多く使っています ({ $speed })。
net-loss = <lit>ネットワーク</lit>が不安定です: データの { $pct } を再送する必要がありました。
net-offline = <lit>PC</lit> はインターネットに接続されていません。

hung-named = <lit>{ $app }</lit> が応答していません。
hung-many = <lit>{ $count } 個のアプリ</lit>が応答していません。

## Only ever an "also" line. No subject, so no <lit>.

cpu-one-core = { $app } が<res>プロセッサ</res>の一部を限界まで使っています。これ以上速くはならないかもしれません。
disk-busy-other = <res>ドライブ { $drive }</res> が限界まで使われています。
gpu-own = { $app } が<res>グラフィックス カード</res>をすべて使っています。ゲームや動画編集では普通のことです。
space-low = <res>ドライブ { $drive }</res> がほぼいっぱいです: 空き { $free } / { $total }。
update-restart = 更新プログラムのインストールを完了するには Windows の再起動が必要です。

## The reason (proof.md 3). Never with the name of the app, because the sentence has it.

why-easing = 少し前より良くなっています。はっきり良い状態が続くと、このメッセージは消えます。
why-mem-paging = Windows はメモリの代わりにディスクから 1 秒に { $count } 回読み込む必要があります。この PC では、残りが { $limit } 以下になるとメモリ不足です。
why-mem-limit = この PC では、残りが { $limit } 以下になるとメモリ不足です。そうなるとアプリの応答が遅くなることがあります。
why-mem-low-growing = 空き { $free } / { $total }。この PC では、残りが { $limit } 以下になるとメモリ不足です。
why-mem-commit = ディスク上の追加メモリを含めて { $size } / { $total } を使用中です。使い切ると、アプリが開かなかったり、予告なく閉じたりすることがあります。
why-mem-commit-event = Windows がこれを報告しました。アプリが自動的に閉じた可能性があります。
why-mem-growing-service = メモリが増え続け、ほとんど解放されていません。PC を再起動すると、このメモリは解放されます。
why-mem-growing = メモリが増え続け、ほとんど解放されていません。作業によっては普通のことです。
why-cpu-foreground = このアプリを使用中なので、普通のことかもしれません。ほかのアプリは待たされることがあります。
why-cpu-most = ほかのすべてのアプリを合わせたより多い量です。ほかのアプリは待たされることがあります。
why-cpu-busy = プロセッサがこれほど忙しいと、すべての応答が遅くなることがあります。
why-app-unknown = 今のところ、どのアプリが最も多く使っているかはわかりません。
why-cpu-driver-one = プロセッサの一部が、時間の { $pct } をデバイスの信号に使っています。通常は数パーセントです。
why-cpu-driver = デバイスの信号がプロセッサ時間の { $pct } を占めています。通常は数パーセントです。
why-disk-silent = ディスクは { $count } 秒間忙しいまま、要求を 1 つも完了していません。よく起きる場合は、大切なファイルを別のディスクにコピーしてください。
why-disk-wait = ディスクへの要求ごとに { $latency } かかっています。このディスクでは { $limit } 未満が普通です。
why-disk-likely = ディスクへの要求ごとに { $latency } かかっていますが、普通は { $limit } 未満です。どのアプリかは Tasklumen には推測しかできません。
why-disk-slow = ディスク { $drive } では { $limit } 未満が普通です。よく起きる場合は、大切なファイルを別のディスクにコピーしてください。
why-disk-slow-plain = このディスクでは { $limit } 未満が普通です。よく起きる場合は、大切なファイルを別のディスクにコピーしてください。
why-throttle-heat = プロセッサは冷えるまで速度を落とします。その間、すべてのアプリが遅くなります。
why-throttle-power-battery = PC はバッテリーで動作しており、多くのノート PC はこのとき遅くなります。充電器をつなぐと改善することがあります。
why-throttle-power = 熱、充電器の電力不足、電源の設定、PC メーカーによる制限が考えられます。
why-throttle-power-desktop = 熱、電源の設定、PC メーカーによる制限が考えられます。
why-throttle-saver = Windows が省電力に設定されています。バッテリー残量は { $pct } です。
why-throttle-saver-on = Windows が省電力に設定されています。いつでも変更できます。
why-update-long = いつもより時間がかかっています。PC を再起動すると改善することがあります。
why-update = 更新プログラムはしばらく PC を使い、その後自動的に終わります。作業を続けてかまいません。
why-av-scan = スキャンはしばらく PC を使い、その後自動的に終わります。作業を続けてかまいません。
why-av-busy = Windows セキュリティはアプリが開いたり変更したりするすべてのファイルを確認するため、大量のファイルのコピーや展開で忙しくなります。
why-gpu-shared = 大部分を使っているアプリはありません。
why-gpu-busy-one = その間、このカード上の動画やウィンドウがカクつくことがあります。この PC には別のカードもあります。
why-gpu-busy = その間、動画やほかのアプリがカクつくことがあります。
why-gpu-memory = 使い切ると、ゲームや動画がカクつくことがあります。
why-startup = 通常は数分で良くなります。
why-space = Windows は更新プログラムや自身のファイルのために、ここに空き領域を必要とします。
why-space-memory = Windows はここの空き領域を追加のメモリとして使います。
why-net-full-service = 接続は現在 { $speed } / { $limit } を転送しています。どのアプリが使っているかは Tasklumen サービスでしか表示できません。
why-net-full = 接続は現在 { $speed } / { $limit } を転送しています。
why-net-loss = よくある原因は、Wi-Fi の電波が弱い、ケーブルがゆるい、ルーターの負荷が高い、などです。
why-net-offline = ケーブルか Wi-Fi の接続を確認してください。インターネットを必要としないアプリは動作を続けます。
why-hung-seconds = ウィンドウが { $count } 秒間応答していません。アプリはまだ処理を終えるかもしれません。
why-hung-minutes = ウィンドウが { $minutes } 分間応答していません。アプリはまだ処理を終えるかもしれません。
why-hung-hours = ウィンドウが { $hours } 時間応答していません。
why-hung-many = まだ処理を終えるかもしれません。
why-unsure-over = プロセッサ、メモリ、ディスクは再び正常に見えます。
why-unsure-cpu-one = この 20 秒間、プロセッサの使用率は { $pct } で、その半分以上が 1 つのアプリによるものでした。ほかのアプリの応答が少し遅くなることがあります。
why-unsure-cpu = この 20 秒間、プロセッサの使用率は平均 { $pct } でした。アプリの応答が少し遅くなることがあります。
why-unsure-disk = この 20 秒間、ディスクは時間の { $pct } で忙しく、要求ごとに { $latency } かかりました。ファイルを開いたり保存したりするのに時間がかかることがあります。
why-unsure-mem = この 20 秒間、メモリの空きは { $free } / { $total } でした。アプリの切り替えに時間がかかることがあります。
why-unsure-missing = ありません: { $names }。
why-unsure-back = すべての測定値が戻りました。あと数秒かかります。
why-unsure-speed = ただし、PC がプロセッサを通常の速度の { $pct } に抑えています。そのせいで遅く感じるのかもしれません。
why-unsure-low = ただし、プロセッサの使用率は { $pct } で、その一部はほかのアプリに譲る処理です。そのせいで遅く感じるのかもしれません。
why-unsure-also = 下の行が関係しているかもしれません。関係がない場合は、遅いときに 1 分間記録してください。
why-unsure-normal = できれば、遅いときに 1 分間記録してください。手伝ってくれる人がファイルで何が起きたかを確認できます。

## The names of missing readings, for $names and for the full list.

list-join = { $first }、{ $second }
reading-processor = プロセッサ
reading-memory = メモリ
reading-disk = ディスク
reading-network = ネットワーク
reading-graphics = グラフィックス カード
reading-hung = 応答しないアプリ
reading-services = Windows のサービス
reading-events = Windows のイベント
reading-power = 電源と速度の制限

## How sure (proof.md 4): how certain Tasklumen is of its answer. Nothing about security.

sure-high-seconds = 確度: 高 ({ $count } 秒間測定)。
sure-medium-seconds = 確度: 中 ({ $count } 秒間測定)。
sure-high-minutes = 確度: 高 ({ $count } 分間測定)。
sure-medium-minutes = 確度: 中 ({ $count } 分間測定)。
sure-high-hours = 確度: 高 ({ $count } 時間測定)。
sure-medium-hours = 確度: 中 ({ $count } 時間測定)。
sure-high-reported = 確度: 高 (Windows の報告)。
sure-medium-reported = 確度: 中 (Windows の報告)。
sure-early = 暫定の結果です。測定中: { $count } / { $needed } 秒。
sure-early-once = 暫定の結果です。{ $count } 秒間しか測定していません。
label-early = 暫定の結果、測定中
label-ended = 少し前の状態です。再測定しています
measured-seconds = { $count } 秒間測定しました。
measured-minutes = { $count } 分間測定しました。
measured-hours = { $count } 時間測定しました。
checking-progress = { $count } / { $needed } 秒

## The note under the button (proof.md 5), and labels of buttons and links.

note-close-memory = 約 { $size } が空きます。先にアプリで作業を保存してください: すべてのアプリが確認するわけではありません。
note-close-processor = プロセッサの約 { $share } が空きます。先にアプリで作業を保存してください: すべてのアプリが確認するわけではありません。
note-close = 先にアプリで作業を保存してください: すべてのアプリが確認するわけではありません。
note-reopen = 先にアプリで作業を保存してください: すべてのアプリが確認するわけではありません。開き直すと、たいていメモリの使用量が減ります。
note-hung-explorer = 少し待つほうが安全です。閉じると、タスク バーとデスクトップも閉じます。
note-hung = そこで閉じることができます。保存していない作業は失われます。
note-hung-many = そこで閉じることができます。保存していない作業は失われます。
note-processes = すべてのアプリを、忙しい順に表示します。
note-processes-plain = すべてのアプリとその使用量を表示します。
note-startup = サインイン時に起動するアプリをそこで選べます。
note-settings-update = 更新プログラムをそこで一時停止できます。
note-settings-maintenance = インストールされた更新プログラムをそこで確認できます。
note-settings-scan = Windows セキュリティのスキャンをそこで確認できます。
note-settings-security = Windows セキュリティの動作をそこで確認できます。
note-settings-saver = 省電力をそこでオフにできます。
note-settings-storage = 何が領域を使っているかを Windows がそこで表示します。
note-settings-network = 接続をそこで確認できます。
note-cooling = 役に立つかもしれない簡単な手順を表示します。
note-record = 何も送信されません。記録は保存したときだけ残ります。
action-ask-close = { $app } に終了を依頼
action-show-app = このアプリを表示
action-about-service = サービスについて
action-show-memory = メモリを使っているものを表示
action-show-processes = 使用量順にアプリを表示
action-show-details = プロセスの詳細を表示
action-show-performance = パフォーマンスを表示
action-show-startup = スタートアップ アプリを表示
action-open-settings = Windows の設定を開く
action-open-security = Windows セキュリティを開く
action-cooling-help = 冷却のヒントを表示
action-record = この PC で 1 分間記録
action-feels-slow = まだ遅い
nav-look-back = 振り返り

## The picture (proof.md 6).

title-windows-update = Windows Update
title-windows-security = Windows セキュリティ
chart-disk = 直近 1 分間のディスク
now-in-all = 合計
now-no-app = どのアプリも使っていません
now-ago-minutes = { $minutes } 分前
now-ago-hours = { $hours } 時間前

## The last hour on the calm page (proof.md 7).

now-hour-line = この線より上では PC が遅く感じられることがあります
now-hour-gap-before = 記録なし
now-hour-gap = Tasklumen は実行されていませんでした
now-hour-gap-inside = ここでは測定していません
span-seconds = { $count } 秒
span-minutes = { $count } 分
span-hours = { $count } 時間

## Short titles (proof.md 8). They have no tense: they are right for now and for last week.

short-with-app = { $what }: { $app }
short-with-app-likely = { $what } (おそらく { $app })
short-memory = メモリ不足
short-commit = メモリがほぼ枯渇
short-growing = メモリが増加
short-processor = プロセッサが高負荷
short-driver = デバイスによるプロセッサ負荷
short-one-core = プロセッサの一部が限界
short-disk = ディスクが高負荷
short-drive-busy = ドライブ { $drive } が高負荷
short-disk-slow = ディスクが低速
short-heat = 熱による速度低下
short-power = 電源の制限による速度低下
short-saver = 省電力がオン
short-update = Windows の更新
short-restart = 更新のため再起動が必要
short-scan = セキュリティ スキャン
short-security = Windows セキュリティが高負荷
short-graphics = グラフィックス カードが高負荷
short-graphics-memory = グラフィックス メモリがほぼいっぱい
short-startup = PC の起動中
short-space-low = ドライブ { $drive } がほぼいっぱい
short-space = ドライブ { $drive } がいっぱい
short-network = ネットワークが限界
short-loss = ネットワークが不安定
short-offline = インターネットなし
short-hung = アプリが応答なし
short-hung-many = 複数のアプリが応答なし
short-calm = 正常に動作中
short-unsure = 高負荷、原因不明
short-no-reading = 測定値なし
short-marked-slow = 遅いと記録
short-checking = 確認中

## The first line of a Performance page (proof.md 11). $name and $drive come from the page.

head-processor-slowed = <res>プロセッサ</res>の使用率は { $pct } で、通常の速度の { $limit } に抑えられています。
head-processor-low = <res>プロセッサ</res>の使用率は { $pct } で、その一部はほかのアプリに譲る処理です。
head-processor-normal = <res>プロセッサ</res>の使用率は { $pct } です。これは正常です。
head-processor = <res>プロセッサ</res>の使用率は { $pct } です。
head-memory-low = <res>メモリ</res>が少なくなっています: 空き { $free } / { $total }。
head-memory-commit = <res>メモリ</res>がほぼ使い切られています: ディスク上の追加メモリを含めて { $size } / { $total } を使用中。
head-memory-normal = <res>メモリ</res>: 空き { $free } / { $total }。十分です。
head-memory = <res>メモリ</res>: 空き { $free } / { $total }。
head-disk-silent = <res>ディスク { $drive }</res> は { $count } 秒間忙しいまま、要求を 1 つも完了していません。
head-disk-plain = <res>ディスク { $drive }</res> は時間の { $pct } で使用中です。
head-disk-fast = <res>ディスク { $drive }</res> は時間の { $pct } で使用中で、応答は速いです: 要求ごとに { $latency }。
head-disk-normal = <res>ディスク { $drive }</res> は時間の { $pct } で使用中です。これは正常です。
head-disk = <res>ディスク { $drive }</res> は時間の { $pct } で使用中です。要求ごとに { $latency } かかります。
head-network-full = <res>{ $name }</res> は { $speed } / { $limit } を転送しています。
head-network-loss = <res>{ $name }</res> は不安定です: データの { $pct } を再送する必要がありました。
head-network = <res>{ $name }</res>: 受信 { $down }、送信 { $up }。
head-graphics-memory = <res>{ $name }</res> のメモリが不足しています: { $size } / { $total } を使用中。
head-graphics-normal = <res>{ $name }</res> の使用率は { $pct } です。これは正常です。
head-graphics = <res>{ $name }</res> の使用率は { $pct } です。
head-missing = <res>{ $name }</res>: 現在、測定値はありません。

## The lines in the charts (proof.md 11).

line-busy = ここから高負荷
line-low = ここからほぼいっぱい
line-slow = ここから低速: { $limit }
line-full = ここから満杯とみなす: { $limit }

## The processes inside an app (proof.md 12).

role-main = メイン プロセス
row-window-more = { $title } ほか { $count } 件
row-more = ほか { $count } 個のプロセス
