### Tasklumen in Russian: the texts of the interface. The same names, marks and values as en-interface.ftl.
### The words of Windows in Russian, and "вы". A button says what happens when it is pressed.
### A message that is missing here is shown in English. A test makes sure that none is.

## Navigation and title bar

nav-now = Сейчас
nav-processes = Процессы
nav-performance = Производительность
nav-history = Журнал приложений
nav-startup = Автозагрузка
nav-users = Пользователи
nav-details = Подробности
nav-services = Службы
nav-settings = Параметры
nav-fold = Показывать только значки
nav-unfold = Показывать названия
search = Поиск процессов
search-history = Поиск приложений
search-startup = Поиск в автозагрузке
search-users = Поиск пользователей
search-services = Поиск служб
search-settings = Поиск в параметрах
search-short = Поиск
search-clear = Очистить поиск
window-minimize = Свернуть
window-maximize = Развернуть
window-restore = Восстановить
window-close = Закрыть
# The demo in a browser. The second stands after "was not saved:", as the reason.
demo-opens-window = Это демоверсия. На настоящем ПК здесь откроется другое окно.
demo-saves-nothing = демоверсия не сохраняет файлы.

## Resources. The same five words everywhere.

resource-processor = Процессор
resource-memory = Память
resource-disk = Диск
resource-network = Сеть
resource-graphics = Видеокарта

## Now

also = Также:
now-others = все остальные
now-free = свободно
now-recommended = рекомендуется
now-now = сейчас
now-ago = { $seconds } с назад
now-hour = Последний час, поминутно
now-hour-event = { $time } { $title }, { $length }
now-asked = Запрос отправлен. Возможно, { $app } ждёт вашего ответа.
now-closed = { $app } закрылось.
evidence-open = Показать, что измерено
evidence-title = Что измерено
evidence-reading = Измерение
evidence-value = Значение
evidence-limit = Порог
evidence-held = В течение
evidence-seconds = { $count } с
evidence-minutes = { $count } мин
evidence-hours = { $count } ч

## The readings in this table.

evidence-processor = Процессор
evidence-interrupts = Сигналы оборудования
evidence-one-part = Одна часть процессора
evidence-speed = Скорость процессора
evidence-free = Свободная память
evidence-paging = Память, перенесённая на диск
evidence-taken = Память вместе с частью на диске
evidence-grown = Рост его памяти
evidence-disk = Диск
evidence-latency = Время каждого запроса
evidence-space = Свободное место
evidence-graphics = Видеокарта
evidence-graphics-memory = Видеопамять
evidence-down = Приём
evidence-up = Отправка
evidence-resent = Повторно отправленные данные
evidence-work = Его доля процессора
evidence-work-disk = Его доля чтения и записи
evidence-opening = Открывающиеся приложения
evidence-hung = Не отвечает

## The same, where Windows said it. They have no value and no limit.

evidence-offline = Нет подключения к интернету
evidence-restart = Windows ждёт перезагрузки
evidence-update = Windows устанавливает обновления
evidence-scan = Безопасность Windows проверяет файлы
evidence-warned = Windows предупредила: мало памяти
evidence-slowed = Windows отметила: компьютер замедляется
evidence-heat = Windows отметила: компьютер нагрелся

## The pictures on Now: their headings, and the words at a line.

chart-speed = Скорость за последнюю минуту
chart-network = Сеть за последнюю минуту
chart-network-loss = Повторно отправленные данные за последнюю минуту
chart-interrupts = Сигналы оборудования за последнюю минуту
chart-latency = Время каждого запроса за последнюю минуту
chart-graphics = Видеокарта за последнюю минуту
chart-graphics-memory = Видеопамять
chart-memory-over = Память { $app } за { $time }
chart-space = Свободное место на диске { $drive }
line-normal-speed = Обычная скорость
line-interrupts = Отсюда слишком много: { $limit }
line-loss = Отсюда ненадёжно: { $limit }
device-disk = Диск { $drive }

## One minute is recorded

now-recording = Записано { $count } из { $total } секунд
now-recording-stop = Остановить
now-recording-show = Показать запись
now-recording-save = Сохранить в файл

## Cooling tips, the page behind the button of throttle-heat

cooling-title = Советы по охлаждению
cooling-surface = Поставьте компьютер на твёрдую ровную поверхность, чтобы к нему поступал воздух.
cooling-vents = Очистите вентиляционные отверстия от пыли.
cooling-fan = Проверьте, что вентилятор вращается.
cooling-apps = Закройте самые занятые приложения, пока компьютер не остынет.

## Processes

processes-count = { $count ->
    [one] { $count } процесс
    [few] { $count } процесса
    [many] { $count } процессов
   *[other] { $count } процесса
}
processes-none = { $count ->
    [one] { $count } процесс занимает { $size } памяти.
    [few] { $count } процесса занимают { $size } памяти.
    [many] { $count } процессов занимают { $size } памяти.
   *[other] { $count } процесса занимают { $size } памяти.
}
processes-selected = { $count ->
    [one] { $app } занимает { $size } памяти.
    [few] { $app } занимает { $size } памяти в { $count } процессах.
    [many] { $app } занимает { $size } памяти в { $count } процессах.
   *[other] { $app } занимает { $size } памяти в { $count } процессах.
}
processes-selected-one = { $name } (PID { $pid }) занимает { $size } памяти.
processes-selected-many = { $count } приложений вместе занимают { $size } памяти.
processes-found = { $count ->
    [0] Нет совпадений с «{ $text }».
    [one] С «{ $text }» совпадает { $count } процесс.
    [few] С «{ $text }» совпадают { $count } процесса.
    [many] С «{ $text }» совпадают { $count } процессов.
   *[other] С «{ $text }» совпадают { $count } процесса.
}
processes-hits = { $hits } из { $total }
processes-show-all = Показать все процессы ({ $count })
processes-ask-close = Попросить закрыться
processes-ask-close-many = Попросить закрыться приложения ({ $count })
processes-ask-none = У него нет окна, которое можно закрыть.
processes-ask-not = Tasklumen не может попросить это приложение закрыться.
processes-end = Снять задачу
processes-end-many = Снять задачи ({ $count })
processes-run = Запустить новую задачу
processes-columns = Выбрать столбцы
processes-part-of-windows = Часть Windows
processes-name = Имя
processes-group-apps = Приложения
processes-group-background = Фоновые процессы
processes-group-windows = Windows
processes-more = Ещё { $count }, каждый меньше { $size }
processes-shared = Драйверы и общая память
role-page = Страница
role-extension = Расширение
role-graphics = Графика
role-network = Сеть
role-storage = Хранилище
role-audio = Звук
role-video = Видео
role-printing = Печать
role-crash-reports = Отчёты об ошибках
role-helper = Вспомогательный
processes-state-efficiency = Режим эффективности
processes-state-paused = Приостановлено
processes-state-not-responding = Не отвечает
processes-state-update = Устанавливает обновление

## The menu of a row, and the question before "End task"

