### Tasklumen in Spanish: the texts of the interface. The same names, marks and values as en-interface.ftl.
### The words of Windows in Spanish, and "tú". A button says what happens when it is pressed.
### A message that is missing here is shown in English. A test makes sure that none is.

## Navigation and title bar

nav-now = Ahora
nav-processes = Procesos
nav-performance = Rendimiento
nav-history = Historial de aplicaciones
nav-startup = Aplicaciones de arranque
nav-users = Usuarios
nav-details = Detalles
nav-services = Servicios
nav-settings = Configuración
nav-fold = Mostrar solo iconos
nav-unfold = Mostrar nombres
search = Buscar procesos
search-history = Buscar aplicaciones
search-startup = Buscar aplicaciones de arranque
search-users = Buscar usuarios
search-services = Buscar servicios
search-settings = Buscar en la configuración
search-short = Buscar
search-clear = Borrar la búsqueda
window-minimize = Minimizar
window-maximize = Maximizar
window-restore = Restaurar
window-close = Cerrar
# The demo in a browser. The second stands after "was not saved:", as the reason.
demo-opens-window = Esto es una demostración. En un PC real, aquí se abre otra ventana.
demo-saves-nothing = la demostración no guarda archivos.

## Resources. The same five words everywhere.

resource-processor = Procesador
resource-memory = Memoria
resource-disk = Disco
resource-network = Red
resource-graphics = Gráficos

## Now

also = Además:
now-others = todas las demás
now-free = libre
now-recommended = recomendado
now-now = ahora
now-ago = hace { $seconds } s
now-hour = La última hora, minuto a minuto
now-hour-event = { $time } { $title }, { $length }
now-asked = Pedido. Puede que { $app } esté esperando tu respuesta.
now-closed = { $app } se ha cerrado.
evidence-open = Mostrar qué se midió
evidence-title = Qué se midió
evidence-reading = Medición
evidence-value = Valor
evidence-limit = Límite
evidence-held = Duración
evidence-seconds = { $count } s
evidence-minutes = { $count } min
evidence-hours = { $count } h

## The readings in this table.

evidence-processor = Procesador
evidence-interrupts = Señales del hardware
evidence-one-part = Una parte del procesador
evidence-speed = Velocidad del procesador
evidence-free = Memoria libre
evidence-paging = Memoria movida al disco
evidence-taken = Memoria, con la parte en el disco
evidence-grown = Crecimiento de su memoria
evidence-disk = Disco
evidence-latency = Tiempo de cada solicitud
evidence-space = Espacio libre
evidence-graphics = Tarjeta gráfica
evidence-graphics-memory = Memoria gráfica
evidence-down = Recibiendo
evidence-up = Enviando
evidence-resent = Datos reenviados
evidence-work = Su parte del procesador
evidence-work-disk = Su parte de la lectura y escritura
evidence-opening = Aplicaciones que se están abriendo
evidence-hung = No responde

## The same, where Windows said it. They have no value and no limit.

evidence-offline = Sin conexión a internet
evidence-restart = Windows espera un reinicio
evidence-update = Windows está instalando actualizaciones
evidence-scan = Seguridad de Windows está examinando
evidence-warned = Windows avisó: poca memoria
evidence-slowed = Windows indicó: el PC se ralentiza
evidence-heat = Windows indicó: el PC está caliente

## The pictures on Now: their headings, and the words at a line.

chart-speed = Velocidad en el último minuto
chart-network = La red en el último minuto
chart-network-loss = Datos reenviados en el último minuto
chart-interrupts = Señales del hardware en el último minuto
chart-latency = Tiempo de cada solicitud en el último minuto
chart-graphics = La tarjeta gráfica en el último minuto
chart-graphics-memory = Memoria gráfica
chart-memory-over = Memoria de { $app } en { $time }
chart-space = Espacio libre en la unidad { $drive }
line-normal-speed = Velocidad normal
line-interrupts = Demasiadas a partir de aquí: { $limit }
line-loss = Poco fiable a partir de aquí: { $limit }
device-disk = Disco { $drive }

## One minute is recorded

now-recording = { $count } de { $total } segundos grabados
now-recording-stop = Detener
now-recording-show = Mostrar la grabación
now-recording-save = Guardar como archivo

## Cooling tips, the page behind the button of throttle-heat

cooling-title = Consejos para enfriar
cooling-surface = Pon el PC sobre una superficie dura y plana para que pueda entrar el aire.
cooling-vents = Limpia el polvo de las rejillas de ventilación.
cooling-fan = Comprueba que el ventilador gira.
cooling-apps = Cierra las aplicaciones más ocupadas hasta que el PC se enfríe.

## Processes

processes-count = { $count ->
    [one] { $count } proceso
   *[other] { $count } procesos
}
processes-none = { $count ->
    [one] { $count } proceso usa { $size } de memoria.
   *[other] { $count } procesos usan { $size } de memoria.
}
processes-selected = { $count ->
    [one] { $app } usa { $size } de memoria.
   *[other] { $app } usa { $size } de memoria en { $count } procesos.
}
processes-selected-one = { $name } (PID { $pid }) usa { $size } de memoria.
processes-selected-many = { $count } aplicaciones usan { $size } de memoria entre todas.
processes-found = { $count ->
    [0] Nada coincide con «{ $text }».
    [one] { $count } proceso coincide con «{ $text }».
   *[other] { $count } procesos coinciden con «{ $text }».
}
processes-hits = { $hits } de { $total }
processes-show-all = Mostrar los { $count } procesos
processes-ask-close = Pedir que se cierre
processes-ask-close-many = Pedir a { $count } aplicaciones que se cierren
processes-ask-none = No tiene ninguna ventana que pueda cerrarse.
processes-ask-not = Tasklumen no puede pedir a esta aplicación que se cierre.
processes-end = Finalizar tarea
processes-end-many = Finalizar { $count } tareas
processes-run = Ejecutar nueva tarea
processes-columns = Elegir columnas
processes-part-of-windows = Parte de Windows
processes-name = Nombre
processes-group-apps = Aplicaciones
processes-group-background = En segundo plano
processes-group-windows = Windows
processes-more = { $count } más, cada uno por debajo de { $size }
processes-shared = Controladores y memoria compartida
role-page = Página
role-extension = Extensión
role-graphics = Gráficos
role-network = Red
role-storage = Almacenamiento
role-audio = Sonido
role-video = Vídeo
role-printing = Impresión
role-crash-reports = Informes de errores
role-helper = Auxiliar
processes-state-efficiency = Modo de eficiencia
processes-state-paused = En pausa
processes-state-not-responding = No responde
processes-state-update = Instalando una actualización

## The menu of a row, and the question before "End task"

