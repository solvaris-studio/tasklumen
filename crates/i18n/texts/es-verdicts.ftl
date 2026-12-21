### Tasklumen in Spanish: the sentences, buttons and reasons. The same names, marks and values as en-verdicts.ftl.
### The words of Windows in Spanish: memoria, disco, unidad, Administrador de tareas, Seguridad de Windows.
### Form of address: "tú", as Windows 11 does. A button is an infinitive: "Mostrar el rendimiento", "Finalizar tarea".
### Numbers arrive with a decimal comma, and "%" follows the number without a space.

verdict-checking = Comprobando qué hace tu PC…
verdict-calm = Tu PC funciona con normalidad.<br/>Nada de lo que podemos medir lo ralentiza.
verdict-calm-with-note = Tu PC funciona con normalidad.<br/>Conviene saber:
verdict-unsure-normal = No sabemos qué es lo que va lento. El procesador, la memoria y el disco parecen normales.
verdict-unsure-busy = Tu PC está ocupado, pero no destaca ninguna causa concreta.
verdict-unsure-missing = { $count ->
    [one] No estamos seguros: ahora falta { $count } medición.
   *[other] No estamos seguros: ahora faltan { $count } mediciones.
}
verdict-unsure-back = Aún no estamos seguros: faltaban algunas mediciones hasta hace un momento.

mem-low-named = Tu PC tiene poca <res>memoria</res>: { $free } libres de { $total }.<br/><lit>{ $app }</lit> es la que más usa, { $size }.
mem-low-growing = Tu PC tiene poca <res>memoria</res>.<br/><lit>{ $app }</lit> ha pasado de { $from } a { $to }.
mem-low = Tu PC tiene poca <lit>memoria</lit>: { $free } libres de { $total }.
mem-commit = La <lit>memoria</lit> de tu PC está casi agotada, incluido el espacio del disco que hace de memoria adicional.
mem-commit-event = La <lit>memoria</lit> de tu PC estuvo casi agotada en los últimos minutos.
mem-growing-minutes = { $minutes ->
    [one] <lit>{ $app }</lit> usa cada vez más <res>memoria</res>: de { $from } a { $to } en { $minutes } minuto.
   *[other] <lit>{ $app }</lit> usa cada vez más <res>memoria</res>: de { $from } a { $to } en { $minutes } minutos.
}
mem-growing-hours = { $hours ->
    [one] <lit>{ $app }</lit> usa cada vez más <res>memoria</res>: de { $from } a { $to } en { $hours } hora.
   *[other] <lit>{ $app }</lit> usa cada vez más <res>memoria</res>: de { $from } a { $to } en { $hours } horas.
}

cpu-named = El <res>procesador</res> está ocupado al { $pct }.<br/><lit>{ $app }</lit> usa el { $share }.
cpu-foreground = <lit>{ $app }</lit> está trabajando mucho: usa el { $share } del <res>procesador</res>.
cpu-many = { $count ->
    [one] <lit>El procesador</lit> está ocupado al { $pct }. { $count } aplicación hace la mayor parte del trabajo.
   *[other] <lit>El procesador</lit> está ocupado al { $pct }. { $count } aplicaciones se reparten la mayor parte del trabajo.
}
cpu-busy = <lit>El procesador</lit> está ocupado al { $pct }.
cpu-driver = <lit>El procesador</lit> está ocupado con señales del hardware. Puede que un dispositivo o su controlador necesite atención.

disk-busy-named = El <res>disco</res> está al máximo.<br/><lit>{ $app }</lit> es la que más lee y escribe, { $speed }.
disk-busy-likely = <lit>El disco</lit> está al máximo.<br/>Parece que { $app } es la que más lee y escribe.
disk-busy = <lit>El disco</lit> está al máximo, así que abrir aplicaciones y archivos tarda más.
disk-slow = <lit>Un disco</lit> responde muy despacio: cada solicitud tarda { $latency }.
disk-silent = <lit>Un disco</lit> no responde. Las aplicaciones que lo necesitan tienen que esperar.

throttle-heat = <lit>Tu PC</lit> está caliente y ha bajado al { $pct } de su velocidad normal.
throttle-power = El PC mantiene el <lit>procesador</lit> al { $pct } de su velocidad normal.
throttle-saver = <lit>Tu PC</lit> está ahorrando energía, así que va más despacio.