menu-ask-close = Попросить закрыться
menu-end = Снять задачу
menu-end-tree = Снять задачу и всё, что она запустила
menu-efficiency-on = Включить режим эффективности
menu-efficiency-off = Выключить режим эффективности
menu-details = Показать подробности
menu-file = Открыть расположение файла
menu-copy = Копировать имя и PID
end-title = Завершить { $app }?
end-title-one = Завершить { $app } (PID { $pid })?
end-title-many = Снять задачи ({ $count })?
end-text = Оно не сможет предложить вам сохранить работу. Несохранённая работа пропадёт.
end-text-many = Они не смогут предложить вам сохранить работу. Несохранённая работа пропадёт.
end-text-started = { $count ->
    [one] Завершится и всё, что оно запустило: всего { $count } процесс. Они не смогут предложить вам сохранить работу. Несохранённая работа в них пропадёт.
    [few] Завершится и всё, что оно запустило: всего { $count } процесса. Они не смогут предложить вам сохранить работу. Несохранённая работа в них пропадёт.
    [many] Завершится и всё, что оно запустило: всего { $count } процессов. Они не смогут предложить вам сохранить работу. Несохранённая работа в них пропадёт.
   *[other] Завершится и всё, что оно запустило: всего { $count } процесса. Они не смогут предложить вам сохранить работу. Несохранённая работа в них пропадёт.
}
end-text-windows = Это часть Windows. Windows может перестать работать или перезагрузиться.
end-cancel = Отмена
end-failed = Не удалось завершить { $app }. Windows не разрешает.
efficiency-failed = Не удалось изменить режим эффективности { $app }. Windows не разрешает.
file-failed = Не удалось показать файл программы { $app }.

## A value that cannot be read: a dash, and these words on hover, on focus and for the screen reader

missing-title = Не удаётся прочитать: { $reading }
missing-not-sampled = Идёт измерение
missing-not-supported = Недоступно на этом компьютере
missing-needs-service = Нужна служба Tasklumen
missing-access-denied = Windows не разрешает
missing-source-failed = Не удалось прочитать
missing-paused = Приостановлено для экономии энергии
missing-partial-title = Не меньше { $value }
missing-partial = { $count ->
    [one] Не удаётся прочитать { $count } процесс: { $reason }
    [few] Не удаётся прочитать { $count } процесса: { $reason }
    [many] Не удаётся прочитать { $count } процессов: { $reason }
   *[other] Не удаётся прочитать { $count } процесса: { $reason }
}

## Performance

range-minute = 1 минута
range-ten-minutes = 10 минут
range-hour = 1 час
range-day = 24 часа
range-later = Более длинные периоды появятся вместе с журналом за последние 30 дней.
performance-stat = Минимум { $low }, среднее { $mean }, максимум { $high }
performance-busiest = Самые занятые сейчас
performance-show-processes = Показать в Процессах
performance-cores = Ядер: { $cores }, по два потока
performance-cores-plain = Ядер: { $cores }
performance-cores-fast = Производительных ядер: { $cores }
performance-cores-efficient = Энергоэффективных ядер: { $cores }
performance-cores-note = Черта над столбцом — самая высокая нагрузка за последнюю минуту.
performance-nothing = За этот период нет измерений
performance-minute = { $name } за последнюю минуту
performance-network-service = Какое приложение использует сеть, может показать только служба Tasklumen.
performance-wifi = Показать имя и сигнал Wi-Fi
performance-map = Что находится в памяти
performance-map-rest = Ещё { $count }
performance-map-free = Свободно
performance-map-shared = Драйверы, общая
fact-speed = Скорость
fact-base-speed = Базовая скорость
fact-processes = Процессы
fact-threads = Потоки
fact-handles = Дескрипторы
fact-uptime = Время работы
fact-cache = Кэш L1, L2, L3
fact-temperature = Температура
fact-available = Доступно
fact-cached = Кэшировано
fact-committed = Выделено
fact-read-back = Считано обратно с диска
fact-paged-pool = Выгружаемый пул
fact-non-paged-pool = Невыгружаемый пул
fact-slots = Использовано гнёзд
fact-answer-time = Время отклика
fact-free-space = Свободное место
fact-type = Тип
fact-read = Прочитано
fact-written = Записано
fact-in-use = Используется
fact-received = Получено
fact-sent = Отправлено
fact-link-speed = Скорость соединения
fact-adapter = Адаптер
fact-ipv4 = IPv4-адрес
fact-ipv6 = IPv6-адрес
fact-graphics-memory = Видеопамять
fact-fan = Вентилятор
fact-power = Питание

services-title = Выполняется служб: { $running } из { $count }.
services-is-running = { $name } выполняется.
services-is-stopped = { $name } остановлена.
services-is-starting = { $name } запускается.
services-is-stopping = { $name } останавливается.
services-is-paused = { $name } приостановлена.
services-count = { $count ->
    [one] { $count } служба
    [few] { $count } службы
    [many] { $count } служб
   *[other] { $count } службы
}
services-name = Имя
services-what = Что делает
services-state = Состояние
services-starts = Запуск
services-pid = PID
services-start = Запустить
services-stop = Остановить
services-restart = Перезапустить
services-reading = Чтение служб…
services-failed = Не удалось прочитать службы.
services-unchanged = На этом компьютере ничего не изменилось.
services-no-pid = Нет PID. Эта служба не выполняется.
services-no-description = Нет описания. Производитель этой службы его не написал.
service-running = Выполняется
service-stopped = Остановлена
service-starting = Запускается…
service-stopping = Останавливается…
service-paused = Приостановлена
service-pausing = Приостанавливается…
service-resuming = Возобновляется…
service-start-automatic = Автоматически
service-start-delayed = Автоматически, отложенный запуск
service-start-manual = При необходимости
service-start-disabled = Отключена

## What the service of Tasklumen does for an administrator (service.md 6, 7). { $name } is the name of a service or of an app.