menu-ask-close = Pedir que se cierre
menu-end = Finalizar tarea
menu-end-tree = Finalizar la tarea y todo lo que inició
menu-efficiency-on = Activar el modo de eficiencia
menu-efficiency-off = Desactivar el modo de eficiencia
menu-details = Mostrar detalles
menu-file = Abrir ubicación del archivo
menu-copy = Copiar nombre y PID
end-title = ¿Finalizar { $app }?
end-title-one = ¿Finalizar { $app } (PID { $pid })?
end-title-many = ¿Finalizar { $count } tareas?
end-text = No podrá pedirte que guardes. El trabajo sin guardar se pierde.
end-text-many = No podrán pedirte que guardes. El trabajo sin guardar se pierde.
end-text-started = También finaliza todo lo que inició: { $count } procesos en total. No podrán pedirte que guardes. El trabajo sin guardar en ellos se pierde.
end-text-windows = Forma parte de Windows. Puede que Windows deje de funcionar o se reinicie.
end-cancel = Cancelar
end-failed = No se pudo finalizar { $app }. Windows no lo permite.
efficiency-failed = No se pudo cambiar el modo de eficiencia de { $app }. Windows no lo permite.
file-failed = No se pudo mostrar el archivo del programa de { $app }.

## A value that cannot be read: a dash, and these words on hover, on focus and for the screen reader

missing-title = No se puede leer { $reading }
missing-not-sampled = Midiendo
missing-not-supported = No disponible en este PC
missing-needs-service = Necesita el servicio de Tasklumen
missing-access-denied = Windows no lo permite
missing-source-failed = No se pudo leer
missing-paused = En pausa para ahorrar energía
missing-partial-title = Al menos { $value }
missing-partial = { $count ->
    [one] No se puede leer { $count } proceso: { $reason }
   *[other] No se pueden leer { $count } procesos: { $reason }
}

## Performance

range-minute = 1 minuto
range-ten-minutes = 10 minutos
range-hour = 1 hora
range-day = 24 horas
range-later = Los periodos más largos llegarán con el historial de los últimos 30 días.
performance-stat = Mínimo { $low }, media { $mean }, máximo { $high }
performance-busiest = Los más ocupados ahora
performance-show-processes = Mostrar en Procesos
performance-cores = { $cores } núcleos, dos subprocesos cada uno
performance-cores-plain = { $cores } núcleos
performance-cores-fast = { $cores } núcleos rápidos
performance-cores-efficient = { $cores } núcleos eficientes
performance-cores-note = La línea sobre una columna es la carga más alta del último minuto.
performance-nothing = No hay mediciones en este periodo
performance-minute = { $name } en el último minuto
performance-network-service = Qué aplicación usa la red solo se puede ver con el servicio de Tasklumen.
performance-wifi = Mostrar el nombre y la señal de la wifi
performance-map = Qué hay en la memoria
performance-map-rest = { $count } más
performance-map-free = Libre
performance-map-shared = Controladores, compartida
fact-speed = Velocidad
fact-base-speed = Velocidad base
fact-processes = Procesos
fact-threads = Subprocesos
fact-handles = Identificadores
fact-uptime = En funcionamiento
fact-cache = Caché L1, L2, L3
fact-temperature = Temperatura
fact-available = Disponible
fact-cached = En caché
fact-committed = Confirmada
fact-read-back = Leída de nuevo del disco
fact-paged-pool = Bloque paginado
fact-non-paged-pool = Bloque no paginado
fact-slots = Ranuras usadas
fact-answer-time = Tiempo de respuesta
fact-free-space = Espacio libre
fact-type = Tipo
fact-read = Leído
fact-written = Escrito
fact-in-use = En uso
fact-received = Recibido
fact-sent = Enviado
fact-link-speed = Velocidad del enlace
fact-adapter = Adaptador
fact-ipv4 = Dirección IPv4
fact-ipv6 = Dirección IPv6
fact-graphics-memory = Memoria gráfica
fact-fan = Ventilador
fact-power = Energía

services-title = { $running } de { $count } servicios en ejecución.
services-is-running = { $name } está en ejecución.
services-is-stopped = { $name } está detenido.
services-is-starting = { $name } se está iniciando.
services-is-stopping = { $name } se está deteniendo.
services-is-paused = { $name } está en pausa.
services-count = { $count ->
    [one] { $count } servicio
   *[other] { $count } servicios
}
services-name = Nombre
services-what = Qué hace
services-state = Estado
services-starts = Inicio
services-pid = PID
services-start = Iniciar
services-stop = Detener
services-restart = Reiniciar
services-reading = Leyendo los servicios…
services-failed = No se pudieron leer los servicios.
services-unchanged = No se cambió nada en este PC.
services-no-pid = No hay PID. Este servicio no está en ejecución.
services-no-description = No hay descripción. El fabricante de este servicio no escribió ninguna.
service-running = En ejecución
service-stopped = Detenido
service-starting = Iniciando…
service-stopping = Deteniendo…
service-paused = En pausa
service-pausing = Pausando…
service-resuming = Reanudando…
service-start-automatic = Automático
service-start-delayed = Automático, retrasado
service-start-manual = Cuando se necesita
service-start-disabled = Desactivado

## What the service of Tasklumen does for an administrator (service.md 6, 7). { $name } is the name of a service or of an app.

