### Tasklumen in Russian: the sentences, buttons and reasons. The same names, marks and values as en-verdicts.ftl.
### The words of Windows in Russian: память, диск, процессор, Диспетчер задач, Безопасность Windows.
### Form of address: "вы". A button is an infinitive: "Показать производительность", "Снять задачу".
### Numbers arrive with a decimal comma and a space that does not break before "%".
### Plural forms: one (1, 21), few (2–4, 22–24), many (0, 5–20, 25–30), other (fractions; written like few).

verdict-checking = Проверяем, что сейчас делает ваш компьютер…
verdict-calm = Ваш компьютер работает нормально.<br/>Мы не видим ничего, что его замедляет.
verdict-calm-with-note = Ваш компьютер работает нормально.<br/>Полезно знать:
verdict-unsure-normal = Мы не знаем, что кажется медленным. Процессор, память и диск выглядят нормально.
verdict-unsure-busy = Ваш компьютер занят, но явной причины нет.
verdict-unsure-missing = { $count ->
    [one] Мы не уверены: сейчас не хватает { $count } измерения.
    [few] Мы не уверены: сейчас не хватает { $count } измерений.
    [many] Мы не уверены: сейчас не хватает { $count } измерений.
   *[other] Мы не уверены: сейчас не хватает { $count } измерения.
}
verdict-unsure-back = Мы пока не уверены: только что не хватало некоторых измерений.

mem-low-named = Вашему компьютеру не хватает <res>памяти</res>: свободно { $free } из { $total }.<br/><lit>{ $app }</lit> занимает больше всех, { $size }.
mem-low-growing = Вашему компьютеру не хватает <res>памяти</res>.<br/><lit>{ $app }</lit> выросло с { $from } до { $to }.
mem-low = Вашему компьютеру не хватает <lit>памяти</lit>: свободно { $free } из { $total }.
mem-commit = <lit>Память</lit> вашего компьютера почти исчерпана, включая место на диске, которое служит дополнительной памятью.
mem-commit-event = <lit>Память</lit> вашего компьютера была почти исчерпана в последние минуты.
mem-growing-minutes = { $minutes ->
    [one] <lit>{ $app }</lit> занимает всё больше <res>памяти</res>: с { $from } до { $to } за { $minutes } минуту.
    [few] <lit>{ $app }</lit> занимает всё больше <res>памяти</res>: с { $from } до { $to } за { $minutes } минуты.
    [many] <lit>{ $app }</lit> занимает всё больше <res>памяти</res>: с { $from } до { $to } за { $minutes } минут.
   *[other] <lit>{ $app }</lit> занимает всё больше <res>памяти</res>: с { $from } до { $to } за { $minutes } минуты.
}
mem-growing-hours = { $hours ->
    [one] <lit>{ $app }</lit> занимает всё больше <res>памяти</res>: с { $from } до { $to } за { $hours } час.
    [few] <lit>{ $app }</lit> занимает всё больше <res>памяти</res>: с { $from } до { $to } за { $hours } часа.
    [many] <lit>{ $app }</lit> занимает всё больше <res>памяти</res>: с { $from } до { $to } за { $hours } часов.
   *[other] <lit>{ $app }</lit> занимает всё больше <res>памяти</res>: с { $from } до { $to } за { $hours } часа.
}

cpu-named = <res>Процессор</res> занят на { $pct }.<br/><lit>{ $app }</lit> использует { $share } от него.
cpu-foreground = <lit>{ $app }</lit> много работает: использует { $share } <res>процессора</res>.
cpu-many = { $count ->
    [one] <lit>Процессор</lit> занят на { $pct }. Основную работу делает { $count } приложение.
    [few] <lit>Процессор</lit> занят на { $pct }. Основную работу делят { $count } приложения.
    [many] <lit>Процессор</lit> занят на { $pct }. Основную работу делят { $count } приложений.
   *[other] <lit>Процессор</lit> занят на { $pct }. Основную работу делят { $count } приложения.
}
cpu-busy = <lit>Процессор</lit> занят на { $pct }.
cpu-driver = <lit>Процессор</lit> занят сигналами оборудования. Возможно, устройству или его драйверу нужно внимание.