admin-explain-title = Запросить у Windows права администратора?
# { $what } is admin-explain-service or admin-explain-startup.
admin-explain-text = { $what } Windows спросит сейчас, и одного раза хватит, пока вы не закроете Tasklumen. Пока доступ администратора действует, другие программы вашей учётной записи могут воспользоваться им через Tasklumen: откажитесь от него щитом в заголовке окна или меню значка, когда закончите. Вы увидите, что изменится, прежде чем что-либо изменится.
admin-explain-go = Запросить у Windows
admin-explain-service = Для запуска и остановки служб он нужен.
admin-explain-startup = Чтобы переключить приложение, которое запускается для всех пользователей, он нужен.
admin-go-start = Запустить
admin-go-stop = Остановить
admin-go-restart = Перезапустить
admin-go-enable = Включить
admin-go-disable = Отключить
admin-title-start = Запустить { $name }?
admin-title-stop = Остановить { $name }?
admin-title-restart = Перезапустить { $name }?
admin-title-enable = Запускать { $name } вместе с Windows?
admin-title-disable = Не запускать { $name } вместе с Windows?
admin-text-start = Windows также запустит службы, которые ей нужны.
admin-text-stop = Программы, которые её используют, могут не работать, пока она снова не запустится.
admin-text-restart = Программы, которые её используют, могут ненадолго перестать работать.
admin-text-enable = Приложение запускается для каждого пользователя, который входит в систему.
admin-text-disable = Приложение больше не запускается при входе пользователя. Оно остаётся установленным.
# { $names } are the names of services.
admin-also-start = { $count ->
    [one] Вместе с ней запустится ещё { $count } служба: { $names }.
    [few] Вместе с ней запустятся ещё { $count } службы: { $names }.
    [many] Вместе с ней запустятся ещё { $count } служб: { $names }.
   *[other] Вместе с ней запустятся ещё { $count } службы: { $names }.
}
admin-also-stop = { $count ->
    [one] Она нужна { $count } службе, которая остановится раньше: { $names }.
    [few] Она нужна { $count } службам, которые остановятся раньше: { $names }.
    [many] Она нужна { $count } службам, которые остановятся раньше: { $names }.
   *[other] Она нужна { $count } службам, которые остановятся раньше: { $names }.
}
admin-also-restart = { $count ->
    [one] Она нужна { $count } службе. Та остановится раньше и снова запустится после: { $names }.
    [few] Она нужна { $count } службам. Они остановятся раньше и снова запустятся после: { $names }.
    [many] Она нужна { $count } службам. Они остановятся раньше и снова запустятся после: { $names }.
   *[other] Она нужна { $count } службам. Они остановятся раньше и снова запустятся после: { $names }.
}
admin-names-more = { $names } и ещё { $count }
admin-asking = Запрос к службе Tasklumen…
admin-approving = Ждём, пока администратор ответит на вопрос Windows…
admin-acting-start = Запуск: { $name }…
admin-acting-stop = Остановка: { $name }…
admin-acting-restart = Перезапуск: { $name }…
admin-acting-enable = Включение: { $name }…
admin-acting-disable = Отключение: { $name }…
admin-done-start = { $name }: запущена.
admin-done-stop = { $name }: остановлена.
admin-done-restart = { $name }: перезапущена.
admin-done-enable = { $name } снова запускается вместе с Windows.
admin-done-disable = { $name } больше не запускается вместе с Windows.
admin-done-start-more = { $count ->
    [one] Запущены { $name } и ещё { $count } служба.
    [few] Запущены { $name } и ещё { $count } службы.
    [many] Запущены { $name } и ещё { $count } служб.
   *[other] Запущены { $name } и ещё { $count } службы.
}
admin-done-stop-more = { $count ->
    [one] Остановлены { $name } и { $count } служба, которой она нужна.
    [few] Остановлены { $name } и { $count } службы, которым она нужна.
    [many] Остановлены { $name } и { $count } служб, которым она нужна.
   *[other] Остановлены { $name } и { $count } службы, которым она нужна.
}
admin-done-restart-more = { $count ->
    [one] Перезапущены { $name } и { $count } служба, которой она нужна.
    [few] Перезапущены { $name } и { $count } службы, которым она нужна.
    [many] Перезапущены { $name } и { $count } служб, которым она нужна.
   *[other] Перезапущены { $name } и { $count } службы, которым она нужна.
}
# { $why } is one of the reasons below.
admin-not-start = { $name }: не запущена. { $why }
admin-not-stop = { $name }: не остановлена. { $why }
admin-not-restart = { $name }: не перезапущена. { $why }
admin-not-enable = { $name }: не включено. { $why }
admin-not-disable = { $name }: не отключено. { $why }
admin-why-error = Windows ответила ошибкой { $code }.
admin-why-slow = Не завершилось за 30 секунд.
admin-why-critical = Без неё Windows перестаёт работать.
admin-why-protected = Windows её защищает.
admin-why-core = Это ключевая часть Windows.
admin-why-security = Она защищает этот компьютер. Отключить её может только её собственная программа.
admin-why-self = Это часть Tasklumen.
admin-why-hosts = В её процессе работают другие службы.
admin-why-too-many = Она нужна слишком многим службам.
admin-why-gone = Её больше нет.
admin-why-changed = Тем временем что-то изменилось. Посмотрите список и попробуйте снова.
admin-why-acl = Windows не разрешает этого даже администратору.
admin-why-unchecked = Tasklumen не смог это проверить, поэтому не трогает её.
admin-refused = Tasklumen не трогает { $name }. { $why }
admin-not-approved = Ничего не изменилось: администратор не подтвердил.
admin-missing-installed = Для этого нужен администратор через службу Tasklumen, которой на этом компьютере нет.
admin-missing-copy = Для этого нужен администратор, а запросить его может только копия Tasklumen, установленная установщиком. Эта копия не может.
admin-no-answer = Служба Tasklumen не ответила. Ничего не изменилось.
admin-grant-ended = Разрешение администратора закончилось. Ничего не изменилось.
admin-expired = Вопрос был открыт дольше минуты. Ничего не изменилось.
admin-lost = Связь со службой Tasklumen прервалась во время работы. Список показывает, что выполняется сейчас.
# The shield in the title bar while an administrator has approved. It cannot be turned off.
admin-shield = Администратор
admin-give-up = Отказаться
admin-shield-tip = Tasklumen может действовать как администратор, пока не закроется. «Отказаться» прекращает это сейчас.
admin-tray = Может действовать как администратор, пока не закроется

startup-title = { $count ->
    [0] Ни одно приложение не запускается вместе с Windows.
    [one] { $count } приложение запускается вместе с Windows.
    [few] { $count } приложения запускаются вместе с Windows.
    [many] { $count } приложений запускаются вместе с Windows.
   *[other] { $count } приложения запускаются вместе с Windows.
}
startup-count = { $count ->
    [one] { $count } запись
    [few] { $count } записи
    [many] { $count } записей
   *[other] { $count } записи
}
startup-reading = Чтение приложений, которые запускаются вместе с Windows…
startup-failed = Не удаётся прочитать приложения, которые запускаются вместе с Windows.
startup-nothing = Ни одно приложение не запускается вместе с Windows.
startup-on = Запускать вместе с Windows
startup-off = Не запускать
startup-starts-with = { $app } запускается вместе с Windows
startup-asks = Windows попросит разрешение
startup-name = Имя
startup-impact = Замедляет запуск
startup-publisher = Издатель
startup-starts = Запуск
startup-high = Сильно
startup-medium = Средне
startup-low = Слабо
startup-is-on = Включено
startup-is-off = Отключено
startup-task = Запланированная задача
startup-package = Приложение из Store
startup-admin = Переключить это может только администратор, а Tasklumen пока не умеет его запрашивать.
startup-in-settings = Приложения из Store переключаются в Параметрах Windows: Приложения, Автозагрузка.
startup-is-task = Запланированная задача переключается в Планировщике заданий.
startup-unknown = Windows не сообщила, включено ли это.
startup-gone = { $app } больше нет в списке Windows. Откройте страницу снова, чтобы увидеть новый список.
startup-refused = Не удалось переключить { $app }. Windows не разрешает.
startup-no-impact = Неизвестно, насколько это замедляет запуск.
startup-no-publisher = Издатель неизвестен.
users-title-you = { $name } занимает { $size } памяти в { $count ->
    [one] { $count } процессе
    [few] { $count } процессах
    [many] { $count } процессах
   *[other] { $count } процессах
}.
users-title-away = { $name } вошёл в систему, но отошёл, и занимает { $size } памяти.
users-title-other = { $name } тоже в системе и занимает { $size } памяти.
users-title-windows = Windows и службы занимают { $size } памяти в { $count ->
    [one] { $count } процессе
    [few] { $count } процессах
    [many] { $count } процессах
   *[other] { $count } процессах
}.
users-title-alone = На этом компьютере в системе только вы.
users-session = Сеанс { $id }
users-you = Вы
users-disconnected = Отключён
users-windows = Windows и службы
users-more = { $count ->
    [one] ещё { $count } процесс
    [few] ещё { $count } процесса
    [many] ещё { $count } процессов
   *[other] ещё { $count } процесса
}
users-name = Имя
users-signed-in = Вход
users-cpu = Процессор
users-memory = Память
users-disk = Диск
users-network = Сеть
users-disconnect = Отключить
users-sign-out = Выйти
users-later = Отключение и выход появятся в одной из следующих версий.
users-no-signin = Не удаётся прочитать время входа.
users-no-cpu = Не удаётся прочитать загрузку процессора.
users-no-disk = Не удаётся прочитать загрузку диска.
users-no-net = Не удаётся прочитать загрузку сети.
details-title = { $name }, PID { $pid }, занимает { $size } памяти.
details-title-all = Процессов: { $count }, памяти занято: { $size }.
details-none = Нет процессов, совпадающих с «{ $filter }».
details-name = Имя
details-pid = PID
details-status = Состояние
details-user = Пользователь
details-cpu = Процессор
details-memory = Память, МБ
details-cpu-time = Время процессора
details-running = Выполняется
details-suspended = Приостановлен
details-not-responding = Не отвечает
details-efficiency = Режим эффективности
details-no-user = Не удаётся прочитать пользователя.
details-no-cpu = Не удаётся прочитать загрузку процессора.
value-of = { $value } из { $total }
value-per-second = { $count } в секунду
value-active = занят на { $pct }
value-uptime = { $days } дн. { $hours } ч