admin-explain-title = ¿Pedir un administrador a Windows?
# { $what } is admin-explain-service or admin-explain-startup.
admin-explain-text = { $what } Windows lo pide ahora, y una vez basta hasta que cierres Tasklumen. Mientras dure el acceso de administrador, otros programas de tu cuenta podrían usarlo a través de Tasklumen: renuncia a él con el escudo de la barra de título o con el menú del icono cuando termines. Verás qué cambia antes de que cambie nada.
admin-explain-go = Pedírselo a Windows
admin-explain-service = Iniciar y detener servicios necesita uno.
admin-explain-startup = Cambiar una aplicación que se inicia para todos los usuarios necesita uno.
admin-go-start = Iniciar
admin-go-stop = Detener
admin-go-restart = Reiniciar
admin-go-enable = Activar
admin-go-disable = Desactivar
admin-title-start = ¿Iniciar { $name }?
admin-title-stop = ¿Detener { $name }?
admin-title-restart = ¿Reiniciar { $name }?
admin-title-enable = ¿Iniciar { $name } con Windows?
admin-title-disable = ¿Dejar de iniciar { $name } con Windows?
admin-text-start = Windows también inicia los servicios que necesita.
admin-text-stop = Puede que los programas que lo usan no funcionen hasta que vuelva a ejecutarse.
admin-text-restart = Puede que los programas que lo usan dejen de funcionar un momento.
admin-text-enable = La aplicación se inicia para cada usuario que inicia sesión.
admin-text-disable = La aplicación deja de iniciarse cuando un usuario inicia sesión. Sigue instalada.
# { $names } are the names of services.
admin-also-start = { $count ->
    [one] Se inicia con él otro servicio: { $names }.
   *[other] Se inician con él { $count } servicios más: { $names }.
}
admin-also-stop = { $count ->
    [one] Un servicio lo necesita y se detiene antes: { $names }.
   *[other] { $count } servicios lo necesitan y se detienen antes: { $names }.
}
admin-also-restart = { $count ->
    [one] Un servicio lo necesita. Se detiene antes y se vuelve a iniciar después: { $names }.
   *[other] { $count } servicios lo necesitan. Se detienen antes y se vuelven a iniciar después: { $names }.
}
admin-names-more = { $names } y { $count } más
admin-asking = Preguntando al servicio de Tasklumen…
admin-approving = Esperando a que un administrador responda a la pregunta de Windows…
admin-acting-start = Iniciando { $name }…
admin-acting-stop = Deteniendo { $name }…
admin-acting-restart = Reiniciando { $name }…
admin-acting-enable = Activando { $name }…
admin-acting-disable = Desactivando { $name }…
admin-done-start = { $name } se ha iniciado.
admin-done-stop = { $name } se ha detenido.
admin-done-restart = { $name } se ha reiniciado.
admin-done-enable = { $name } vuelve a iniciarse con Windows.
admin-done-disable = { $name } ya no se inicia con Windows.
admin-done-start-more = { $count ->
    [one] { $name } y otro servicio se han iniciado.
   *[other] { $name } y { $count } servicios más se han iniciado.
}
admin-done-stop-more = { $count ->
    [one] { $name } y un servicio que lo necesita se han detenido.
   *[other] { $name } y { $count } servicios que lo necesitan se han detenido.
}
admin-done-restart-more = { $count ->
    [one] { $name } y un servicio que lo necesita se han reiniciado.
   *[other] { $name } y { $count } servicios que lo necesitan se han reiniciado.
}
# { $why } is one of the reasons below.
admin-not-start = { $name } no se ha iniciado. { $why }
admin-not-stop = { $name } no se ha detenido. { $why }
admin-not-restart = { $name } no se ha reiniciado. { $why }
admin-not-enable = { $name } no se ha activado. { $why }
admin-not-disable = { $name } no se ha desactivado. { $why }
admin-why-error = Windows respondió con el error { $code }.
admin-why-slow = No terminó en 30 segundos.
admin-why-critical = Windows deja de funcionar sin él.
admin-why-protected = Windows lo protege.
admin-why-core = Es una parte central de Windows.
admin-why-security = Protege este PC. Su propio programa puede desactivarlo.
admin-why-self = Forma parte de Tasklumen.
admin-why-hosts = En su proceso se ejecutan otros servicios.
admin-why-too-many = Demasiados servicios lo necesitan.
admin-why-gone = Ya no existe.
admin-why-changed = Algo cambió mientras tanto. Mira la lista y vuelve a intentarlo.
admin-why-acl = Windows no lo permite, ni siquiera a un administrador.
admin-why-unchecked = Tasklumen no pudo comprobarlo, así que no lo toca.
admin-refused = Tasklumen no toca { $name }. { $why }
admin-not-approved = No se cambió nada: ningún administrador lo aprobó.
admin-missing-installed = Esto necesita un administrador, a través del servicio de Tasklumen, que este PC no tiene.
admin-missing-copy = Esto necesita un administrador, y solo la copia de Tasklumen que instaló el programa de instalación puede pedirlo. Esta copia no puede.
admin-no-answer = El servicio de Tasklumen no respondió. No se cambió nada.
admin-grant-ended = La aprobación del administrador ha terminado. No se cambió nada.
admin-expired = La pregunta estuvo abierta más de un minuto. No se cambió nada.
admin-lost = Se perdió la conexión con el servicio de Tasklumen mientras trabajaba. La lista muestra lo que se ejecuta ahora.
# The shield in the title bar while an administrator has approved. It cannot be turned off.
admin-shield = Administrador
admin-give-up = Renunciar
admin-shield-tip = Tasklumen puede actuar como administrador hasta que se cierre. «Renunciar» lo termina ahora.
admin-tray = Puede actuar como administrador hasta que se cierre

startup-title = { $count ->
    [0] Ninguna aplicación se inicia con Windows.
    [one] Una aplicación se inicia con Windows.
   *[other] { $count } aplicaciones se inician con Windows.
}
startup-count = { $count ->
    [one] { $count } entrada
   *[other] { $count } entradas
}
startup-reading = Leyendo las aplicaciones que se inician con Windows…
startup-failed = No se pueden leer las aplicaciones que se inician con Windows.
startup-nothing = Ninguna aplicación se inicia con Windows.
startup-on = Iniciar con Windows
startup-off = No iniciar
startup-starts-with = { $app } se inicia con Windows
startup-asks = Windows pedirá permiso antes
startup-name = Nombre
startup-impact = Ralentiza el inicio
startup-publisher = Editor
startup-starts = Se inicia
startup-high = Alto
startup-medium = Medio
startup-low = Bajo
startup-is-on = Activada
startup-is-off = Desactivada
startup-task = Tarea programada
startup-package = Aplicación de Store
startup-admin = Solo un administrador puede cambiar esta, y Tasklumen aún no puede pedirlo.
startup-in-settings = Las aplicaciones de Store se cambian en Configuración de Windows, en Aplicaciones, Inicio.
startup-is-task = Una tarea programada se cambia en el Programador de tareas.
startup-unknown = Windows no dijo si esta está activada.
startup-gone = { $app } ya no está en la lista de Windows. Abre la página de nuevo para ver la lista nueva.
startup-refused = No se pudo cambiar { $app }. Windows no lo permite.
startup-no-impact = No se sabe cuánto ralentiza el inicio.
startup-no-publisher = No se conoce el editor.
users-title-you = { $name } usa { $size } de memoria en { $count ->
    [one] un proceso
   *[other] { $count } procesos
}.
users-title-away = { $name } tiene la sesión iniciada pero está ausente, y usa { $size } de memoria.
users-title-other = { $name } también tiene la sesión iniciada y usa { $size } de memoria.
users-title-windows = Windows y los servicios usan { $size } de memoria en { $count ->
    [one] un proceso
   *[other] { $count } procesos
}.
users-title-alone = Solo tú tienes la sesión iniciada en este PC.
users-session = Sesión { $id }
users-you = Tú
users-disconnected = Desconectado
users-windows = Windows y servicios
users-more = { $count ->
    [one] un proceso más
   *[other] { $count } procesos más
}
users-name = Nombre
users-signed-in = Sesión iniciada
users-cpu = Procesador
users-memory = Memoria
users-disk = Disco
users-network = Red
users-disconnect = Desconectar
users-sign-out = Cerrar sesión
users-later = Desconectar y cerrar sesión llegarán en una versión posterior.
users-no-signin = No se puede leer la hora de inicio de sesión.
users-no-cpu = No se puede leer el uso del procesador.
users-no-disk = No se puede leer el uso del disco.
users-no-net = No se puede leer el uso de la red.
details-title = { $name }, PID { $pid }, usa { $size } de memoria.
details-title-all = { $count } procesos usan { $size } de memoria.
details-none = Ningún proceso coincide con «{ $filter }».
details-name = Nombre
details-pid = PID
details-status = Estado
details-user = Usuario
details-cpu = Procesador
details-memory = Memoria, MB
details-cpu-time = Tiempo de procesador
details-running = En ejecución
details-suspended = Suspendido
details-not-responding = No responde
details-efficiency = Modo de eficiencia
details-no-user = No se puede leer el usuario.
details-no-cpu = No se puede leer el uso del procesador.
value-of = { $value } de { $total }
value-per-second = { $count } por segundo
value-active = { $pct } ocupado
value-uptime = { $days } días { $hours } h