update-installing = <lit>Windows</lit> está instalando actualizaciones.<br/>Usa el { $pct } del <res>procesador</res>.
update-installing-disk = <lit>Windows</lit> está instalando actualizaciones.<br/>Hace el { $pct } de la <res>lectura y escritura</res>.
update-maintenance = <lit>Windows</lit> está haciendo mantenimiento de actualizaciones.<br/>Usa el { $pct } del <res>procesador</res>.
update-maintenance-disk = <lit>Windows</lit> está haciendo mantenimiento de actualizaciones.<br/>Hace el { $pct } de la <res>lectura y escritura</res>.
update-running = <lit>Windows</lit> está instalando actualizaciones.

av-scan = <lit>Seguridad de Windows</lit> está examinando tus archivos.<br/>Usa el { $pct } del <res>procesador</res>.
av-scan-disk = <lit>Seguridad de Windows</lit> está examinando tus archivos.<br/>Hace el { $pct } de la <res>lectura y escritura</res>.
av-scan-plain = <lit>Seguridad de Windows</lit> está examinando tus archivos.
av-busy = <lit>Seguridad de Windows</lit> usa el { $pct } del <res>procesador</res>.

gpu-busy = La <res>tarjeta gráfica</res> está ocupada al { $pct }.<br/><lit>{ $app }</lit> es la que más la usa.
gpu-busy-generic = <lit>La tarjeta gráfica</lit> está ocupada al { $pct }.
gpu-memory = <lit>La memoria gráfica</lit> está casi llena: { $size } de { $total }.

startup-busy = { $count ->
    [one] <lit>Tu PC</lit> aún se está iniciando. Se está abriendo { $count } aplicación.
   *[other] <lit>Tu PC</lit> aún se está iniciando. Se están abriendo { $count } aplicaciones.
}

space-critical = <lit>La unidad { $drive }</lit> está llena: solo quedan { $free } libres. Puede que Windows no funcione bien.

net-full = <lit>Tu conexión de red</lit> está al máximo, así que las páginas y las descargas pueden ir lentas.
net-full-named = Tu <res>conexión de red</res> está al máximo.<br/><lit>{ $app }</lit> es la que más usa, { $speed }.
net-loss = <lit>Tu red</lit> no es fiable: hubo que reenviar el { $pct } de los datos.
net-offline = <lit>Tu PC</lit> no está conectado a internet.

hung-named = <lit>{ $app }</lit> no responde.
hung-many = { $count ->
    [one] <lit>{ $count } aplicación</lit> no responde.
   *[other] <lit>{ $count } aplicaciones</lit> no responden.
}

## Only ever an "also" line. No subject, so no <lit>.

cpu-one-core = { $app } tiene una parte del <res>procesador</res> al máximo. Puede que no pueda ir más rápido.
disk-busy-other = <res>La unidad { $drive }</res> está al máximo.
gpu-own = { $app } usa toda la <res>tarjeta gráfica</res>. En juegos y edición de vídeo es normal.
space-low = <res>La unidad { $drive }</res> está casi llena: { $free } libres de { $total }.
update-restart = Windows necesita reiniciar para terminar de instalar las actualizaciones.

## The reason (proof.md 3). Never with the name of the app, because the sentence has it.