## Settings, what the page says about its own file. The second one also stands on Now, above what is said about the history.

settings-unreadable = Не удаётся прочитать файл параметров, поэтому ничего не записывается и здесь ничего нельзя изменить. Tasklumen пробует ещё несколько секунд, а затем снова при следующем запуске.
settings-damaged = Файл параметров был повреждён, поэтому Tasklumen снова использует значения по умолчанию. Список приложений, которые не записываются, тоже пуст.

## Settings, the group History (system-surfaces.md 2.3). A change works at once; there is no "Save".

settings-history = Журнал
settings-keep = Вести журнал на этом компьютере
settings-keep-text = Названия приложений и то, что они использовали. Без заголовков окон и имён файлов. Ничего не отправляется.
settings-keep-for = Хранить
# $size: the size of the file, with its unit.
settings-keep-for-text = Сейчас файл занимает { $size }. Он не зашифрован: программы, запущенные под вашей учётной записью, могут его прочитать.
settings-keep-for-no-size = Он не зашифрован: программы, запущенные под вашей учётной записью, могут его прочитать.
settings-days = { $days ->
    [one] { $days } день
    [few] { $days } дня
    [many] { $days } дней
   *[other] { $days } дня
}
settings-pause = Приостановить журнал
settings-pause-text = До этого времени ничего не записывается. Взгляд назад покажет пропуск.
settings-pause-hour = 1 час
settings-pause-tomorrow = До завтра
# { $time } is a time of day, such as 15:32.
settings-paused = Журнал приостановлен до { $time }
settings-paused-tomorrow = Журнал приостановлен до завтра
settings-go-on = Продолжить
settings-not-recorded = Приложения, которые не записываются
settings-not-recorded-none = Нет. То, что использует такое приложение, учитывается только в сумме всех остальных, включая то, что оно использовало раньше.
settings-not-recorded-text = То, что они используют, учитывается только в сумме всех остальных приложений. Их названия хранятся только в файле параметров.
settings-not-recorded-add = Добавить приложение
settings-not-recorded-again = Снова записывать
settings-not-recorded-choose = Приложения за последние 30 дней
settings-not-recorded-reading = Чтение приложений…
settings-not-recorded-nothing = За последние 30 дней не записано ни одного приложения.
# { $app } is the name of the app.
ask-not-record = Больше не записывать { $app }?
ask-not-record-text = То, что оно использовало до сих пор, перейдёт в сумму всех остальных приложений и больше не сможет показываться отдельно, а то, что Tasklumen о нём узнал, будет удалено. Его название останется только в параметрах.
ask-not-record-button = Не записывать
settings-copy = Сохранить копию
settings-copy-text = Файл для таблицы или программы. Он попадёт только туда, куда вы его сохраните.
settings-copy-button = Сохранить
settings-copy-saving = Сохранение копии…
# { $file } is the name of the file, without its folder.
settings-copy-saved = Сохранено как { $file }.
settings-copy-saved-table = Сохранено как { $file }. Имя с окончанием .json сохраняет всё, для программы.
settings-copy-empty = Пока ничего не записано.
# { $why } is what Windows said.
settings-copy-failed = Копия не сохранена: { $why }
settings-delete = Удалить журнал
settings-delete-text = Удалённый журнал нельзя восстановить.
settings-delete-off = Пока журнал выключен, его нет.
settings-deleting = Удаление ещё завершается.
settings-deleted = Журнал удалён.
settings-last-hour = Последний час
settings-last-day = Последний день
settings-delete-all = Удалить всё
settings-cancel = Отмена

## The questions before history is deleted. "Cancel" comes first and has the focus, so Enter never deletes.

ask-delete-all = Удалить весь журнал?
ask-delete-all-text = { $days ->
    [one] Журнал за последний { $days } день будет удалён с этого компьютера. Его нельзя восстановить. Ваши параметры сохранятся.
    [few] Журнал за последние { $days } дня будет удалён с этого компьютера. Его нельзя восстановить. Ваши параметры сохранятся.
    [many] Журнал за последние { $days } дней будет удалён с этого компьютера. Его нельзя восстановить. Ваши параметры сохранятся.
   *[other] Журнал за последние { $days } дня будет удалён с этого компьютера. Его нельзя восстановить. Ваши параметры сохранятся.
}
ask-delete-hour = Удалить журнал за последний час?
ask-delete-day = Удалить журнал за последние 24 часа?
ask-delete-part-text = «Журнал приложений» складывает целые дни, поэтому каждый день, который затрагивает это время, будет удалён там полностью. Удалённый журнал нельзя восстановить. Ваши параметры сохранятся.
ask-delete-button = Удалить
ask-turn-off = Выключить журнал?
ask-turn-off-text = { $days ->
    [one] Журнал за последний { $days } день будет удалён с этого компьютера, и с этого момента ничего не будет сохраняться. Его нельзя восстановить.
    [few] Журнал за последние { $days } дня будет удалён с этого компьютера, и с этого момента ничего не будет сохраняться. Его нельзя восстановить.
    [many] Журнал за последние { $days } дней будет удалён с этого компьютера, и с этого момента ничего не будет сохраняться. Его нельзя восстановить.
   *[other] Журнал за последние { $days } дня будет удалён с этого компьютера, и с этого момента ничего не будет сохраняться. Его нельзя восстановить.
}
ask-turn-off-button = Выключить

## Settings, the group Window, and what the title bar says while the numbers stand still.

settings-window = Окно
settings-speed = Скорость обновления
speed-high = Высокая
speed-normal = Обычная
speed-low = Низкая
speed-paused = Пауза
# One line each: otherwise the choices move away from the mouse.
settings-speed-high = Числа меняются дважды в секунду. Больше нагружает процессор.
settings-speed-normal = Числа меняются каждую секунду.
settings-speed-low = Числа меняются раз в 4 секунды. F5 измеряет сразу.
settings-speed-paused = Числа стоят на месте. F5 измеряет один раз.
# { $time } is a time of day with seconds, such as 15:32:08.
speed-paused-at = Пауза в { $time }
speed-go-on = Продолжить
early-paused = Предварительный результат. F5 измеряет снова.

## "Record one minute": what the title bar says about it, and the line under the button on Now.

# The short ones stand in a narrow window.
minute-runs = Запись: { $count } из 60 секунд
minute-runs-short = { $count } из 60 с
minute-ready = Записано: { $count ->
    [one] { $count } секунда
    [few] { $count } секунды
    [many] { $count } секунд
   *[other] { $count } секунды
}
minute-ready-short = Записано
minute-saving = Сохранение записи…
minute-saving-short = Сохранение…
minute-saved = Сохранено как { $file }
minute-saved-short = Сохранено
# { $why } is what Windows says.
minute-failed = Запись не сохранена: { $why }
minute-failed-short = Не сохранено
minute-stop = Остановить
minute-save = Сохранить
minute-save-it = Сохранить запись
minute-discard = Отменить запись
minute-close = Закрыть
minute-note-runs = Запись, { $count } из 60 секунд. Пользуйтесь компьютером так же, как когда он тормозит, и не закрывайте это окно.
minute-note-ready = Она есть только в этом окне, пока вы её не сохраните. В файле ваши приложения называются App-A, App-B и так далее.
minute-note-saved = Сохранено как { $file }. Просмотрите файл, прежде чем кому-то его отдать.