disk-busy-named = <res>Диск</res> загружен до предела.<br/><lit>{ $app }</lit> читает и пишет больше всех, { $speed }.
disk-busy-likely = <lit>Диск</lit> загружен до предела.<br/>Похоже, { $app } читает и пишет больше всех.
disk-busy = <lit>Диск</lit> загружен до предела, поэтому приложения и файлы открываются дольше.
disk-slow = <lit>Один из дисков</lit> отвечает очень медленно: каждый запрос занимает { $latency }.
disk-silent = <lit>Один из дисков</lit> не отвечает. Приложениям, которым он нужен, приходится ждать.

throttle-heat = <lit>Ваш компьютер</lit> перегрелся и снизил скорость до { $pct } от обычной.
throttle-power = Компьютер держит <lit>процессор</lit> на { $pct } от обычной скорости.
throttle-saver = <lit>Ваш компьютер</lit> экономит энергию, поэтому работает медленнее.

update-installing = <lit>Windows</lit> устанавливает обновления.<br/>Использует { $pct } <res>процессора</res>.
update-installing-disk = <lit>Windows</lit> устанавливает обновления.<br/>Выполняет { $pct } <res>чтения и записи</res>.
update-maintenance = <lit>Windows</lit> обслуживает обновления.<br/>Использует { $pct } <res>процессора</res>.
update-maintenance-disk = <lit>Windows</lit> обслуживает обновления.<br/>Выполняет { $pct } <res>чтения и записи</res>.
update-running = <lit>Windows</lit> устанавливает обновления.

av-scan = <lit>Безопасность Windows</lit> проверяет ваши файлы.<br/>Использует { $pct } <res>процессора</res>.
av-scan-disk = <lit>Безопасность Windows</lit> проверяет ваши файлы.<br/>Выполняет { $pct } <res>чтения и записи</res>.
av-scan-plain = <lit>Безопасность Windows</lit> проверяет ваши файлы.
av-busy = <lit>Безопасность Windows</lit> использует { $pct } <res>процессора</res>.

gpu-busy = <res>Видеокарта</res> занята на { $pct }.<br/><lit>{ $app }</lit> использует её больше всех.
gpu-busy-generic = <lit>Видеокарта</lit> занята на { $pct }.
gpu-memory = <lit>Видеопамять</lit> почти заполнена: { $size } из { $total }.

startup-busy = { $count ->
    [one] <lit>Ваш компьютер</lit> ещё запускается. Открывается { $count } приложение.
    [few] <lit>Ваш компьютер</lit> ещё запускается. Открываются { $count } приложения.
    [many] <lit>Ваш компьютер</lit> ещё запускается. Открываются { $count } приложений.
   *[other] <lit>Ваш компьютер</lit> ещё запускается. Открываются { $count } приложения.
}

space-critical = <lit>Диск { $drive }</lit> заполнен: свободно всего { $free }. Windows может работать неправильно.

net-full = <lit>Ваше сетевое подключение</lit> загружено до предела, поэтому страницы и загрузки могут быть медленными.
net-full-named = Ваше <res>сетевое подключение</res> загружено до предела.<br/><lit>{ $app }</lit> использует его больше всех, { $speed }.
net-loss = <lit>Ваша сеть</lit> ненадёжна: { $pct } данных пришлось отправить повторно.
net-offline = <lit>Ваш компьютер</lit> не подключён к интернету.

hung-named = <lit>{ $app }</lit> не отвечает.
hung-many = { $count ->
    [one] <lit>{ $count } приложение</lit> не отвечает.
    [few] <lit>{ $count } приложения</lit> не отвечают.
    [many] <lit>{ $count } приложений</lit> не отвечают.
   *[other] <lit>{ $count } приложения</lit> не отвечают.
}

## Only ever an "also" line. No subject, so no <lit>.