## Settings, what the page says about its own file. The second one also stands on Now, above what is said about the history.

settings-unreadable = No se puede leer el archivo de configuración, así que no se graba nada y aquí no se puede cambiar nada. Tasklumen lo sigue intentando durante unos segundos, y de nuevo la próxima vez que se inicie.
settings-damaged = El archivo de configuración estaba dañado, así que Tasklumen vuelve a usar los valores predeterminados. La lista de aplicaciones que no se graban también está vacía.

## Settings, the group History (system-surfaces.md 2.3). A change works at once; there is no "Save".

settings-history = Historial
settings-keep = Guardar un historial en este PC
settings-keep-text = Nombres de aplicaciones y lo que usaron. Sin títulos de ventanas ni nombres de archivos. No se envía nada.
settings-keep-for = Conservar durante
# $size: the size of the file, with its unit.
settings-keep-for-text = El archivo ocupa ahora { $size }. No está cifrado: los programas que se ejecutan con tu cuenta pueden leerlo.
settings-keep-for-no-size = No está cifrado: los programas que se ejecutan con tu cuenta pueden leerlo.
settings-days = { $days ->
    [one] { $days } día
   *[other] { $days } días
}
settings-pause = Pausar el historial
settings-pause-text = No se graba nada hasta entonces. Mirar atrás muestra un hueco.
settings-pause-hour = 1 hora
settings-pause-tomorrow = Hasta mañana
# { $time } is a time of day, such as 15:32.
settings-paused = El historial está en pausa hasta las { $time }
settings-paused-tomorrow = El historial está en pausa hasta mañana
settings-go-on = Continuar
settings-not-recorded = Aplicaciones que no se graban
settings-not-recorded-none = Ninguna. Lo que usa una aplicación así solo cuenta en la suma de todas las demás, también lo que usó antes.
settings-not-recorded-text = Lo que usan solo cuenta en la suma de todas las demás aplicaciones. Sus nombres solo se guardan en el archivo de configuración.
settings-not-recorded-add = Agregar una aplicación
settings-not-recorded-again = Volver a grabar
settings-not-recorded-choose = Las aplicaciones de los últimos 30 días
settings-not-recorded-reading = Leyendo las aplicaciones…
settings-not-recorded-nothing = No se ha grabado ninguna aplicación en los últimos 30 días.
# { $app } is the name of the app.
ask-not-record = ¿Dejar de grabar { $app }?
ask-not-record-text = Lo que usó hasta ahora pasa a la suma de todas las demás aplicaciones y ya no se podrá mostrar por separado, y lo que Tasklumen averiguó sobre ella se elimina. Su nombre solo queda en la configuración.
ask-not-record-button = Dejar de grabar
settings-copy = Guardar una copia
settings-copy-text = Un archivo para una hoja de cálculo o un programa. Solo va donde lo guardes.
settings-copy-button = Guardar
settings-copy-saving = Guardando la copia…
# { $file } is the name of the file, without its folder.
settings-copy-saved = Guardado como { $file }.
settings-copy-saved-table = Guardado como { $file }. Un nombre que termina en .json lo guarda todo, para un programa.
settings-copy-empty = Aún no se ha grabado nada.
# { $why } is what Windows said.
settings-copy-failed = No se guardó la copia: { $why }
settings-delete = Eliminar el historial
settings-delete-text = El historial eliminado no se puede recuperar.
settings-delete-off = Mientras está desactivado no hay historial.
settings-deleting = La eliminación aún está terminando.
settings-deleted = Historial eliminado.
settings-last-hour = Última hora
settings-last-day = Último día
settings-delete-all = Eliminar todo
settings-cancel = Cancelar

## The questions before history is deleted. "Cancel" comes first and has the focus, so Enter never deletes.

ask-delete-all = ¿Eliminar todo el historial?
ask-delete-all-text = { $days ->
    [one] El historial del último día se quita de este PC. No se puede recuperar. Tu configuración se conserva.
   *[other] El historial de los últimos { $days } días se quita de este PC. No se puede recuperar. Tu configuración se conserva.
}
ask-delete-hour = ¿Eliminar el historial de la última hora?
ask-delete-day = ¿Eliminar el historial de las últimas 24 horas?
ask-delete-part-text = «Historial de aplicaciones» suma días enteros, así que allí se elimina por completo cada día que toca este periodo. El historial eliminado no se puede recuperar. Tu configuración se conserva.
ask-delete-button = Eliminar
ask-turn-off = ¿Desactivar el historial?
ask-turn-off-text = { $days ->
    [one] El historial del último día se quita de este PC, y a partir de ahora no se guarda nada. No se puede recuperar.
   *[other] El historial de los últimos { $days } días se quita de este PC, y a partir de ahora no se guarda nada. No se puede recuperar.
}
ask-turn-off-button = Desactivar

## Settings, the group Window, and what the title bar says while the numbers stand still.

settings-window = Ventana
settings-speed = Velocidad de actualización
speed-high = Alta
speed-normal = Normal
speed-low = Baja
speed-paused = En pausa
# One line each: otherwise the choices move away from the mouse.
settings-speed-high = Los números cambian dos veces por segundo. Usa más procesador.
settings-speed-normal = Los números cambian cada segundo.
settings-speed-low = Los números cambian cada 4 segundos. F5 mide al momento.
settings-speed-paused = Los números se quedan quietos. F5 mide una vez.
# { $time } is a time of day with seconds, such as 15:32:08.
speed-paused-at = En pausa a las { $time }
speed-go-on = Continuar
early-paused = Resultado provisional. F5 vuelve a medir.

## "Record one minute": what the title bar says about it, and the line under the button on Now.

# The short ones stand in a narrow window.
minute-runs = Grabando: { $count } de 60 segundos
minute-runs-short = { $count } de 60 s
minute-ready = Grabado: { $count ->
    [one] { $count } segundo
   *[other] { $count } segundos
}
minute-ready-short = Grabado
minute-saving = Guardando la grabación…
minute-saving-short = Guardando…
minute-saved = Guardado como { $file }
minute-saved-short = Guardado
# { $why } is what Windows says.
minute-failed = No se guardó la grabación: { $why }
minute-failed-short = Sin guardar
minute-stop = Detener
minute-save = Guardar
minute-save-it = Guardar la grabación
minute-discard = Descartar la grabación
minute-close = Cerrar
minute-note-runs = Grabando, { $count } de 60 segundos. Usa el PC como cuando va lento y deja esta ventana abierta.
minute-note-ready = Solo está en esta ventana hasta que la guardes. En el archivo, tus aplicaciones se llaman App-A, App-B, etc.
minute-note-saved = Guardado como { $file }. Échale un vistazo antes de dárselo a alguien.

## Settings, the group Tray, and the question at the first close of the window (contracts.md 12.6).