## Settings, the group Tray, and the question at the first close of the window (contracts.md 12.6).

settings-tray = Область уведомлений
settings-start = Запускать вместе с Windows
settings-start-text = При входе в систему в области уведомлений появляется только значок, без окна.
settings-start-refused = Windows не разрешила изменение, поэтому всё осталось как было.
settings-stay = Оставаться в области уведомлений при закрытии окна
settings-stay-text = Значок показывает загрузку процессора и загорается, когда Tasklumen находит, что замедляет компьютер.
settings-stay-on = Значок показывает загрузку процессора и загорается, когда Tasklumen находит, что замедляет компьютер. Ctrl+Alt+Esc открывает окно.
settings-stay-taken = Значок показывает загрузку процессора и загорается, когда Tasklumen находит, что замедляет компьютер. Ctrl+Alt+Esc занято другой программой, поэтому окно открывается только щелчком по значку.
settings-widget = Плавающий виджет
settings-widget-off = Маленькое окно поверх остальных, которое говорит, что замедляет компьютер.
settings-widget-on = Он остаётся поверх остальных. Перетащите его куда угодно; щелчок открывает Tasklumen.

# The group AI assistants. "tl mcp" is a command and stays as it is.
settings-assistants = ИИ-помощники
settings-assistants-now = Разрешить ИИ-помощникам обращаться к Tasklumen
settings-assistants-now-text = Помощник, которого вы подключите через «tl mcp», сможет читать названия ваших приложений и то, что они используют. Изменить он ничего не может. Большинство помощников отправляют прочитанное своему разработчику.
settings-assistants-history = И журнал тоже
settings-assistants-history-text = Что замедляло этот компьютер раньше и какие приложения тогда использовали больше всего.

# The group Task Manager: whether Ctrl+Shift+Esc opens Tasklumen. "Ctrl+Alt+Esc" stays as it is.
settings-task-manager = Диспетчер задач
settings-instead = Открывать Tasklumen вместо него
settings-instead-off = Часто хватает Ctrl+Alt+Esc, и в Windows при этом ничего не меняется.
settings-instead-on = Ctrl+Shift+Esc и меню панели задач открывают Tasklumen вместо Диспетчера задач Windows.
settings-instead-other = Сейчас вместо Диспетчера задач Windows открывается { $tool }.
settings-instead-removed = Снова открывается Диспетчер задач Windows, потому что что-то отменило изменение. Так часто делают программы безопасности. Ctrl+Alt+Esc не требует никаких изменений.
settings-instead-portable = Для этого нужна установленная версия.
settings-instead-running = Установщик вносит изменение. Сначала Windows запросит администратора.
settings-instead-unchanged = Ничего не изменилось.
settings-instead-safe-mode = Ничего не изменилось. Windows работает в безопасном режиме.
settings-instead-unusual-path = Ничего не изменилось. В пути к папке программ есть символы, которые запланированная задача Windows не может использовать.
settings-instead-path-filter = Ничего не изменилось. Другой инструмент изменил то, как Windows запускает свой Диспетчер задач.
settings-instead-policy = Ничего не изменилось. Ваша организация не разрешает открывать диспетчер задач.
settings-instead-app-locker = Ничего не изменилось. На этом компьютере есть правила о том, какие программы можно запускать. Они могут в любой момент заблокировать Tasklumen, и тогда не откроется ни один диспетчер задач.
settings-instead-blocked = Ничего не изменилось. На этом компьютере Tasklumen не может запускаться вместо Диспетчера задач Windows. Возможно, это блокирует программа безопасности или правило вашей организации.
settings-own = Диспетчер задач Windows
settings-own-text = Открывает Диспетчер задач Windows, даже когда вместо него открывается Tasklumen.
settings-own-open = Открыть
instead-ask = Открывать Tasklumen вместо Диспетчера задач Windows?
instead-ask-other = Сейчас вместо него открывается { $tool }. Tasklumen займёт его место, а если это выключить, вернётся { $tool }, если он ещё установлен.
instead-ask-shortcut = Ctrl+Alt+Esc открывает Tasklumen, ничего не меняя в Windows, пока Tasklumen остаётся в области уведомлений. Если вам этого достаточно, остановитесь здесь.
instead-ask-change = Если это включить, Windows будет запускать Tasklumen вместо своего Диспетчера задач. Для этого установщик задаёт значение в реестре и добавляет две запланированные задачи, которые вернут Диспетчер задач Windows, если Tasklumen будет повреждён. Сам Диспетчер задач Windows не меняется.
instead-ask-security = Некоторые программы безопасности, например Kaspersky и Malwarebytes, предупреждают об этом значении или удаляют его, потому что им пользуются и вредоносные программы. Выключить это здесь можно в любой момент. Без Tasklumen удалите Tasklumen в Параметрах > Приложения или введите это в терминале, запущенном от имени администратора: { $command }
instead-ask-go = Включить