cpu-one-core = { $app } загружает одну часть <res>процессора</res> до предела. Возможно, быстрее оно не может.
disk-busy-other = <res>Диск { $drive }</res> загружен до предела.
gpu-own = { $app } использует всю <res>видеокарту</res>. Для игр и монтажа видео это нормально.
space-low = <res>Диск { $drive }</res> почти заполнен: свободно { $free } из { $total }.
update-restart = Windows нужно перезагрузить, чтобы завершить установку обновлений.

## The reason (proof.md 3). Never with the name of the app, because the sentence has it.

why-easing = Стало немного лучше, чем раньше. Это сообщение исчезнет, когда станет заметно лучше надолго.
why-mem-paging = { $count ->
    [one] Windows приходится читать с диска вместо памяти { $count } раз в секунду. На этом компьютере памяти мало, когда остаётся { $limit } или меньше.
    [few] Windows приходится читать с диска вместо памяти { $count } раза в секунду. На этом компьютере памяти мало, когда остаётся { $limit } или меньше.
    [many] Windows приходится читать с диска вместо памяти { $count } раз в секунду. На этом компьютере памяти мало, когда остаётся { $limit } или меньше.
   *[other] Windows приходится читать с диска вместо памяти { $count } раза в секунду. На этом компьютере памяти мало, когда остаётся { $limit } или меньше.
}
why-mem-limit = На этом компьютере памяти мало, когда остаётся { $limit } или меньше. Тогда приложения могут отвечать медленно.
why-mem-low-growing = Свободно { $free } из { $total }. На этом компьютере памяти мало, когда остаётся { $limit } или меньше.
why-mem-commit = Занято { $size } из { $total }, включая дополнительную память на диске. Если она закончится, приложения могут не открыться или закрыться без предупреждения.
why-mem-commit-event = Об этом сообщила Windows. Возможно, какое-то приложение закрылось само.
why-mem-growing-service = Его память всё время росла, и почти ничего не было возвращено. Перезагрузка компьютера освободит эту память.
why-mem-growing = Его память всё время росла, и почти ничего не было возвращено. Для некоторых задач это нормально.
why-cpu-foreground = Вы пользуетесь этим приложением, так что это может быть нормально. Другим приложениям, возможно, придётся ждать.
why-cpu-most = Это больше, чем у всех остальных приложений вместе. Другим приложениям, возможно, придётся ждать.
why-cpu-busy = Когда процессор так занят, всё может отвечать медленно.
why-app-unknown = Пока мы не видим, какое приложение использует больше всех.
why-cpu-driver-one = Одна часть процессора тратит { $pct } времени на сигналы устройств. Обычно это всего несколько процентов.
why-cpu-driver = Сигналы устройств занимают { $pct } времени процессора. Обычно это всего несколько процентов.
why-disk-silent = { $count ->
    [one] Диск занят уже { $count } секунду и не завершил ни одного запроса. Если это бывает часто, скопируйте важные файлы на другой диск.
    [few] Диск занят уже { $count } секунды и не завершил ни одного запроса. Если это бывает часто, скопируйте важные файлы на другой диск.
    [many] Диск занят уже { $count } секунд и не завершил ни одного запроса. Если это бывает часто, скопируйте важные файлы на другой диск.
   *[other] Диск занят уже { $count } секунды и не завершил ни одного запроса. Если это бывает часто, скопируйте важные файлы на другой диск.
}
why-disk-wait = Каждый запрос к диску занимает { $latency }. Для этого диска нормально меньше { $limit }.
why-disk-likely = Каждый запрос к диску занимает { $latency }, хотя нормально меньше { $limit }. Tasklumen может только предполагать, какое это приложение.
why-disk-slow = Для диска { $drive } нормально меньше { $limit }. Если это бывает часто, скопируйте важные файлы на другой диск.
why-disk-slow-plain = Для этого диска нормально меньше { $limit }. Если это бывает часто, скопируйте важные файлы на другой диск.
why-throttle-heat = Процессор замедляется, пока не остынет. До тех пор все приложения работают медленнее.
why-throttle-power-battery = Компьютер работает от батареи, а многие ноутбуки при этом медленнее. Подключение зарядного устройства может помочь.
why-throttle-power = Причиной может быть нагрев, слабое зарядное устройство, параметры питания или ограничение производителя компьютера.
why-throttle-power-desktop = Причиной может быть нагрев, параметры питания или ограничение производителя компьютера.
why-throttle-saver = Windows настроена на экономию энергии. Заряд батареи { $pct }.
why-throttle-saver-on = Windows настроена на экономию энергии. Это можно изменить в любой момент.
why-update-long = Это занимает больше времени, чем обычно. Перезагрузка компьютера может помочь.
why-update = Обновления на время занимают компьютер, а затем завершаются сами. Можно продолжать работать.
why-av-scan = Проверка на время занимает компьютер, а затем завершается сама. Можно продолжать работать.
why-av-busy = Безопасность Windows проверяет каждый файл, который приложения открывают или изменяют, поэтому копирование или распаковка множества файлов её загружает.
why-gpu-shared = Ни одно приложение не использует бо́льшую её часть.
why-gpu-busy-one = Пока так, видео и окна на этой видеокарте могут подтормаживать. В вашем компьютере есть другая видеокарта.
why-gpu-busy = Пока так, видео и другие приложения могут подтормаживать.
why-gpu-memory = Если она закончится, игры и видео могут подтормаживать.
why-startup = Обычно через несколько минут становится лучше.
why-space = Windows нужно свободное место здесь для обновлений и собственных файлов.
why-space-memory = Windows использует свободное место здесь как дополнительную память.
why-net-full-service = Сейчас подключение передаёт { $speed } из { $limit }. Какое приложение его использует, может показать только служба Tasklumen.
why-net-full = Сейчас подключение передаёт { $speed } из { $limit }.
why-net-loss = Частые причины — слабый сигнал Wi-Fi, неплотно вставленный кабель или перегруженный роутер.
why-net-offline = Проверьте кабель или подключение Wi-Fi. Приложения, которым не нужен интернет, продолжают работать.
why-hung-seconds = { $count ->
    [one] Его окно не отвечает уже { $count } секунду. Возможно, приложение ещё закончит работу.
    [few] Его окно не отвечает уже { $count } секунды. Возможно, приложение ещё закончит работу.
    [many] Его окно не отвечает уже { $count } секунд. Возможно, приложение ещё закончит работу.
   *[other] Его окно не отвечает уже { $count } секунды. Возможно, приложение ещё закончит работу.
}
why-hung-minutes = { $minutes ->
    [one] Его окно не отвечает уже { $minutes } минуту. Возможно, приложение ещё закончит работу.
    [few] Его окно не отвечает уже { $minutes } минуты. Возможно, приложение ещё закончит работу.
    [many] Его окно не отвечает уже { $minutes } минут. Возможно, приложение ещё закончит работу.
   *[other] Его окно не отвечает уже { $minutes } минуты. Возможно, приложение ещё закончит работу.
}
why-hung-hours = { $hours ->
    [one] Его окно не отвечает уже { $hours } час.
    [few] Его окно не отвечает уже { $hours } часа.
    [many] Его окно не отвечает уже { $hours } часов.
   *[other] Его окно не отвечает уже { $hours } часа.
}
why-hung-many = Возможно, они ещё закончат работу.
why-unsure-over = Процессор, память и диск снова выглядят нормально.
why-unsure-cpu-one = За последние 20 секунд процессор был занят на { $pct }, больше чем наполовину одним приложением. Другие приложения могут отвечать немного медленнее.
why-unsure-cpu = За последние 20 секунд процессор был занят в среднем на { $pct }. Приложения могут отвечать немного медленнее.
why-unsure-disk = За последние 20 секунд диск был занят { $pct } времени, и каждый запрос занимал { $latency }. Открытие и сохранение файлов может занимать больше времени.
why-unsure-mem = За последние 20 секунд было свободно { $free } памяти из { $total }. Переключение между приложениями может занимать больше времени.
why-unsure-missing = Не хватает: { $names }.
why-unsure-back = Все измерения вернулись. Нужно ещё несколько секунд.
why-unsure-speed = Но компьютер держит процессор на { $pct } от обычной скорости. Возможно, вы это чувствуете.
why-unsure-low = Но процессор занят на { $pct }, отчасти работой, которая уступает другим приложениям. Возможно, вы это чувствуете.
why-unsure-also = Строка ниже может быть с этим связана. Если нет, запишите минуту, пока всё медленно.
why-unsure-normal = Если можете, запишите минуту, пока всё медленно. Тот, кто вам помогает, увидит в файле, что происходило.