settings-tray = Bandeja del sistema
settings-start = Iniciar con Windows
settings-start-text = Al iniciar sesión, solo aparece el icono en la bandeja, sin ventana.
settings-start-refused = Windows no permitió el cambio, así que sigue como antes.
settings-stay = Quedarse en la bandeja al cerrar la ventana
settings-stay-text = El icono muestra lo ocupado que está el procesador y se ilumina cuando Tasklumen encuentra qué ralentiza el PC.
settings-stay-on = El icono muestra lo ocupado que está el procesador y se ilumina cuando Tasklumen encuentra qué ralentiza el PC. Ctrl+Alt+Esc abre la ventana.
settings-stay-taken = El icono muestra lo ocupado que está el procesador y se ilumina cuando Tasklumen encuentra qué ralentiza el PC. Otro programa usa Ctrl+Alt+Esc, así que solo un clic en el icono abre la ventana.
settings-widget = Widget flotante
settings-widget-off = Una ventana pequeña que se queda delante y dice qué ralentiza el PC.
settings-widget-on = Se queda delante. Arrástralo donde quieras; un clic abre Tasklumen.

# The group AI assistants. "tl mcp" is a command and stays as it is.
settings-assistants = Asistentes de IA
settings-assistants-now = Dejar que los asistentes de IA pregunten a Tasklumen
settings-assistants-now-text = Un asistente que conectes con "tl mcp" podrá leer los nombres de tus aplicaciones y lo que usan. No puede cambiar nada. La mayoría de los asistentes envían lo que leen a su fabricante.
settings-assistants-history = También el historial
settings-assistants-history-text = Qué ralentizó este PC antes y qué aplicaciones usaron más entonces.

# The group Task Manager: whether Ctrl+Shift+Esc opens Tasklumen. "Ctrl+Alt+Esc" stays as it is.
settings-task-manager = Administrador de tareas
settings-instead = Abrir Tasklumen en su lugar
settings-instead-off = A menudo basta con Ctrl+Alt+Esc, y no cambia nada en Windows.
settings-instead-on = Ctrl+Mayús+Esc y el menú de la barra de tareas abren Tasklumen en lugar del Administrador de tareas de Windows.
settings-instead-other = Ahora { $tool } se abre en lugar del Administrador de tareas de Windows.
settings-instead-removed = El Administrador de tareas de Windows vuelve a abrirse, porque algo quitó el cambio. Los programas de seguridad suelen hacerlo. Ctrl+Alt+Esc no necesita ningún cambio.
settings-instead-portable = Esto necesita la versión instalada.
settings-instead-running = El programa de instalación lo está cambiando. Windows pide primero un administrador.
settings-instead-unchanged = No se cambió nada.
settings-instead-safe-mode = No se cambió nada. Windows está en modo seguro.
settings-instead-unusual-path = No se cambió nada. La ruta de la carpeta de programas tiene caracteres que una tarea programada de Windows no puede usar.
settings-instead-path-filter = No se cambió nada. Otra herramienta ha cambiado cómo inicia Windows su Administrador de tareas.
settings-instead-policy = No se cambió nada. Tu organización no te permite abrir un administrador de tareas.
settings-instead-app-locker = No se cambió nada. Este PC tiene reglas sobre qué programas pueden ejecutarse. Podrían bloquear Tasklumen en cualquier momento, y entonces no se abriría ningún administrador de tareas.
settings-instead-blocked = No se cambió nada. Tasklumen no puede iniciarse en lugar del Administrador de tareas de Windows en este PC. Puede que lo bloquee un programa de seguridad o una regla de tu organización.
settings-own = Administrador de tareas de Windows
settings-own-text = Abre el Administrador de tareas de Windows, también mientras Tasklumen se abre en su lugar.
settings-own-open = Abrir
instead-ask = ¿Abrir Tasklumen en lugar del Administrador de tareas de Windows?
instead-ask-other = Ahora { $tool } se abre en su lugar. Tasklumen lo sustituye, y al desactivarlo vuelve { $tool } si sigue ahí.
instead-ask-shortcut = Ctrl+Alt+Esc abre Tasklumen sin cambiar nada en Windows, mientras Tasklumen siga en la bandeja. Si te basta con eso, para aquí.
instead-ask-change = Si lo activas, Windows inicia Tasklumen en lugar de su propio Administrador de tareas. Para ello, el programa de instalación pone un valor en el registro y agrega dos tareas programadas, que devuelven el Administrador de tareas de Windows si Tasklumen se daña. El Administrador de tareas de Windows en sí no cambia.
instead-ask-security = Algunos programas de seguridad, como Kaspersky y Malwarebytes, avisan de este valor o lo quitan, porque el malware también lo usa. Puedes desactivarlo aquí en cualquier momento. Sin Tasklumen, quita Tasklumen en Configuración > Aplicaciones, o escribe esto en un terminal que se ejecute como administrador: { $command }
instead-ask-go = Activar