# The group Updates: whether Tasklumen asks GitHub once a day for a new version (PRIVACY.md). "GitHub",
# "Scoop" and "scoop update tasklumen" stay as they are. { $version } is a number such as 0.2.0.
settings-updates = Обновления
settings-updates-check = Проверять новую версию раз в день
settings-updates-not-asked = Tasklumen ничего не спрашивает, пока вы это не включите. Тогда он обращается к GitHub, который видит ваш IP-адрес, как при любой загрузке.
settings-updates-off = Tasklumen ничего не спрашивает. Установщик со страницы выпусков ставит более новую версию.
settings-updates-on = Tasklumen раз в день обращается к GitHub, который видит ваш IP-адрес, как при любой загрузке.
settings-updates-no-keys = У этой версии пока нет ключей для проверки новой, поэтому она ничего не спрашивает. Установщик со страницы выпусков ставит более новую версию.
settings-updates-asking = Спрашиваем GitHub о последней версии.
settings-updates-newest = Это последняя версия.
settings-updates-newer = Вышла версия { $version }. Её установщик со страницы выпусков ставит её поверх этой.
settings-updates-scoop = Вышла версия { $version }. Scoop обновляет эту копию: scoop update tasklumen
settings-updates-unverified = Не удалось проверить сведения об обновлении, поэтому ничего не сохранено.
settings-updates-unconfirmed = Не удалось подтвердить, что это последняя версия.
settings-updates-unpublished = Сейчас на GitHub нет сведений об обновлениях. Tasklumen спросит позже.
settings-updates-unreachable = GitHub недоступен. Tasklumen спросит позже.
settings-updates-now = Проверить сейчас
settings-updates-here = Вышла версия { $version }, и эта копия может её установить.
# The row of a newer version that this copy installs. { $percent } is a whole number from 0 to 100.
settings-update = Версия { $version }
settings-update-ready = «Установить» загружает её с GitHub, и установщик ставит её после разрешения Windows. Tasklumen ненадолго закроется и откроется снова.
settings-update-ready-app = «Установить» загружает её с GitHub и ставит на место этой копии. Tasklumen ненадолго закроется и откроется снова уже в новой версии.
settings-update-downloading = Загрузка: готово { $percent } %.
settings-update-setup = Установщик устанавливает её. Сначала Windows запросит администратора, а остальное покажет окно установщика.
settings-update-exchanging = Новые файлы занимают место старых, и запускается новая версия. Её окно появится вместо этого.
settings-update-download-failed = Загрузка не завершилась, и ничего не изменилось. «Установить» попробует снова.
settings-update-damaged = Загруженное не совпало с версией и во второй раз, поэтому было удалено, и ничего не изменилось.
settings-update-no-setup = Установщик этой копии отсутствует или не запускается. Установщик со страницы выпусков восстановит Tasklumen и установит новую версию.
settings-update-not-installed = Установщик её не установил, и ничего не изменилось: в его окне сказано почему, или никто не подтвердил в Windows.
settings-update-not-exchanged = Новые файлы не смогли заменить старые, и ничего не изменилось: возможно, папка только для чтения, диск заполнен или файл используется. Новая версия есть и на странице выпусков.
settings-update-not-proven = Новая версия не показала свои данные вовремя, поэтому её файлы удалены и вернулась эта версия. Больше ничего не изменилось.
settings-update-install = Установить
settings-update-cancel = Отмена
settings-releases = Выпуски
settings-releases-text = Каждая версия Tasklumen с установщиком и списком изменений, на GitHub.
settings-releases-open = Открыть
settings-crashes = Отчёты о сбоях
settings-crashes-send = Отправлять отчёт после сбоя
settings-crashes-no-server = В этой версии ещё нет адреса для отчётов о сбоях. Она ничего не записывает, не спрашивает и не отправляет.
settings-crashes-never-text = Ничего не отправляется. То, что сбой оставил на этом ПК, удаляется при следующем запуске.
settings-crashes-ask-text = После сбоя следующий запуск показывает отчёт целиком и отправляет его, только если вы согласны.
settings-crashes-always-text = После сбоя следующий запуск отправляет отчёт без вопроса: версию Tasklumen, версию Windows и место в коде.
settings-crashes-sending = Отчёт отправляется…
settings-crashes-sent = Отчёт отправлен.
settings-crashes-not-sent = Не удалось отправить отчёт. Он останется на этом ПК до следующего запуска.
settings-crashes-refused = Сервер не принял отчёт, поэтому отчёт удалён.
settings-crashes-never = Никогда
settings-crashes-ask = Спрашивать каждый раз
settings-crashes-always = Всегда
crash-ask = Tasklumen неожиданно закрылся. Отправить отчёт?
crash-ask-text = Это весь отчёт. Он отправляется в Solvaris, где создают Tasklumen, и не содержит имён ваших приложений, файлов или людей.
crash-ask-send = Отправить
crash-ask-delete = Не отправлять
widget-off = Выключен
widget-small = Маленький
widget-medium = Средний
widget-large = Большой
widget-hide = Скрыть виджет
ask-stay = Оставить Tasklumen в области уведомлений?
ask-stay-text = Его значок показывает загрузку процессора и загорается, когда Tasklumen находит, что замедляет компьютер. Щелчок по нему или Ctrl+Alt+Esc снова открывает это окно. Это можно изменить в Параметрах.
ask-stay-text-taken = Его значок показывает загрузку процессора и загорается, когда Tasklumen находит, что замедляет компьютер. Щелчок по нему снова открывает это окно. Это можно изменить в Параметрах.
ask-stay-button = Оставить в области уведомлений
ask-stay-quit = Выйти

## The menu of the icon in the tray, and what it says when no window opens.

tray-open = Открыть Tasklumen
tray-windows = Открыть Диспетчер задач Windows
tray-give-up-admin = Отказаться от доступа администратора
tray-quit = Выйти
tray-no-window = Не удалось открыть окно. Вместо него открывается Диспетчер задач Windows.

## App history (system-pages.md 2.1): what each app used over whole days. "Approximate" is part of the label, because the time is added up from samples.

history-today = Сегодня
history-clear = Очистить журнал
history-name = Имя
history-apps = { $count ->
    [one] { $count } приложение
    [few] { $count } приложения
    [many] { $count } приложений
   *[other] { $count } приложения
}
history-cpu = Время процессора, примерно
history-io = Прочитано и записано
history-net = Сеть
history-more = { $count ->
    [0] Другие приложения и части Windows
    [one] Ещё { $count } приложение или часть Windows
    [few] Ещё { $count } приложения и части Windows
    [many] Ещё { $count } приложений и частей Windows
   *[other] Ещё { $count } приложения и части Windows
}
history-no-net = Не удаётся прочитать загрузку сети. Для этого нужна служба Tasklumen, которая не работала, пока использовалось это приложение.
history-net-part = Загрузка сети измерялась только тогда, когда работала служба Tasklumen.
history-nothing = { $days ->
    [1] Сегодня пока ничего не записано.
   *[other] За последние { $days } дн. пока ничего не записано.
}
history-off = Пока журнал выключен, его нет. Его можно включить в Параметрах.
history-since = Записывается на этом компьютере с { $day } { $month ->
    [1] января
    [2] февраля
    [3] марта
    [4] апреля
    [5] мая
    [6] июня
    [7] июля
    [8] августа
    [9] сентября
    [10] октября
    [11] ноября
   *[12] декабря
}. О более раннем времени ничего не известно.

## Look back (system-surfaces.md 2.2). <b>...</b> is the number that the title stresses.

look-title-hour = { $count ->
    [0] За последний час ничто не замедляло ваш компьютер.
    [one] За последний час что-то замедлило ваш компьютер <b>{ $count } раз</b>.
    [few] За последний час что-то замедляло ваш компьютер <b>{ $count } раза</b>.
    [many] За последний час что-то замедляло ваш компьютер <b>{ $count } раз</b>.
   *[other] За последний час что-то замедляло ваш компьютер <b>{ $count } раза</b>.
}
look-title-day = { $count ->
    [0] За последние 24 часа ничто не замедляло ваш компьютер.
    [one] За последние 24 часа что-то замедлило ваш компьютер <b>{ $count } раз</b>.
    [few] За последние 24 часа что-то замедляло ваш компьютер <b>{ $count } раза</b>.
    [many] За последние 24 часа что-то замедляло ваш компьютер <b>{ $count } раз</b>.
   *[other] За последние 24 часа что-то замедляло ваш компьютер <b>{ $count } раза</b>.
}
look-title-week = { $count ->
    [0] За последние 7 дней ничто не замедляло ваш компьютер.
    [one] За последние 7 дней что-то замедлило ваш компьютер <b>{ $count } раз</b>.
    [few] За последние 7 дней что-то замедляло ваш компьютер <b>{ $count } раза</b>.
    [many] За последние 7 дней что-то замедляло ваш компьютер <b>{ $count } раз</b>.
   *[other] За последние 7 дней что-то замедляло ваш компьютер <b>{ $count } раза</b>.
}
look-title-month = { $count ->
    [0] За последние 30 дней ничто не замедляло ваш компьютер.
    [one] За последние 30 дней что-то замедлило ваш компьютер <b>{ $count } раз</b>.
    [few] За последние 30 дней что-то замедляло ваш компьютер <b>{ $count } раза</b>.
    [many] За последние 30 дней что-то замедляло ваш компьютер <b>{ $count } раз</b>.
   *[other] За последние 30 дней что-то замедляло ваш компьютер <b>{ $count } раза</b>.
}
look-off = Для взгляда назад нужен журнал.
look-open-settings = Открыть Параметры
look-back = Назад
look-yesterday = Вчера
look-at-yesterday = Вчера в { $time }
look-date = { $day } { $month ->
    [1] января
    [2] февраля
    [3] марта
    [4] апреля
    [5] мая
    [6] июня
    [7] июля
    [8] августа
    [9] сентября
    [10] октября
    [11] ноября
   *[12] декабря
}
look-seconds = { $seconds } с
look-minutes = { $minutes } мин
look-hours = { $minutes ->
    [0] { $hours } ч
   *[other] { $hours } ч { $minutes } мин
}
look-gap-times = С { $from } до { $to }
look-gap-off = Компьютер был выключен
look-gap-asleep = Компьютер был в спящем режиме
look-gap-paused = Журнал был приостановлен
look-gap-not-running = Tasklumen не работал
look-gap-unknown = Здесь ничего не измерялось
look-said = Что Tasklumen сказал в { $time }
look-when = С { $from } до { $to }, { $length }.
look-show-app = Показать { $app } в Процессах
look-app-gone = { $app } сейчас не выполняется.
look-open = Взгляд назад
look-range-off = Журнал не хранится так долго.
look-list = Что замедляло компьютер
look-row = { $time }, { $title }, { $length }
look-row-day = { $day }, { $time }, { $title }, { $length }
look-picture = { $range }. { $times }. { $count ->
    [0] Ничто не было выше линии.
    [one] { $count } раз выше линии.
    [few] { $count } раза выше линии.
    [many] { $count } раз выше линии.
   *[other] { $count } раза выше линии.
}
look-picture-gap = { $times }, { $words }.
look-picture-at = { $day } { $time }
look-picture-waiting = { $range }. { $times }.