## The names of missing readings, for $names and for the full list.

list-join = { $first }, { $second }
reading-processor = процессор
reading-memory = память
reading-disk = диск
reading-network = сеть
reading-graphics = видеокарта
reading-hung = неотвечающие приложения
reading-services = службы Windows
reading-events = события Windows
reading-power = ограничения питания и скорости

## How sure (proof.md 4): how certain Tasklumen is of its answer. Nothing about security.

sure-high-seconds = { $count ->
    [one] Высокая уверенность, измерено за { $count } секунду.
    [few] Высокая уверенность, измерено за { $count } секунды.
    [many] Высокая уверенность, измерено за { $count } секунд.
   *[other] Высокая уверенность, измерено за { $count } секунды.
}
sure-medium-seconds = { $count ->
    [one] Средняя уверенность, измерено за { $count } секунду.
    [few] Средняя уверенность, измерено за { $count } секунды.
    [many] Средняя уверенность, измерено за { $count } секунд.
   *[other] Средняя уверенность, измерено за { $count } секунды.
}
sure-high-minutes = { $count ->
    [one] Высокая уверенность, измерено за { $count } минуту.
    [few] Высокая уверенность, измерено за { $count } минуты.
    [many] Высокая уверенность, измерено за { $count } минут.
   *[other] Высокая уверенность, измерено за { $count } минуты.
}
sure-medium-minutes = { $count ->
    [one] Средняя уверенность, измерено за { $count } минуту.
    [few] Средняя уверенность, измерено за { $count } минуты.
    [many] Средняя уверенность, измерено за { $count } минут.
   *[other] Средняя уверенность, измерено за { $count } минуты.
}
sure-high-hours = { $count ->
    [one] Высокая уверенность, измерено за { $count } час.
    [few] Высокая уверенность, измерено за { $count } часа.
    [many] Высокая уверенность, измерено за { $count } часов.
   *[other] Высокая уверенность, измерено за { $count } часа.
}
sure-medium-hours = { $count ->
    [one] Средняя уверенность, измерено за { $count } час.
    [few] Средняя уверенность, измерено за { $count } часа.
    [many] Средняя уверенность, измерено за { $count } часов.
   *[other] Средняя уверенность, измерено за { $count } часа.
}
sure-high-reported = Высокая уверенность, сообщила Windows.
sure-medium-reported = Средняя уверенность, сообщила Windows.
sure-early = { $needed ->
    [one] Предварительный результат, измерение идёт: { $count } из { $needed } секунды.
    [few] Предварительный результат, измерение идёт: { $count } из { $needed } секунд.
    [many] Предварительный результат, измерение идёт: { $count } из { $needed } секунд.
   *[other] Предварительный результат, измерение идёт: { $count } из { $needed } секунды.
}
sure-early-once = { $count ->
    [one] Предварительный результат, измерено всего за { $count } секунду.
    [few] Предварительный результат, измерено всего за { $count } секунды.
    [many] Предварительный результат, измерено всего за { $count } секунд.
   *[other] Предварительный результат, измерено всего за { $count } секунды.
}
label-early = Предварительный результат, измерение идёт
label-ended = Это было только что, измеряем заново
measured-seconds = { $count ->
    [one] Измерено за { $count } секунду.
    [few] Измерено за { $count } секунды.
    [many] Измерено за { $count } секунд.
   *[other] Измерено за { $count } секунды.
}
measured-minutes = { $count ->
    [one] Измерено за { $count } минуту.
    [few] Измерено за { $count } минуты.
    [many] Измерено за { $count } минут.
   *[other] Измерено за { $count } минуты.
}
measured-hours = { $count ->
    [one] Измерено за { $count } час.
    [few] Измерено за { $count } часа.
    [many] Измерено за { $count } часов.
   *[other] Измерено за { $count } часа.
}
checking-progress = { $needed ->
    [one] { $count } из { $needed } секунды
    [few] { $count } из { $needed } секунд
    [many] { $count } из { $needed } секунд
   *[other] { $count } из { $needed } секунды
}