# The group Updates: whether Tasklumen asks GitHub once a day for a new version (PRIVACY.md). "GitHub",
# "Scoop" and "scoop update tasklumen" stay as they are. { $version } is a number such as 0.2.0.
settings-updates = Actualizaciones
settings-updates-check = Buscar una versión nueva una vez al día
settings-updates-not-asked = Tasklumen no pregunta nada hasta que lo actives. Entonces pregunta a GitHub, que ve tu dirección IP, como en cualquier descarga.
settings-updates-off = Tasklumen no pregunta nada. El programa de instalación de la página de versiones instala una versión más nueva.
settings-updates-on = Tasklumen pregunta a GitHub una vez al día, que ve tu dirección IP, como en cualquier descarga.
settings-updates-no-keys = Esta versión aún no tiene claves para comprobar una nueva, así que no pregunta nada. El programa de instalación de la página de versiones instala una versión más nueva.
settings-updates-asking = Preguntando a GitHub por la versión más reciente.
settings-updates-newest = Esta es la versión más reciente.
settings-updates-newer = Ha salido la versión { $version }. Su programa de instalación de la página de versiones la instala sobre esta.
settings-updates-scoop = Ha salido la versión { $version }. Scoop actualiza esta copia: scoop update tasklumen
settings-updates-unverified = No se pudo verificar la información de la actualización, así que no se guardó nada.
settings-updates-unconfirmed = No se pudo confirmar que esta sea la versión más reciente.
settings-updates-unpublished = Ahora mismo no hay información de actualizaciones en GitHub. Tasklumen volverá a preguntar más tarde.
settings-updates-unreachable = No se pudo conectar con GitHub. Tasklumen volverá a preguntar más tarde.
settings-updates-now = Buscar ahora
settings-updates-here = Ha salido la versión { $version }, y esta copia puede instalarla.
# The row of a newer version that this copy installs. { $percent } is a whole number from 0 to 100.
settings-update = Versión { $version }
settings-update-ready = «Instalar» la descarga de GitHub, y el programa de instalación la coloca tras la aprobación de Windows. Tasklumen se cierra un momento y se vuelve a abrir.
settings-update-ready-app = «Instalar» la descarga de GitHub y la pone en lugar de esta copia. Tasklumen se cierra un momento y se vuelve a abrir con la versión nueva.
settings-update-downloading = Descargando: { $percent }% listo.
settings-update-setup = El programa de instalación la está instalando. Windows pide primero un administrador, y la ventana del programa de instalación muestra el resto.
settings-update-exchanging = Los archivos nuevos ocupan el lugar de los antiguos y se inicia la versión nueva. Su ventana aparece en lugar de esta.
settings-update-download-failed = La descarga no terminó y no se cambió nada. «Instalar» lo vuelve a intentar.
settings-update-damaged = La descarga no coincidía con la versión, tampoco la segunda vez, así que se eliminó y no se cambió nada.
settings-update-no-setup = Falta el programa de instalación de esta copia o no se inicia. El programa de instalación de la página de versiones repara Tasklumen e instala la versión nueva.
settings-update-not-installed = El programa de instalación no la instaló y no se cambió nada: su ventana dijo por qué, o nadie lo aprobó en Windows.
settings-update-not-exchanged = Los archivos nuevos no pudieron ocupar el lugar de los antiguos y no se cambió nada: puede que la carpeta sea de solo lectura, que el disco esté lleno o que un archivo esté en uso. La página de versiones también tiene la versión nueva.
settings-update-not-proven = La versión nueva no mostró sus datos aquí a tiempo, así que sus archivos se quitaron y volvió esta versión. No se cambió nada más.
settings-update-install = Instalar
settings-update-cancel = Cancelar
settings-releases = Versiones
settings-releases-text = Cada versión de Tasklumen con su programa de instalación y lo que cambió, en GitHub.
settings-releases-open = Abrir
settings-crashes = Informes de fallos
settings-crashes-send = Enviar un informe después de un fallo
settings-crashes-no-server = Esta versión aún no tiene una dirección para los informes de fallos. No escribe, pregunta ni envía nada.
settings-crashes-never-text = No se envía nada. Lo que un fallo dejó en este PC se elimina en el siguiente inicio.
settings-crashes-ask-text = Después de un fallo, el siguiente inicio muestra el informe completo y lo envía solo si aceptas.
settings-crashes-always-text = Después de un fallo, el siguiente inicio envía el informe sin preguntar: la versión de Tasklumen, la versión de Windows y el lugar en el código.
settings-crashes-sending = Enviando el informe…
settings-crashes-sent = El informe se envió.
settings-crashes-not-sent = No se pudo enviar el informe. Se queda en este PC hasta el siguiente inicio.
settings-crashes-refused = El servidor no aceptó el informe, así que se eliminó.
settings-crashes-never = Nunca
settings-crashes-ask = Preguntar cada vez
settings-crashes-always = Siempre
crash-ask = Tasklumen se cerró de forma inesperada. ¿Enviar un informe?
crash-ask-text = Este es el informe completo. Va a Solvaris, que crea Tasklumen, y no contiene nombres de tus aplicaciones, de tus archivos ni de personas.
crash-ask-send = Enviar
crash-ask-delete = No enviar
widget-off = Desactivado
widget-small = Pequeño
widget-medium = Mediano
widget-large = Grande
widget-hide = Ocultar el widget
ask-stay = ¿Mantener Tasklumen en la bandeja?
ask-stay-text = Su icono muestra lo ocupado que está el procesador y se ilumina cuando Tasklumen encuentra qué ralentiza el PC. Un clic en él o Ctrl+Alt+Esc vuelve a abrir esta ventana. Puedes cambiarlo en Configuración.
ask-stay-text-taken = Su icono muestra lo ocupado que está el procesador y se ilumina cuando Tasklumen encuentra qué ralentiza el PC. Un clic en él vuelve a abrir esta ventana. Puedes cambiarlo en Configuración.
ask-stay-button = Mantener en la bandeja
ask-stay-quit = Salir

## The menu of the icon in the tray, and what it says when no window opens.

tray-open = Abrir Tasklumen
tray-windows = Abrir el Administrador de tareas de Windows
tray-give-up-admin = Renunciar al acceso de administrador
tray-quit = Salir
tray-no-window = No se pudo abrir la ventana. En su lugar se abre el Administrador de tareas de Windows.

## App history (system-pages.md 2.1): what each app used over whole days. "Approximate" is part of the label, because the time is added up from samples.

history-today = Hoy
history-clear = Borrar el historial
history-name = Nombre
history-apps = { $count ->
    [one] { $count } aplicación
   *[other] { $count } aplicaciones
}
history-cpu = Tiempo de procesador, aproximado
history-io = Leído y escrito
history-net = Red
history-more = { $count ->
    [0] Otras aplicaciones y partes de Windows
    [one] { $count } aplicación o parte de Windows más
   *[other] { $count } aplicaciones y partes de Windows más
}
history-no-net = No se puede leer el uso de la red. Necesita el servicio de Tasklumen, que no estaba en marcha mientras se usaba esta aplicación.
history-net-part = El uso de la red solo se midió mientras el servicio de Tasklumen estaba en marcha.
history-nothing = { $days ->
    [1] Aún no se ha grabado nada hoy.
   *[other] Aún no se ha grabado nada en los últimos { $days } días.
}
history-off = Mientras está desactivado no hay historial. Se puede activar en Configuración.
history-since = Grabado en este PC desde el { $day } de { $month ->
    [1] enero
    [2] febrero
    [3] marzo
    [4] abril
    [5] mayo
    [6] junio
    [7] julio
    [8] agosto
    [9] septiembre
    [10] octubre
    [11] noviembre
   *[12] diciembre
}. No se sabe nada de antes.

## Look back (system-surfaces.md 2.2). <b>...</b> is the number that the title stresses.

