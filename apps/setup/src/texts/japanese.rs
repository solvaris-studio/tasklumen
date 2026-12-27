use super::{Language, Texts};

pub(super) static TEXTS: Texts = Texts {
    language: Language::Japanese,
    title: "Tasklumen セットアップ",

    install: "Tasklumen {version} をインストールする",
    update: "Tasklumen {installed} を {version} に更新する",
    mend: "Tasklumen {version} を確認して修復する",
    about_install: "Tasklumen は、この PC を遅くしているものを表示します。自分専用にインストールし\
                    たコピーが実行中の場合は、セットアップが終了させます。",
    about_service: "全員用の場合、セットアップは Tasklumen をプログラム フォルダーに置き、サービス\
                    を追加します。サービスは Tasklumen が必要とする間だけ動き、Windows がほかの誰に\
                    も見せない情報を読み取ります。",
    about_replacement: "Windows タスク マネージャーはそのまま残ります。すべてのユーザー用のコピーで\
                        は、Ctrl+Shift+Esc でどちらを開くかを設定で選べます。",
    about_update: "ファイルを入れ替える間、セットアップは Tasklumen を終了させます。新しいバージョ\
                   ンがこの PC で動かない場合は、古いバージョンに戻ります。",
    about_mend: "セットアップは、このバージョンのすべてのファイルを自身のコピーと比べ、破損または不\
                 足しているものを置き換えます。",
    privacy: "プライバシー ポリシー",
    for_all: "この PC の全員用にインストールする",
    for_me: "自分専用にインストールする",
    for_me_note: "管理者は必要ありません。このコピーでは、Windows やほかのユーザーについて見える情\
                  報が少なくなります。",
    start_update: "更新する",
    start_mend: "確認して修復する",
    administrator: "Windows が管理者の許可を求めます。",
    update_check: "1 日に 1 回新しいバージョンを確認する",

    installing: "Tasklumen をインストールしています",
    updating: "Tasklumen を更新しています",
    mending: "Tasklumen を確認しています",
    removing: "Tasklumen を削除しています",
    replacing: "Windows の設定を変更しています",
    copying: "ファイルをコピーしています",
    service: "サービスを設定しています",
    launcher: "Tasklumen を開くプログラムを入れ替えています",
    closing: "Tasklumen を終了しています",
    starting: "Tasklumen を起動しています",
    finishing: "仕上げをしています",
    going_back: "うまくいきませんでした。すべてを元に戻しています。",
    taking_away: "ファイルを削除しています",
    stay_on: "セットアップが Tasklumen のファイルを変更しています。少し時間がかかります。",

    held_open: "別のプログラムが Tasklumen のファイルを使っています",
    held_open_by: "{programs} が {file} を開いています。そのプログラムを閉じて、もう一度お試しくだ\
                   さい。",
    held_open_by_unknown: "あるプログラムが {file} を開いていますが、どのプログラムかは Windows に\
                           もわかりません。ほかのプログラムを閉じて、もう一度お試しください。",
    try_again: "もう一度試す",
    stop: "中止してすべて元に戻す",
    other_copy: "Tasklumen の別のコピーが実行中です",
    other_copy_text: "このインストールのものではありません。時計の横にあるアイコンを右クリックし、\
                      「終了」を選んで終了させてください。",
    is_closed: "終了しました",
    app_stays: "Tasklumen が終了しません",
    app_stays_text: "もう少し待つか、Windows タスク マネージャーで終了させてください。このまま続け\
                     ると、設定と履歴はこの PC に残ります。",
    wait_longer: "もう少し待つ",
    open_task_manager: "Windows タスク マネージャーを開く",
    go_on: "このまま続ける",
    older: "より新しいバージョンがインストールされています",
    older_text: "この PC にはバージョン {installed} があり、{version} はそれより古いものです。古い\
                 バージョンでは一部の設定を読み取れない可能性があります。",
    install_older: "古いバージョンをインストールする",

    installed: "Tasklumen {version} をインストールしました",
    in_start_menu: "スタート メニューから開けます。",
    close_other_first: "Tasklumen の別のコピーがまだ実行中です。スタート メニューからこのコピーを開\
                        く前に、終了させてください。",
    in_order: "Tasklumen {version} に問題はありません",
    in_order_text: "すべてのファイルが正しく、サービスも応答しています。",
    removed: "Tasklumen を削除しました",
    data_stays: "設定と履歴はまだこのフォルダーにあり、削除できます: {folder}",
    later: "まだ使用中のファイルは、次に Windows を起動したときに削除されます。",
    previous_is_gone: "Windows は再び標準のタスク マネージャーを開きます。Tasklumen の前に開いてい\
                       たツールはもうありません: {tool}",
    other_tool_stays: "現在は Windows タスク マネージャーの代わりに別のツールが開くため、セットアッ\
                       プはそのままにしました: {tool}",
    for_all_already: "Tasklumen はこの PC の全員用にインストールされています",
    for_all_already_text: "自分専用の 2 つ目のコピーが開くことはありません。スタート メニューにある\
                           ものをお使いください。",

    not_installed: "Tasklumen をインストールできませんでした",
    not_updated: "Tasklumen を更新できませんでした",
    not_mended: "Tasklumen を修復できませんでした",
    not_removed: "Tasklumen を削除できませんでした",
    not_replaced: "Windows タスク マネージャーの代わりに Tasklumen を開くことはできません",
    not_given_back: "Windows タスク マネージャーを元に戻せませんでした",
    nothing_changed: "何も変更されていません。",
    unfinished: "まだ問題が残っています。もう一度セットアップを起動するか、Windows の設定を開いてア\
                 プリに移動し、Tasklumen の「変更」を選んでください。",
    by_hand: "Ctrl+Shift+Esc で何も開かない場合は、管理者としてターミナルを開き、次のコマンドを実行\
              してください。その後は、Windows が標準のタスク マネージャーを再び開きます:",
    misuse: "セットアップは何をすればよいかわかりません",
    misuse_text: "名前の後に何も付けずに起動してください。",
    show_details: "詳細を表示する",
    hide_details: "詳細を隠す",

    busy: "セットアップはすでに実行中です。終わるまで待ってから、もう一度お試しください。",
    no_administrator: "これには管理者の許可が必要ですが、この PC の Windows はそれを求めません。管\
                       理者のアカウントでサインインし、そこでセットアップを起動してください。",
    windows_says: "Windows からのメッセージ: {message}",
    journal_of: "バージョン {version} のセットアップがここで処理を始め、終えていません。そのバージ\
                 ョンか、より新しいバージョンのセットアップをもう一度起動してください。",
    journal_of_unknown: "より新しいセットアップがここで処理を始め、終えていません。最新バージョンの\
                         セットアップをダウンロードして起動してください。",
    not_ours: "これはセットアップが作成したものではないため、そのままにします: {path}",
    damaged: "Tasklumen のファイルが破損しているか、不足しています。セットアップをもう一度ダウンロ\
              ードして起動してください。",
    blocked: "{file} はこの PC で実行できません。セキュリティ プログラムか組織のルールが止めている\
              可能性があります。",
    service_is_silent: "Tasklumen サービスが応答しません。",
    app_stayed: "Tasklumen を終了できませんでした。",
    no_user: "ここには誰もサインインしていないため、新しいバージョンが動くことを確かめられません。",
    not_proven: "新しいバージョンはこの PC で動きませんでした。",
    package: "更新が破損しているか、Tasklumen の開発元のものではありません。",
    not_local: "更新はこの PC のドライブに置く必要があります。",
    too_old: "このバージョンはもうインストールできません。最新のものをダウンロードしてください。",
    newer_is_there: "より新しいバージョン {installed} がインストールされています。",
    step_failed: "手順の 1 つがうまくいきませんでした。",
    only_installed: "これができるのは、プログラム フォルダーにあるコピーだけです。",
    only_without_administrator: "自分専用のコピーは、管理者の許可なしでインストールします。セットア\
                                 ップを通常の方法で起動してください。",
    safe_mode: "Windows がセーフ モードです。",
    unusual_path: "プログラム フォルダーのパスに、Windows のスケジュールされたタスクが扱えない文字\
                   があります。",
    path_filter: "別のツールが、Windows がタスク マネージャーを起動する方法を変更しています。",
    policy: "組織がタスク マネージャーを開くことを許可していません。",
    app_locker: "この PC には実行できるプログラムを決めるルールがあります。それがいつでも \
                 Tasklumen を止める可能性があり、その場合はどのタスク マネージャーも開きません。",
    other_tool: "Windows タスク マネージャーの代わりにこのツールが開きます。これを使わなくなること\
                 に、まだ同意していません: {tool}",
};