## The command line: `tl history` and `tl ps`.

past-processor = Больше всего процессора, в среднем
past-memory = Больше всего памяти, в среднем
past-nothing = За этот период ничего не записано.
past-since = Записано с: { $day } { $time }
past-until = Записано до: { $day } { $time }
ps-more = { $count ->
    [one] Есть ещё { $count }. Добавьте --all, чтобы увидеть все.
    [few] Есть ещё { $count }. Добавьте --all, чтобы увидеть все.
    [many] Есть ещё { $count }. Добавьте --all, чтобы увидеть все.
   *[other] Есть ещё { $count }. Добавьте --all, чтобы увидеть все.
}

## Themes, in Settings. The names of the six further themes are names and are not translated.

theme-title = Тема
theme-windows = Как в Windows
theme-light = Светлая
theme-dark = Тёмная
theme-accent = Использовать цвет элементов Windows
theme-contrast = Включена контрастная тема Windows. Она используется вместо этого выбора.
theme-replaced = { $count ->
    [one] Заменён { $count } цвет, потому что его было трудно читать: { $names }
    [few] Заменены { $count } цвета, потому что их было трудно читать: { $names }
    [many] Заменено { $count } цветов, потому что их было трудно читать: { $names }
   *[other] Заменены { $count } цвета, потому что их было трудно читать: { $names }
}
theme-refused = Этот файл не является темой Tasklumen.

## For the screen reader only

a11y-head = { $head }. { $text }
a11y-percent = { $count ->
    [one] { $value } процент
    [few] { $value } процента
    [many] { $value } процентов
   *[other] { $value } процента
}
a11y-kilobytes = { $count ->
    [one] { $value } килобайт
    [few] { $value } килобайта
    [many] { $value } килобайт
   *[other] { $value } килобайта
}
a11y-megabytes = { $count ->
    [one] { $value } мегабайт
    [few] { $value } мегабайта
    [many] { $value } мегабайт
   *[other] { $value } мегабайта
}
a11y-gigabytes = { $count ->
    [one] { $value } гигабайт
    [few] { $value } гигабайта
    [many] { $value } гигабайт
   *[other] { $value } гигабайта
}
a11y-kilobits = { $count ->
    [one] { $value } килобит
    [few] { $value } килобита
    [many] { $value } килобит
   *[other] { $value } килобита
}
a11y-megabits = { $count ->
    [one] { $value } мегабит
    [few] { $value } мегабита
    [many] { $value } мегабит
   *[other] { $value } мегабита
}
a11y-gigabits = { $count ->
    [one] { $value } гигабит
    [few] { $value } гигабита
    [many] { $value } гигабит
   *[other] { $value } гигабита
}
a11y-per-second = { $value } в секунду
a11y-hours = { $count ->
    [one] { $count } час
    [few] { $count } часа
    [many] { $count } часов
   *[other] { $count } часа
}
a11y-minutes = { $count ->
    [one] { $count } минута
    [few] { $count } минуты
    [many] { $count } минут
   *[other] { $count } минуты
}
a11y-seconds = { $count ->
    [one] { $count } секунда
    [few] { $count } секунды
    [many] { $count } секунд
   *[other] { $count } секунды
}
a11y-column = { $app }, { $value }
a11y-column-lit = { $app }, { $value }, названо в предложении
a11y-row-lit = { $name }, названо в предложении
a11y-show-in = { $words }, показать в разделе «{ $page }»
a11y-others = Все остальные вместе, { $value }
a11y-free = Свободно, { $value }
a11y-reading = { $resource }, { $value }
a11y-reading-of = { $resource }, { $pct }, { $value } из { $total }
a11y-reading-over = { $resource }, { $value }, выше отметки { $limit }
a11y-series = { $title }. Сейчас { $now }, минимум { $low }, максимум { $high }.
a11y-series-limit = { $title }. Сейчас { $now }, минимум { $low }, максимум { $high }. Отметка на уровне { $limit }.
a11y-series-none = { $title }. За этот период нет измерений.
a11y-no-reading = нет измерения
a11y-hour = Последний час. { $count ->
    [0] Ни одна минута не была выше линии.
    [one] { $count } минута была выше линии.
    [few] { $count } минуты были выше линии.
    [many] { $count } минут были выше линии.
   *[other] { $count } минуты были выше линии.
}
a11y-tile = { $app }, { $value } из { $total }
a11y-missing = { $reading }: не удаётся прочитать, { $why }
a11y-by-app = { $resource } по приложениям
a11y-devices = Устройства
a11y-device-lit = { $reading }, указано в разделе «{ $page }»
a11y-adapter = { $name }, получено { $down }, отправлено { $up }
a11y-range = Показанный период
a11y-core = Ядро { $core }, сейчас { $now }, максимум { $high }
a11y-core-two = Ядро { $core }, первый поток сейчас { $now }, максимум { $high }, второй поток сейчас { $other }, максимум { $other-high }
a11y-thread = Поток { $core }, сейчас { $now }, максимум { $high }
a11y-sorted-a = Сортировка по столбцу «{ $column }», от А до Я
a11y-sorted = Сортировка по столбцу «{ $column }», по убыванию
a11y-sorted-up = Сортировка по столбцу «{ $column }», по возрастанию

## The names of groups that are parts of Windows
title-shared-host = Узел службы (служб: { $count })
title-nothing-to-see = (имя без видимых символов)
title-virtual-machines = Виртуальные машины

## The command palette (system-pages.md 2.7). { $app } is the name of an app.
palette-field = Приложение, страница, команда, файл или порт
palette-esc = Esc
palette-find = Найти
palette-apps = Приложения и процессы
palette-commands = Команды
palette-pages = Страницы
palette-history = Журнал
palette-numbers = Числа
palette-services = Службы
palette-last = Недавние
palette-find-path = Какое приложение использует этот файл или папку?
palette-find-port = Какое приложение использует порт { $port }?
palette-ask-close = Попросить { $app } закрыться
palette-end = Завершить { $app }…
palette-file = Открыть расположение файла { $app }
palette-ended = Завершено
palette-pause-hour = Приостановить журнал на час
palette-pause-tomorrow = Приостановить журнал до завтра
palette-save-copy = Сохранить копию журнала
palette-measure = Измерить сейчас
palette-pause = Остановить числа
palette-go-on = Продолжить числа
# { $text } is what was typed.
palette-nothing = Ничто не называется «{ $text }».
palette-what = Введите название приложения, страницы, команды или службы, путь к файлу или номер порта.