## The note under the button (proof.md 5), and labels of buttons and links.

note-close-memory = Освободит около { $size }. Сначала сохраните работу в приложении: не все об этом спрашивают.
note-close-processor = Освободит около { $share } процессора. Сначала сохраните работу в приложении: не все об этом спрашивают.
note-close = Сначала сохраните работу в приложении: не все об этом спрашивают.
note-reopen = Сначала сохраните работу в приложении: не все об этом спрашивают. После повторного запуска оно обычно занимает меньше памяти.
note-hung-explorer = Лучше немного подождать. Если его закрыть, закроются и панель задач, и рабочий стол.
note-hung = Его можно закрыть там. Несохранённая работа при этом пропадёт.
note-hung-many = Их можно закрыть там. Несохранённая работа при этом пропадёт.
note-processes = Показывает все приложения, самые занятые сверху.
note-processes-plain = Показывает все приложения и то, что они используют.
note-startup = Там можно выбрать, какие приложения запускаются при входе в систему.
note-settings-update = Там можно приостановить обновления.
note-settings-maintenance = Там видны установленные обновления.
note-settings-scan = Там видны проверки Безопасности Windows.
note-settings-security = Там видно, что делает Безопасность Windows.
note-settings-saver = Там можно отключить экономию энергии.
note-settings-storage = Там Windows показывает, что занимает место.
note-settings-network = Там можно проверить подключение.
note-cooling = Показывает несколько простых шагов, которые могут помочь.
note-record = Ничего не отправляется. Запись сохраняется, только если вы её сохраните.
action-ask-close = Попросить { $app } закрыться
action-show-app = Показать это приложение
action-about-service = О службе
action-show-memory = Показать, что занимает память
action-show-processes = Показать приложения по нагрузке
action-show-details = Показать подробности процесса
action-show-performance = Показать производительность
action-show-startup = Показать автозагрузку
action-open-settings = Открыть Параметры Windows
action-open-security = Открыть Безопасность Windows
action-cooling-help = Показать советы по охлаждению
action-record = Записать минуту на этом компьютере
action-feels-slow = Всё ещё медленно
nav-look-back = Взгляд назад