why-easing = Va algo mejor que antes. Este aviso desaparece cuando siga claramente mejor.
why-mem-paging = { $count ->
    [one] Windows tiene que leer del disco en lugar de la memoria { $count } vez por segundo. En este PC, la memoria es poca cuando quedan { $limit } o menos libres.
   *[other] Windows tiene que leer del disco en lugar de la memoria { $count } veces por segundo. En este PC, la memoria es poca cuando quedan { $limit } o menos libres.
}
why-mem-limit = En este PC, la memoria es poca cuando quedan { $limit } o menos libres. Puede que las aplicaciones respondan despacio.
why-mem-low-growing = Quedan { $free } libres de { $total }. En este PC, la memoria es poca cuando quedan { $limit } o menos libres.
why-mem-commit = Hay { $size } de { $total } en uso, incluida la memoria adicional del disco. Si se agota, puede que las aplicaciones no se abran o se cierren sin avisar.
why-mem-commit-event = Windows lo avisó. Puede que alguna aplicación se haya cerrado sola.
why-mem-growing-service = Su memoria ha crecido sin parar y casi no ha devuelto nada. Reiniciar el PC devuelve esa memoria.
why-mem-growing = Su memoria ha crecido sin parar y casi no ha devuelto nada. En algunos trabajos es normal.
why-cpu-foreground = Estás usando esta aplicación, así que puede ser normal. Puede que otras aplicaciones tengan que esperar.
why-cpu-most = Es más que todas las demás aplicaciones juntas. Puede que otras aplicaciones tengan que esperar.
why-cpu-busy = Con el procesador así de ocupado, puede que todo responda despacio.
why-app-unknown = Ahora no podemos ver qué aplicación usa más.
why-cpu-driver-one = Una parte del procesador dedica el { $pct } de su tiempo a señales de los dispositivos. Lo normal son unos pocos por ciento.
why-cpu-driver = Las señales de los dispositivos ocupan el { $pct } del tiempo del procesador. Lo normal son unos pocos por ciento.
why-disk-silent = { $count ->
    [one] El disco lleva { $count } segundo ocupado sin terminar ninguna solicitud. Si pasa a menudo, copia tus archivos importantes a otro disco.
   *[other] El disco lleva { $count } segundos ocupado sin terminar ninguna solicitud. Si pasa a menudo, copia tus archivos importantes a otro disco.
}
why-disk-wait = Cada solicitud al disco tarda { $latency }. En este disco lo normal es menos de { $limit }.
why-disk-likely = Cada solicitud al disco tarda { $latency }, cuando lo normal es menos de { $limit }. Tasklumen solo puede suponer qué aplicación es.
why-disk-slow = En el disco { $drive } lo normal es menos de { $limit }. Si pasa a menudo, copia tus archivos importantes a otro disco.
why-disk-slow-plain = En este disco lo normal es menos de { $limit }. Si pasa a menudo, copia tus archivos importantes a otro disco.
why-throttle-heat = El procesador trabaja más despacio hasta que se enfríe. Mientras tanto, todas las aplicaciones van más lentas.
why-throttle-power-battery = El PC funciona con batería, y muchos portátiles van más despacio así. Conectar el cargador puede ayudar.
why-throttle-power = Puede deberse al calor, a un cargador débil, a la configuración de energía o a un límite del fabricante del PC.
why-throttle-power-desktop = Puede deberse al calor, a la configuración de energía o a un límite del fabricante del PC.
why-throttle-saver = Windows está configurado para ahorrar energía. La batería está al { $pct }.
why-throttle-saver-on = Windows está configurado para ahorrar energía. Puedes cambiarlo cuando quieras.
why-update-long = Está tardando más de lo habitual. Reiniciar el PC puede ayudar.
why-update = Las actualizaciones ocupan el PC un rato y terminan solas. Puedes seguir trabajando.
why-av-scan = Un examen ocupa el PC un rato y termina solo. Puedes seguir trabajando.
why-av-busy = Seguridad de Windows revisa cada archivo que las aplicaciones abren o cambian, así que copiar o descomprimir muchos archivos la mantiene ocupada.
why-gpu-shared = Ninguna aplicación usa la mayor parte.
why-gpu-busy-one = Mientras tanto, los vídeos y las ventanas de esta tarjeta pueden ir a saltos. Tu PC tiene otra tarjeta más.
why-gpu-busy = Mientras tanto, los vídeos y otras aplicaciones pueden ir a saltos.
why-gpu-memory = Si se agota, los juegos y los vídeos pueden ir a saltos.
why-startup = Suele mejorar al cabo de unos minutos.
why-space = Windows necesita espacio libre aquí para las actualizaciones y sus propios archivos.
why-space-memory = Windows usa el espacio libre de aquí como memoria adicional.
why-net-full-service = La conexión transfiere ahora { $speed } de { $limit }. Qué aplicación la usa solo se puede ver con el servicio de Tasklumen.
why-net-full = La conexión transfiere ahora { $speed } de { $limit }.
why-net-loss = Suele deberse a una señal wifi débil, un cable suelto o un router saturado.
why-net-offline = Comprueba el cable o la conexión wifi. Las aplicaciones que no necesitan internet siguen funcionando.
why-hung-seconds = { $count ->
    [one] Su ventana lleva { $count } segundo sin responder. Puede que aún termine lo que está haciendo.
   *[other] Su ventana lleva { $count } segundos sin responder. Puede que aún termine lo que está haciendo.
}
why-hung-minutes = { $minutes ->
    [one] Su ventana lleva { $minutes } minuto sin responder. Puede que aún termine lo que está haciendo.
   *[other] Su ventana lleva { $minutes } minutos sin responder. Puede que aún termine lo que está haciendo.
}
why-hung-hours = { $hours ->
    [one] Su ventana lleva { $hours } hora sin responder.
   *[other] Su ventana lleva { $hours } horas sin responder.
}
why-hung-many = Puede que aún terminen lo que están haciendo.
why-unsure-over = Ahora el procesador, la memoria y el disco vuelven a parecer normales.
why-unsure-cpu-one = En los últimos 20 segundos el procesador estuvo ocupado al { $pct }, más de la mitad por una sola aplicación. Puede que otras aplicaciones respondan algo más despacio.
why-unsure-cpu = En los últimos 20 segundos el procesador estuvo ocupado al { $pct } de media. Puede que las aplicaciones respondan algo más despacio.
why-unsure-disk = En los últimos 20 segundos el disco estuvo ocupado el { $pct } del tiempo, y cada solicitud tardó { $latency }. Abrir y guardar archivos puede tardar más.
why-unsure-mem = En los últimos 20 segundos hubo { $free } de memoria libres de { $total }. Cambiar de aplicación puede tardar más.
why-unsure-missing = Faltan: { $names }.
why-unsure-back = Todas las mediciones han vuelto. Esto tarda unos segundos más.
why-unsure-speed = Pero el PC mantiene el procesador al { $pct } de su velocidad normal. Puede que lo notes.
why-unsure-low = Pero el procesador está ocupado al { $pct }, en parte con trabajo que cede el paso a otras aplicaciones. Puede que lo notes.
why-unsure-also = La línea de abajo puede tener que ver. Si no, graba un minuto mientras va lento.
why-unsure-normal = Si puedes, graba un minuto mientras va lento. Quien te ayude verá en el archivo qué pasó.

