//! The only thing that the launcher ever shows: that neither task manager could be opened, what
//! Windows says about it, and how everything can be put in order by hand.

use super::facts::somebody_is_there;
use tasklumen_ipc::names::PRODUCT;
use tasklumen_ipc::win::error::WinError;
use tasklumen_ipc::win::language::{self, Language, embedded_message};
use tasklumen_ipc::win::replacement::repair_line;
use tasklumen_ipc::win::wide::Wide;
use windows::Win32::UI::WindowsAndMessaging::{
    MB_ICONERROR, MB_RIGHT, MB_RTLREADING, MB_SETFOREGROUND, MB_TOPMOST, MessageBoxW,
};

pub(super) fn show(error: WinError) {
    if !somebody_is_there() {
        return;
    }
    let language = language::of_windows();
    let (Ok(text), Ok(title)) = (Wide::new(text(language, error)), Wide::new(PRODUCT)) else {
        return;
    };
    let mut style = MB_ICONERROR | MB_SETFOREGROUND | MB_TOPMOST;
    if language.is_from_right() {
        style |= MB_RTLREADING | MB_RIGHT;
    }
    // SAFETY: both texts end with a 0 and outlive the call.
    unsafe { MessageBoxW(None, text.pcwstr(), title.pcwstr(), style) };
}

fn text(language: Language, error: WinError) -> String {
    let words = Words::of(language);
    let mut message = error.message();
    if language.is_from_right() {
        message = embedded_message(&message);
    }
    format!(
        "{}\n\n{}\n{message}\n\n{}\n\n{}",
        words.nothing_opened,
        words.windows_says,
        words.repair,
        repair_line()
    )
}

/// Compiled in, so that the message needs nothing that could be missing too.
struct Words {
    nothing_opened: &'static str,
    /// Before the text of Windows.
    windows_says: &'static str,
    /// Before the line that the user can type.
    repair: &'static str,
}

impl Words {
    const fn of(language: Language) -> Self {
        match language {
            Language::English => Self {
                nothing_opened: "Neither Tasklumen nor Windows Task Manager could be opened.",
                windows_says: "Windows says:",
                repair: "If this happens again, open a terminal as administrator and run this \
                         command. After that, Windows opens its own Task Manager again:",
            },
            Language::German => Self {
                nothing_opened: "Weder Tasklumen noch der Windows-Task-Manager konnte geöffnet \
                                 werden.",
                windows_says: "Windows meldet:",
                repair: "Wenn das wieder geschieht, öffnen Sie ein Terminal als Administrator und \
                         führen Sie diesen Befehl aus. Danach öffnet Windows wieder seinen \
                         eigenen Task-Manager:",
            },
            Language::Hebrew => Self {
                nothing_opened: "לא ניתן היה לפתוח את Tasklumen, וגם לא את מנהל המשימות של \
                                 Windows.",
                windows_says: "ההודעה של Windows:",
                repair: "אם זה קורה שוב, פתחו טרמינל כמנהל והריצו את הפקודה הזאת. אחריה Windows \
                         יפתח שוב את מנהל המשימות שלו:",
            },
            Language::Spanish => Self {
                nothing_opened: "No se pudo abrir ni Tasklumen ni el Administrador de tareas de \
                                 Windows.",
                windows_says: "Mensaje de Windows:",
                repair: "Si vuelve a ocurrir, abre un terminal como administrador y ejecuta este \
                         comando. Después, Windows volverá a abrir su propio Administrador de \
                         tareas:",
            },
            Language::French => Self {
                nothing_opened: "Ni Tasklumen ni le Gestionnaire des tâches de Windows n’ont pu \
                                 être ouverts.",
                windows_says: "Message de Windows :",
                repair: "Si cela se reproduit, ouvrez un terminal en tant qu’administrateur et \
                         exécutez cette commande. Windows ouvrira ensuite de nouveau son propre \
                         Gestionnaire des tâches :",
            },
            Language::Portuguese => Self {
                nothing_opened: "Não foi possível abrir o Tasklumen nem o Gerenciador de Tarefas \
                                 do Windows.",
                windows_says: "Mensagem do Windows:",
                repair: "Se isso acontecer de novo, abra um terminal como administrador e execute \
                         este comando. Depois disso, o Windows volta a abrir o próprio \
                         Gerenciador de Tarefas:",
            },
            Language::Russian => Self {
                nothing_opened: "Не удалось открыть ни Tasklumen, ни Диспетчер задач Windows.",
                windows_says: "Сообщение Windows:",
                repair: "Если это повторится, откройте терминал от имени администратора и \
                         выполните эту команду. После этого Windows снова будет открывать свой \
                         Диспетчер задач:",
            },
            Language::Chinese => Self {
                nothing_opened: "无法打开 Tasklumen，也无法打开 Windows 任务管理器。",
                windows_says: "Windows 的消息：",
                repair: "如果再次出现此问题，请以管理员身份打开终端并运行以下命令。之后 Windows \
                         会恢复使用自带的任务管理器：",
            },
            Language::Japanese => Self {
                nothing_opened: "Tasklumen も Windows タスク マネージャーも開けませんでした。",
                windows_says: "Windows からのメッセージ:",
                repair: "この問題が再び起きる場合は、管理者としてターミナルを開き、次のコマンドを\
                         実行してください。その後は、Windows が標準のタスク マネージャーを再び\
                         開きます:",
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Foundation::ERROR_ACCESS_DENIED;

    #[test]
    fn everybody_gets_the_error_and_the_way_out() {
        let error = WinError::new("open Windows Task Manager", ERROR_ACCESS_DENIED);
        for language in Language::ALL {
            let text = text(language, error);
            assert!(text.contains(&error.message()), "{text}");
            // Without marks of direction, because people copy it from here.
            assert!(text.ends_with(&format!("\n\n{}", repair_line())), "{text}");
            // A line that was broken in the source.
            assert!(!text.contains("  "), "{text}");
        }
    }

    #[test]
    fn every_language_has_words_of_its_own() {
        for (number, language) in Language::ALL.into_iter().enumerate() {
            let words = Words::of(language);
            assert!(words.nothing_opened.contains(PRODUCT), "{language:?}");
            for text in [words.nothing_opened, words.windows_says, words.repair] {
                assert!(!text.is_empty() && text.trim() == text, "{language:?}");
            }
            for other in Language::ALL.into_iter().skip(number + 1) {
                let other = Words::of(other);
                assert_ne!(words.nothing_opened, other.nothing_opened, "{language:?}");
                assert_ne!(words.windows_says, other.windows_says, "{language:?}");
                assert_ne!(words.repair, other.repair, "{language:?}");
            }
        }
    }
}