## The picture (proof.md 6).

title-windows-update = Центр обновления Windows
title-windows-security = Безопасность Windows
chart-disk = Диск за последнюю минуту
now-in-all = всего
now-no-app = не используется ни одним приложением
now-ago-minutes = { $minutes ->
    [one] { $minutes } мин назад
    [few] { $minutes } мин назад
    [many] { $minutes } мин назад
   *[other] { $minutes } мин назад
}
now-ago-hours = { $hours ->
    [one] { $hours } ч назад
    [few] { $hours } ч назад
    [many] { $hours } ч назад
   *[other] { $hours } ч назад
}

## The last hour on the calm page (proof.md 7).

now-hour-line = Выше этой линии компьютер может казаться медленным
now-hour-gap-before = Ничего не записано
now-hour-gap = Tasklumen не работал
now-hour-gap-inside = Здесь ничего не измерялось
span-seconds = { $count ->
    [one] { $count } секунда
    [few] { $count } секунды
    [many] { $count } секунд
   *[other] { $count } секунды
}
span-minutes = { $count ->
    [one] { $count } минута
    [few] { $count } минуты
    [many] { $count } минут
   *[other] { $count } минуты
}
span-hours = { $count ->
    [one] { $count } час
    [few] { $count } часа
    [many] { $count } часов
   *[other] { $count } часа
}

## Short titles (proof.md 8). They have no tense: they are right for now and for last week.