## The names of missing readings, for $names and for the full list.

list-join = { $first }, { $second }
reading-processor = procesador
reading-memory = memoria
reading-disk = disco
reading-network = red
reading-graphics = tarjeta gráfica
reading-hung = aplicaciones que no responden
reading-services = servicios de Windows
reading-events = eventos de Windows
reading-power = límites de energía y velocidad

## How sure (proof.md 4): how certain Tasklumen is of its answer. Nothing about security.

sure-high-seconds = { $count ->
    [one] Muy seguro, medido durante { $count } segundo.
   *[other] Muy seguro, medido durante { $count } segundos.
}
sure-medium-seconds = { $count ->
    [one] Bastante seguro, medido durante { $count } segundo.
   *[other] Bastante seguro, medido durante { $count } segundos.
}
sure-high-minutes = { $count ->
    [one] Muy seguro, medido durante { $count } minuto.
   *[other] Muy seguro, medido durante { $count } minutos.
}
sure-medium-minutes = { $count ->
    [one] Bastante seguro, medido durante { $count } minuto.
   *[other] Bastante seguro, medido durante { $count } minutos.
}
sure-high-hours = { $count ->
    [one] Muy seguro, medido durante { $count } hora.
   *[other] Muy seguro, medido durante { $count } horas.
}
sure-medium-hours = { $count ->
    [one] Bastante seguro, medido durante { $count } hora.
   *[other] Bastante seguro, medido durante { $count } horas.
}
sure-high-reported = Muy seguro, lo avisó Windows.
sure-medium-reported = Bastante seguro, lo avisó Windows.
sure-early = { $needed ->
    [one] Resultado provisional, aún se está midiendo: { $count } de { $needed } segundo.
   *[other] Resultado provisional, aún se está midiendo: { $count } de { $needed } segundos.
}
sure-early-once = { $count ->
    [one] Resultado provisional, medido solo durante { $count } segundo.
   *[other] Resultado provisional, medido solo durante { $count } segundos.
}
label-early = Resultado provisional, aún se está midiendo
label-ended = Esto fue hace un momento, se está midiendo de nuevo
measured-seconds = { $count ->
    [one] Medido durante { $count } segundo.
   *[other] Medido durante { $count } segundos.
}
measured-minutes = { $count ->
    [one] Medido durante { $count } minuto.
   *[other] Medido durante { $count } minutos.
}
measured-hours = { $count ->
    [one] Medido durante { $count } hora.
   *[other] Medido durante { $count } horas.
}
checking-progress = { $needed ->
    [one] { $count } de { $needed } segundo
   *[other] { $count } de { $needed } segundos
}