look-title-hour = { $count ->
    [0] Nada ralentizó tu PC en la última hora.
    [one] Algo ralentizó tu PC <b>una vez</b> en la última hora.
   *[other] Algo ralentizó tu PC <b>{ $count } veces</b> en la última hora.
}
look-title-day = { $count ->
    [0] Nada ralentizó tu PC en las últimas 24 horas.
    [one] Algo ralentizó tu PC <b>una vez</b> en las últimas 24 horas.
   *[other] Algo ralentizó tu PC <b>{ $count } veces</b> en las últimas 24 horas.
}
look-title-week = { $count ->
    [0] Nada ralentizó tu PC en los últimos 7 días.
    [one] Algo ralentizó tu PC <b>una vez</b> en los últimos 7 días.
   *[other] Algo ralentizó tu PC <b>{ $count } veces</b> en los últimos 7 días.
}
look-title-month = { $count ->
    [0] Nada ralentizó tu PC en los últimos 30 días.
    [one] Algo ralentizó tu PC <b>una vez</b> en los últimos 30 días.
   *[other] Algo ralentizó tu PC <b>{ $count } veces</b> en los últimos 30 días.
}
look-off = Mirar atrás necesita el historial.
look-open-settings = Abrir Configuración
look-back = Atrás
look-yesterday = Ayer
look-at-yesterday = Ayer a las { $time }
look-date = { $day } de { $month ->
    [1] enero
    [2] febrero
    [3] marzo
    [4] abril
    [5] mayo
    [6] junio
    [7] julio
    [8] agosto
    [9] septiembre
    [10] octubre
    [11] noviembre
   *[12] diciembre
}
look-seconds = { $seconds } s
look-minutes = { $minutes } min
look-hours = { $minutes ->
    [0] { $hours } h
   *[other] { $hours } h { $minutes } min
}
look-gap-times = De { $from } a { $to }
look-gap-off = El PC estaba apagado
look-gap-asleep = El PC estaba en suspensión
look-gap-paused = El historial estaba en pausa
look-gap-not-running = Tasklumen no estaba en marcha
look-gap-unknown = Aquí no se midió nada
look-said = Lo que dijo Tasklumen a las { $time }
look-when = De { $from } a { $to }, { $length }.
look-show-app = Mostrar { $app } en Procesos
look-app-gone = { $app } no está en ejecución ahora.
look-open = Mirar atrás
look-range-off = El historial no se guarda tanto tiempo.
look-list = Lo que ralentizó el PC
look-row = { $time }, { $title }, { $length }
look-row-day = { $day }, { $time }, { $title }, { $length }
look-picture = { $range }. { $times }. { $count ->
    [0] Nada estuvo por encima de la línea.
    [one] Una vez por encima de la línea.
   *[other] { $count } veces por encima de la línea.
}
look-picture-gap = { $times }, { $words }.
look-picture-at = { $day } { $time }
look-picture-waiting = { $range }. { $times }.

## The command line: `tl history` and `tl ps`.

past-processor = Usó más procesador, de media
past-memory = Usó más memoria, de media
past-nothing = No se grabó nada en este periodo.
past-since = Grabado desde: { $day } { $time }
past-until = Grabado hasta: { $day } { $time }
ps-more = { $count ->
    [one] Hay 1 más. Agrega --all para verlo.
   *[other] Hay { $count } más. Agrega --all para verlos.
}

## Themes, in Settings. The names of the six further themes are names and are not translated.

theme-title = Tema
theme-windows = Igual que Windows
theme-light = Claro
theme-dark = Oscuro
theme-accent = Usar el color de énfasis de Windows
theme-contrast = Hay un tema de contraste de Windows activado. Se usa en lugar de esta opción.
theme-replaced = { $count ->
    [one] Se sustituyó { $count } color porque costaba leerlo: { $names }
   *[other] Se sustituyeron { $count } colores porque costaba leerlos: { $names }
}
theme-refused = Este archivo no es un tema de Tasklumen.

## For the screen reader only

a11y-head = { $head }. { $text }
a11y-percent = { $value } por ciento
a11y-kilobytes = { $count ->
    [one] { $value } kilobyte
   *[other] { $value } kilobytes
}
a11y-megabytes = { $count ->
    [one] { $value } megabyte
   *[other] { $value } megabytes
}
a11y-gigabytes = { $count ->
    [one] { $value } gigabyte
   *[other] { $value } gigabytes
}
a11y-kilobits = { $count ->
    [one] { $value } kilobit
   *[other] { $value } kilobits
}
a11y-megabits = { $count ->
    [one] { $value } megabit
   *[other] { $value } megabits
}
a11y-gigabits = { $count ->
    [one] { $value } gigabit
   *[other] { $value } gigabits
}
a11y-per-second = { $value } por segundo
a11y-hours = { $count ->
    [one] { $count } hora
   *[other] { $count } horas
}
a11y-minutes = { $count ->
    [one] { $count } minuto
   *[other] { $count } minutos
}
a11y-seconds = { $count ->
    [one] { $count } segundo
   *[other] { $count } segundos
}
a11y-column = { $app }, { $value }
a11y-column-lit = { $app }, { $value }, nombrada en la frase
a11y-row-lit = { $name }, nombrada en la frase
a11y-show-in = { $words }, mostrar en { $page }
a11y-others = Todas las demás juntas, { $value }
a11y-free = Libre, { $value }
a11y-reading = { $resource }, { $value }
a11y-reading-of = { $resource }, { $pct }, { $value } de { $total }
a11y-reading-over = { $resource }, { $value }, por encima de su marca de { $limit }
a11y-series = { $title }. Ahora { $now }, mínimo { $low }, máximo { $high }.
a11y-series-limit = { $title }. Ahora { $now }, mínimo { $low }, máximo { $high }. La marca está en { $limit }.
a11y-series-none = { $title }. No hay mediciones en este periodo.
a11y-no-reading = sin medición
a11y-hour = La última hora. { $count ->
    [0] Ningún minuto estuvo por encima de la línea.
    [one] { $count } minuto estuvo por encima de la línea.
   *[other] { $count } minutos estuvieron por encima de la línea.
}
a11y-tile = { $app }, { $value } de { $total }
a11y-missing = { $reading }: no se puede leer, { $why }
a11y-by-app = { $resource } por aplicación
a11y-devices = Dispositivos
a11y-device-lit = { $reading }, indicado en la página «{ $page }»
a11y-adapter = { $name }, recibido { $down }, enviado { $up }
a11y-range = Periodo mostrado
a11y-core = Núcleo { $core }, ahora { $now }, máximo { $high }
a11y-core-two = Núcleo { $core }, primer subproceso ahora { $now }, máximo { $high }, segundo subproceso ahora { $other }, máximo { $other-high }
a11y-thread = Subproceso { $core }, ahora { $now }, máximo { $high }
a11y-sorted-a = Ordenado por { $column }, de la A a la Z
a11y-sorted = Ordenado por { $column }, de mayor a menor
a11y-sorted-up = Ordenado por { $column }, de menor a mayor

## The names of groups that are parts of Windows
title-shared-host = Host de servicio ({ $count } servicios)
title-nothing-to-see = (nombre sin caracteres visibles)
title-virtual-machines = Máquinas virtuales

## The command palette (system-pages.md 2.7). { $app } is the name of an app.
palette-field = Aplicación, página, comando, archivo o puerto
palette-esc = Esc
palette-find = Buscar
palette-apps = Aplicaciones y procesos
palette-commands = Comandos
palette-pages = Páginas
palette-history = Historial
palette-numbers = Números
palette-services = Servicios
palette-last = Usado por última vez
palette-find-path = ¿Qué aplicación usa este archivo o carpeta?
palette-find-port = ¿Qué aplicación usa el puerto { $port }?
palette-ask-close = Pedir a { $app } que se cierre
palette-end = Finalizar { $app }…
palette-file = Abrir la ubicación del archivo de { $app }
palette-ended = Finalizado
palette-pause-hour = Pausar el historial una hora
palette-pause-tomorrow = Pausar el historial hasta mañana
palette-save-copy = Guardar una copia del historial
palette-measure = Medir ahora
palette-pause = Pausar los números
palette-go-on = Dejar que los números continúen
# { $text } is what was typed.
palette-nothing = Nada se llama «{ $text }».
palette-what = Escribe el nombre de una aplicación, una página, un comando o un servicio, la ruta de un archivo o un número de puerto.