short-with-app = { $what }: { $app }
short-with-app-likely = { $what }, вероятно { $app }
short-memory = Мало памяти
short-commit = Память почти исчерпана
short-growing = Память растёт
short-processor = Процессор занят
short-driver = Процессор занят устройствами
short-one-core = Часть процессора загружена до предела
short-disk = Диск занят
short-drive-busy = Диск { $drive } занят
short-disk-slow = Медленный диск
short-heat = Замедление из-за нагрева
short-power = Замедление из-за ограничения питания
short-saver = Экономия энергии включена
short-update = Обновления Windows
short-restart = Нужна перезагрузка для обновлений
short-scan = Проверка безопасности
short-security = Безопасность Windows занята
short-graphics = Видеокарта занята
short-graphics-memory = Видеопамять почти заполнена
short-startup = Компьютер запускается
short-space-low = Диск { $drive } почти заполнен
short-space = Диск { $drive } заполнен
short-network = Сеть загружена до предела
short-loss = Ненадёжная сеть
short-offline = Нет интернета
short-hung = Приложение не отвечает
short-hung-many = Приложения не отвечают
short-calm = Работает нормально
short-unsure = Занят, причина неясна
short-no-reading = Не хватает измерений
short-marked-slow = Отмечено как медленное
short-checking = Проверка

## The first line of a Performance page (proof.md 11). $name and $drive come from the page.

head-processor-slowed = <res>Процессор</res> занят на { $pct } и удерживается на { $limit } от обычной скорости.
head-processor-low = <res>Процессор</res> занят на { $pct }, отчасти работой, которая уступает другим приложениям.
head-processor-normal = <res>Процессор</res> занят на { $pct }. Это нормально.
head-processor = <res>Процессор</res> занят на { $pct }.
head-memory-low = <res>Памяти</res> становится мало: свободно { $free } из { $total }.
head-memory-commit = <res>Память</res> почти исчерпана: занято { $size } из { $total }, включая дополнительную память на диске.
head-memory-normal = <res>Память</res>: свободно { $free } из { $total }. Этого достаточно.
head-memory = <res>Память</res>: свободно { $free } из { $total }.
head-disk-silent = { $count ->
    [one] <res>Диск { $drive }</res> занят уже { $count } секунду и не завершил ни одного запроса.
    [few] <res>Диск { $drive }</res> занят уже { $count } секунды и не завершил ни одного запроса.
    [many] <res>Диск { $drive }</res> занят уже { $count } секунд и не завершил ни одного запроса.
   *[other] <res>Диск { $drive }</res> занят уже { $count } секунды и не завершил ни одного запроса.
}
head-disk-plain = <res>Диск { $drive }</res> занят { $pct } времени.
head-disk-fast = <res>Диск { $drive }</res> занят { $pct } времени и отвечает быстро: { $latency } на запрос.
head-disk-normal = <res>Диск { $drive }</res> занят { $pct } времени. Это нормально.
head-disk = <res>Диск { $drive }</res> занят { $pct } времени. Каждый запрос занимает { $latency }.
head-network-full = <res>{ $name }</res> передаёт { $speed } из { $limit }.
head-network-loss = <res>{ $name }</res> ненадёжно: { $pct } данных пришлось отправить повторно.
head-network = <res>{ $name }</res>: приём { $down }, отправка { $up }.
head-graphics-memory = <res>{ $name }</res>: мало памяти, занято { $size } из { $total }.
head-graphics-normal = <res>{ $name }</res> занята на { $pct }. Это нормально.
head-graphics = <res>{ $name }</res> занята на { $pct }.
head-missing = <res>{ $name }</res>: сейчас нет измерений.

## The lines in the charts (proof.md 11).

line-busy = Отсюда очень занят
line-low = Отсюда почти заполнено
line-slow = Отсюда медленно: { $limit }
line-full = Отсюда считается заполненным: { $limit }

## The processes inside an app (proof.md 12).

role-main = Основной процесс
row-window-more = { $count ->
    [one] { $title } и ещё { $count }
    [few] { $title } и ещё { $count }
    [many] { $title } и ещё { $count }
   *[other] { $title } и ещё { $count }
}
row-more = { $count ->
    [one] ещё { $count } процесс
    [few] ещё { $count } процесса
    [many] ещё { $count } процессов
   *[other] ещё { $count } процесса
}