## The note under the button (proof.md 5), and labels of buttons and links.

note-close-memory = Libera unos { $size }. Guarda antes tu trabajo en ella: no todas las aplicaciones lo preguntan.
note-close-processor = Libera alrededor del { $share } del procesador. Guarda antes tu trabajo en ella: no todas las aplicaciones lo preguntan.
note-close = Guarda antes tu trabajo en ella: no todas las aplicaciones lo preguntan.
note-reopen = Guarda antes tu trabajo en ella: no todas las aplicaciones lo preguntan. Al abrirla de nuevo suele usar menos memoria.
note-hung-explorer = Mejor espera un poco. Si lo finalizas, la barra de tareas y el escritorio también se cierran.
note-hung = Ahí puedes finalizarla. El trabajo sin guardar se pierde.
note-hung-many = Ahí puedes finalizarlas. El trabajo sin guardar se pierde.
note-processes = Muestra todas las aplicaciones, primero las más ocupadas.
note-processes-plain = Muestra todas las aplicaciones y lo que usan.
note-startup = Ahí eliges qué aplicaciones se inician al iniciar sesión.
note-settings-update = Ahí puedes pausar las actualizaciones.
note-settings-maintenance = Ahí ves qué actualizaciones se instalaron.
note-settings-scan = Ahí ves los exámenes de Seguridad de Windows.
note-settings-security = Ahí ves qué está haciendo Seguridad de Windows.
note-settings-saver = Ahí puedes desactivar el ahorro de energía.
note-settings-storage = Ahí Windows muestra qué ocupa espacio.
note-settings-network = Ahí puedes comprobar la conexión.
note-cooling = Muestra algunas cosas sencillas que pueden ayudar.
note-record = No se envía nada. La grabación solo se conserva si la guardas.
action-ask-close = Pedir a { $app } que se cierre
action-show-app = Mostrar esta aplicación
action-about-service = Acerca del servicio
action-show-memory = Mostrar qué usa la memoria
action-show-processes = Mostrar aplicaciones por uso
action-show-details = Mostrar detalles del proceso
action-show-performance = Mostrar el rendimiento
action-show-startup = Mostrar aplicaciones de arranque
action-open-settings = Abrir Configuración de Windows
action-open-security = Abrir Seguridad de Windows
action-cooling-help = Mostrar consejos para enfriar
action-record = Grabar un minuto en este PC
action-feels-slow = Sigue yendo lento
nav-look-back = Mirar atrás

## The picture (proof.md 6).

title-windows-update = Windows Update
title-windows-security = Seguridad de Windows
chart-disk = El disco en el último minuto
now-in-all = en total
now-no-app = sin usar por ninguna aplicación
now-ago-minutes = { $minutes ->
    [one] hace { $minutes } min
   *[other] hace { $minutes } min
}
now-ago-hours = { $hours ->
    [one] hace { $hours } h
   *[other] hace { $hours } h
}

## The last hour on the calm page (proof.md 7).

now-hour-line = Por encima de esta línea, un PC puede ir lento
now-hour-gap-before = Nada grabado
now-hour-gap = Tasklumen no estaba en marcha
now-hour-gap-inside = Aquí no se midió nada
span-seconds = { $count ->
    [one] { $count } segundo
   *[other] { $count } segundos
}
span-minutes = { $count ->
    [one] { $count } minuto
   *[other] { $count } minutos
}
span-hours = { $count ->
    [one] { $count } hora
   *[other] { $count } horas
}

## Short titles (proof.md 8). They have no tense: they are right for now and for last week.