## Find (system-pages.md 2.6): which app uses a file, a folder or a port. <b>...</b> is what the title stresses.
nav-find = Узнать, кто использует файл, папку или порт
find-open = Найти файл или порт
find-back = Назад к Процессам
find-title = Какое приложение это использует?
find-field = Файл, папка или номер порта
find-choose-file = Выбрать файл
find-choose-folder = Выбрать папку
find-wrong = Это не путь и не номер порта.
find-hint-file = Файл или папка
find-hint-file-what = Почему файл нельзя удалить, переместить или переименовать. Его можно и перетащить сюда.
find-hint-port = Номер порта
find-hint-port-what = Какое приложение отвечает на этом компьютере, например 5173.
find-not-kept = Tasklumen не сохраняет то, что вы ищете.
find-looking = Ищем приложения, которые это используют…
find-looking-file = Ищем приложения, которые используют этот файл…
find-looking-folder = Ищем приложения, которые используют эту папку…
find-looking-port = Ищем приложение, которое использует порт { $port }…
find-stop = Остановить поиск
find-seconds = Это займёт не больше 3 секунд.
find-file = У { $app } открыт этот файл.
find-file-many = { $count ->
    [one] Этот файл открыт у <b>{ $count } приложения</b>.
    [few] Этот файл открыт у <b>{ $count } приложений</b>.
    [many] Этот файл открыт у <b>{ $count } приложений</b>.
   *[other] Этот файл открыт у <b>{ $count } приложения</b>.
}
find-folder = { $app } использует что-то из этой папки.
find-folder-many = { $count ->
    [one] <b>{ $count } приложение</b> использует что-то из этой папки.
    [few] <b>{ $count } приложения</b> используют что-то из этой папки.
    [many] <b>{ $count } приложений</b> используют что-то из этой папки.
   *[other] <b>{ $count } приложения</b> используют что-то из этой папки.
}
find-port = { $app } использует порт { $port }.
find-port-many = { $count ->
    [one] <b>{ $count } приложение</b> использует порт { $port }.
    [few] <b>{ $count } приложения</b> используют порт { $port }.
    [many] <b>{ $count } приложений</b> используют порт { $port }.
   *[other] <b>{ $count } приложения</b> используют порт { $port }.
}
find-nobody-file = <b>Ни у одного приложения</b> этот файл не открыт.
find-nobody-folder = <b>Ни одно приложение</b> не использует эту папку.
# Some processes could not be checked, so nothing is said about all apps.
find-nobody-partial = <b>Приложений</b> не найдено.
find-nobody-port = <b>Ни одно приложение</b> не использует порт { $port }.
find-nobody-port-why = Эта страница продолжает искать, так что приложение, которое начнёт его использовать, появится здесь.
find-port-left = Приложение закрыло на нём соединение. После этого Windows держит порт занятым ещё несколько минут.
find-permissions-file = Если Windows по-прежнему не даёт его удалить или переместить, причиной могут быть разрешения файла.
find-permissions-folder = Если Windows по-прежнему не даёт её удалить или переместить, причиной могут быть разрешения папки.
find-partial = Список может быть неполным.
find-partial-file = Некоторые процессы принадлежат Windows или другому пользователю, и проверить их не удалось.
find-partial-folder = Некоторые процессы принадлежат Windows или другому пользователю, и проверить их не удалось, а большой папке может понадобиться больше 3 секунд.
find-partial-stopped = Поиск остановлен до завершения.
find-only-this-pc = Видны только приложения этого компьютера, а не другого.
find-likely-means = «Вероятно» означает, что Windows связывает файл с этим приложением, но приложение не подтвердило, что он ему нужен.
find-again = Проверить снова
find-location = Открыть расположение файла
find-location-failed = Не удалось показать это расположение.
find-nothing-there = По этому пути ничего нет.
find-nothing-there-why = Возможно, его переместили, переименовали или удалили.
find-denied = Windows не даёт Tasklumen это просмотреть.
find-denied-why = Возможно, это принадлежит Windows или другому пользователю.
find-failed = Tasklumen не смог это просмотреть.
find-failed-why = Windows сообщила об ошибке { $code }.
find-ports-failed = Не удалось прочитать порты.
find-server = Этот путь ведёт на другой компьютер, <b>{ $server }</b>.
find-server-why = Чтобы посмотреть там, Windows входит на { $server } под вашим именем. Сервер, которому вы не доверяете, может этим воспользоваться.
find-server-not-yet = Tasklumen к нему не обращался. К тому же он видит только приложения этого компьютера, а не { $server }.
find-server-no = Не смотреть
find-server-yes = Посмотреть на { $server }
find-app = Приложение
find-uses = Использует
find-sure = Уверенность
find-protocol = Протокол
find-here = На этом компьютере
find-there = Другая сторона
find-certain = Точно
find-likely = Вероятно
find-folder-itself = Сама папка
# { $file } is the first one, { $count } how many more there are.
find-uses-more = { $file } и ещё { $count }
find-more = и ещё { $count }
find-rows-more = { $count ->
    [one] Не показано ещё { $count } подключение.
    [few] Не показано ещё { $count } подключения.
    [many] Не показано ещё { $count } подключений.
   *[other] Не показано ещё { $count } подключения.
}
find-so-far = Пока { $count }
find-entries = { $count ->
    [one] { $count } запись
    [few] { $count } записи
    [many] { $count } записей
   *[other] { $count } записи
}
find-state-waiting = Ожидает подключений
find-state-connected = Подключено
find-state-connecting = Подключается
find-state-closing = Закрывается
# UDP, which has no connections.
find-state-open = Открыт
find-no-app = Не удаётся прочитать приложение. Оно завершилось раньше, чем Tasklumen успел спросить, или только что запустилось.
find-no-other-side = Другой стороны пока нет. Приложение ждёт подключения.
find-no-other-side-udp = UDP работает без постоянной другой стороны.

## The question of the app while setup removes Tasklumen.

uninstall-ask = Удалить и ваши параметры, и журнал?
uninstall-text = Они находятся в { $folder }. Удалённый журнал нельзя восстановить. То, что вы сохраните, снова будет на месте, когда вы в следующий раз установите Tasklumen.
# A copy for one user removes itself: Windows' own buttons Да, Нет and Отмена answer it.
uninstall-own-ask = Удалить Tasklumen с этого компьютера?
uninstall-own-data = Ваши параметры и журнал находятся в { $folder }. «Да» удаляет и их, а удалённый журнал нельзя восстановить. «Нет» сохраняет их до следующей установки Tasklumen. «Отмена» ничего не меняет.
uninstall-own-running = Tasklumen не закрылся, поэтому ничего не удалено. Открыть Диспетчер задач Windows, чтобы завершить его?
uninstall-own-in-use = Эти файлы Tasklumen используются программами: { $files }. Больше ничего не удалено. Закройте эти программы и удалите Tasklumen снова.
uninstall-own-program = Tasklumen удалён, но его папку удалить не удалось: { $folder }. Вы можете удалить её сами.

## The page Now at the first start.

first-title = Полезно знать
first-history = { $days ->
    [one] Журнал хранится на этом компьютере { $days } день
    [few] Журнал хранится на этом компьютере { $days } дня
    [many] Журнал хранится на этом компьютере { $days } дней
   *[other] Журнал хранится на этом компьютере { $days } дня
}
first-history-text = Названия приложений и то, что они использовали. Ничего не отправляется.
first-off = Выключить
first-settings = Все параметры