## Find (system-pages.md 2.6): which app uses a file, a folder or a port. <b>...</b> is what the title stresses.
nav-find = Buscar quién usa un archivo, una carpeta o un puerto
find-open = Buscar un archivo o puerto
find-back = Volver a Procesos
find-title = ¿Qué aplicación lo usa?
find-field = Un archivo, una carpeta o un número de puerto
find-choose-file = Elegir archivo
find-choose-folder = Elegir carpeta
find-wrong = No es una ruta ni un número de puerto.
find-hint-file = Un archivo o una carpeta
find-hint-file-what = Por qué no se puede eliminar, mover ni cambiar de nombre un archivo. También puedes arrastrarlo aquí.
find-hint-port = Un número de puerto
find-hint-port-what = Qué aplicación responde en este PC, por ejemplo 5173.
find-not-kept = Tasklumen no guarda lo que buscas.
find-looking = Buscando aplicaciones que lo usen…
find-looking-file = Buscando aplicaciones que usen este archivo…
find-looking-folder = Buscando aplicaciones que usen esta carpeta…
find-looking-port = Buscando la aplicación que usa el puerto { $port }…
find-stop = Dejar de buscar
find-seconds = Tarda 3 segundos como mucho.
find-file = { $app } tiene este archivo abierto.
find-file-many = { $count ->
    [one] <b>{ $count } aplicación</b> tiene este archivo abierto.
   *[other] <b>{ $count } aplicaciones</b> tienen este archivo abierto.
}
find-folder = { $app } usa algo de esta carpeta.
find-folder-many = { $count ->
    [one] <b>{ $count } aplicación</b> usa algo de esta carpeta.
   *[other] <b>{ $count } aplicaciones</b> usan algo de esta carpeta.
}
find-port = { $app } usa el puerto { $port }.
find-port-many = { $count ->
    [one] <b>{ $count } aplicación</b> usa el puerto { $port }.
   *[other] <b>{ $count } aplicaciones</b> usan el puerto { $port }.
}
find-nobody-file = <b>Ninguna aplicación</b> tiene este archivo abierto.
find-nobody-folder = <b>Ninguna aplicación</b> usa esta carpeta.
# Some processes could not be checked, so nothing is said about all apps.
find-nobody-partial = No se encontró <b>ninguna aplicación</b>.
find-nobody-port = <b>Ninguna aplicación</b> usa el puerto { $port }.
find-nobody-port-why = Esta página sigue buscando, así que aquí aparecerá una aplicación que empiece a usarlo.
find-port-left = Una aplicación cerró una conexión en él. Windows mantiene el puerto reservado unos minutos después.
find-permissions-file = Si Windows sigue sin dejar eliminarlo o moverlo, puede que la causa sean los permisos del archivo.
find-permissions-folder = Si Windows sigue sin dejar eliminarla o moverla, puede que la causa sean los permisos de la carpeta.
find-partial = Puede que la lista no esté completa.
find-partial-file = Algunos procesos pertenecen a Windows o a otro usuario y no se pudieron comprobar.
find-partial-folder = Algunos procesos pertenecen a Windows o a otro usuario y no se pudieron comprobar, y una carpeta grande puede necesitar más de 3 segundos.
find-partial-stopped = La búsqueda se detuvo antes de terminar.
find-only-this-pc = Solo se ven las aplicaciones de este PC, no las del otro equipo.
find-likely-means = «Probable» significa que Windows asocia el archivo a esta aplicación, pero la aplicación no confirmó que lo necesite.
find-again = Volver a comprobar
find-location = Abrir ubicación del archivo
find-location-failed = No se pudo mostrar este lugar.
find-nothing-there = No hay nada en esta ruta.
find-nothing-there-why = Puede que se haya movido, cambiado de nombre o eliminado.
find-denied = Windows no deja que Tasklumen lo mire.
find-denied-why = Puede que pertenezca a Windows o a otro usuario.
find-failed = Tasklumen no pudo mirarlo.
find-failed-why = Windows informó del error { $code }.
find-ports-failed = No se pudieron leer los puertos.
find-server = Esta ruta lleva a otro equipo, <b>{ $server }</b>.
find-server-why = Para mirar allí, Windows inicia sesión en { $server } con tu nombre. Un servidor en el que no confíes podría aprovecharlo.
find-server-not-yet = Tasklumen no se ha puesto en contacto con él. Además, solo ve las aplicaciones de este PC, no las de { $server }.
find-server-no = No mirar
find-server-yes = Mirar en { $server }
find-app = Aplicación
find-uses = Usa
find-sure = Seguridad
find-protocol = Protocolo
find-here = En este PC
find-there = Otro extremo
find-certain = Seguro
find-likely = Probable
find-folder-itself = La carpeta en sí
# { $file } is the first one, { $count } how many more there are.
find-uses-more = { $file } y { $count } más
find-more = y { $count } más
find-rows-more = { $count ->
    [one] No se muestra { $count } conexión más.
   *[other] No se muestran { $count } conexiones más.
}
find-so-far = { $count } hasta ahora
find-entries = { $count ->
    [one] { $count } entrada
   *[other] { $count } entradas
}
find-state-waiting = Esperando conexiones
find-state-connected = Conectado
find-state-connecting = Conectando
find-state-closing = Cerrando
# UDP, which has no connections.
find-state-open = Abierto
find-no-app = No se puede leer la aplicación. Terminó antes de que Tasklumen pudiera preguntar, o acaba de iniciarse.
find-no-other-side = Aún no hay otro extremo. La aplicación espera una conexión.
find-no-other-side-udp = UDP funciona sin un otro extremo fijo.

## The question of the app while setup removes Tasklumen.

uninstall-ask = ¿Eliminar también tu configuración y el historial?
uninstall-text = Están en { $folder }. Un historial eliminado no se puede recuperar. Lo que conserves volverá a estar ahí la próxima vez que instales Tasklumen.
# A copy for one user removes itself: Windows' own buttons Sí, No and Cancelar answer it.
uninstall-own-ask = ¿Quitar Tasklumen de este PC?
uninstall-own-data = Tu configuración y el historial están en { $folder }. «Sí» también los elimina, y un historial eliminado no se puede recuperar. «No» los conserva para la próxima vez que instales Tasklumen. «Cancelar» no cambia nada.
uninstall-own-running = Tasklumen no se cerró, así que no se quitó nada. ¿Abrir el Administrador de tareas de Windows para finalizarlo?
uninstall-own-in-use = Hay programas usando estos archivos de Tasklumen: { $files }. No se quitó nada más. Cierra esos programas y vuelve a quitar Tasklumen.
uninstall-own-program = Tasklumen se quitó, pero no se pudo eliminar su carpeta: { $folder }. Puedes eliminarla tú.

## The page Now at the first start.

first-title = Algo que debes saber
first-history = { $days ->
    [one] El historial se guarda en este PC durante { $days } día
   *[other] El historial se guarda en este PC durante { $days } días
}
first-history-text = Nombres de aplicaciones y lo que usaron. No se envía nada.
first-off = Desactivar
first-settings = Toda la configuración