short-with-app = { $what }: { $app }
short-with-app-likely = { $what }, probablemente { $app }
short-memory = Poca memoria
short-commit = Memoria casi agotada
short-growing = Memoria en aumento
short-processor = Procesador ocupado
short-driver = Procesador ocupado con dispositivos
short-one-core = Una parte del procesador al máximo
short-disk = Disco ocupado
short-drive-busy = Unidad { $drive } ocupada
short-disk-slow = Disco lento
short-heat = Ralentizado por el calor
short-power = Ralentizado por un límite de energía
short-saver = Ahorro de energía activado
short-update = Actualizaciones de Windows
short-restart = Reinicio pendiente por actualizaciones
short-scan = Examen de seguridad
short-security = Seguridad de Windows ocupada
short-graphics = Tarjeta gráfica ocupada
short-graphics-memory = Memoria gráfica casi llena
short-startup = Iniciando el PC
short-space-low = Unidad { $drive } casi llena
short-space = Unidad { $drive } llena
short-network = Red al máximo
short-loss = Red poco fiable
short-offline = Sin internet
short-hung = Aplicación que no responde
short-hung-many = Aplicaciones que no responden
short-calm = Funciona con normalidad
short-unsure = Ocupado, causa poco clara
short-no-reading = Faltan mediciones
short-marked-slow = Marcado como lento
short-checking = Comprobando

## The first line of a Performance page (proof.md 11). $name and $drive come from the page.

head-processor-slowed = El <res>procesador</res> está ocupado al { $pct } y se mantiene al { $limit } de su velocidad normal.
head-processor-low = El <res>procesador</res> está ocupado al { $pct }, en parte con trabajo que cede el paso a otras aplicaciones.
head-processor-normal = El <res>procesador</res> está ocupado al { $pct }. Es normal.
head-processor = El <res>procesador</res> está ocupado al { $pct }.
head-memory-low = La <res>memoria</res> se está agotando: { $free } libres de { $total }.
head-memory-commit = La <res>memoria</res> está casi agotada: { $size } de { $total } en uso, incluida la memoria adicional del disco.
head-memory-normal = <res>Memoria</res>: { $free } libres de { $total }. Es suficiente.
head-memory = <res>Memoria</res>: { $free } libres de { $total }.
head-disk-silent = { $count ->
    [one] El <res>disco { $drive }</res> lleva { $count } segundo ocupado sin terminar ninguna solicitud.
   *[other] El <res>disco { $drive }</res> lleva { $count } segundos ocupado sin terminar ninguna solicitud.
}
head-disk-plain = El <res>disco { $drive }</res> está ocupado el { $pct } del tiempo.
head-disk-fast = El <res>disco { $drive }</res> está ocupado el { $pct } del tiempo y responde rápido: { $latency } por solicitud.
head-disk-normal = El <res>disco { $drive }</res> está ocupado el { $pct } del tiempo. Es normal.
head-disk = El <res>disco { $drive }</res> está ocupado el { $pct } del tiempo. Cada solicitud tarda { $latency }.
head-network-full = <res>{ $name }</res> transfiere { $speed } de { $limit }.
head-network-loss = <res>{ $name }</res> no es fiable: hubo que reenviar el { $pct } de los datos.
head-network = <res>{ $name }</res>: recibiendo { $down }, enviando { $up }.
head-graphics-memory = A <res>{ $name }</res> le queda poca memoria: { $size } de { $total } en uso.
head-graphics-normal = <res>{ $name }</res> está ocupada al { $pct }. Es normal.
head-graphics = <res>{ $name }</res> está ocupada al { $pct }.
head-missing = <res>{ $name }</res>: ahora no hay medición.

## The lines in the charts (proof.md 11).

line-busy = Muy ocupado a partir de aquí
line-low = Casi lleno a partir de aquí
line-slow = Lento a partir de aquí: { $limit }
line-full = Se considera lleno a partir de aquí: { $limit }

## The processes inside an app (proof.md 12).

role-main = Proceso principal
row-window-more = { $count ->
    [one] { $title } y { $count } más
   *[other] { $title } y { $count } más
}
row-more = { $count ->
    [one] { $count } proceso más
   *[other] { $count } procesos más
}
