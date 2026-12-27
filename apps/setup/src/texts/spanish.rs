use super::{Language, Texts};

pub(super) static TEXTS: Texts = Texts {
    language: Language::Spanish,
    title: "Instalación de Tasklumen",

    install: "Instalar Tasklumen {version}",
    update: "Actualizar Tasklumen {installed} a {version}",
    mend: "Comprobar y reparar Tasklumen {version}",
    about_install: "Tasklumen muestra qué ralentiza este PC. Si se está ejecutando una copia \
                    instalada solo para ti, el programa de instalación la cierra.",
    about_service: "Para todos, el programa de instalación pone Tasklumen en la carpeta de \
                    programas y añade un servicio. Solo se ejecuta mientras Tasklumen lo necesita, \
                    y lee lo que Windows no muestra a nadie más.",
    about_replacement: "El Administrador de tareas de Windows sigue como está. En la copia para \
                        todos los usuarios, la configuración te deja elegir cuál de los dos se \
                        abre con Ctrl+Mayús+Esc.",
    about_update: "El programa de instalación cierra Tasklumen mientras cambia los archivos. Si la \
                   versión nueva no funciona en este PC, vuelve la anterior.",
    about_mend: "El programa de instalación compara cada archivo de esta versión con su propia \
                 copia y reemplaza lo que está dañado o falta.",
    privacy: "Política de privacidad",
    for_all: "Instalar para todos en este PC",
    for_me: "Instalar solo para mí",
    for_me_note: "No hace falta un administrador. Esta copia ve menos de Windows y de otros \
                  usuarios.",
    start_update: "Actualizar",
    start_mend: "Comprobar y reparar",
    administrator: "Windows pide un administrador.",
    update_check: "Buscar una versión nueva una vez al día",

    installing: "Instalando Tasklumen",
    updating: "Actualizando Tasklumen",
    mending: "Comprobando Tasklumen",
    removing: "Quitando Tasklumen",
    replacing: "Cambiando un ajuste de Windows",
    copying: "Copiando archivos",
    service: "Configurando el servicio",
    launcher: "Cambiando el programa que abre Tasklumen",
    closing: "Cerrando Tasklumen",
    starting: "Iniciando Tasklumen",
    finishing: "Terminando",
    going_back: "No ha funcionado. Todo vuelve a como estaba.",
    taking_away: "Quitando archivos",
    stay_on: "El programa de instalación está cambiando los archivos de Tasklumen. Necesita un \
              momento.",

    held_open: "Otro programa está usando un archivo de Tasklumen",
    held_open_by: "{file} está abierto en {programs}. Cierra el programa y vuelve a intentarlo.",
    held_open_by_unknown: "Un programa tiene abierto {file}, y Windows no sabe cuál. Cierra otros \
                           programas y vuelve a intentarlo.",
    try_again: "Volver a intentarlo",
    stop: "Parar y deshacer todo",
    other_copy: "Se está ejecutando otra copia de Tasklumen",
    other_copy_text: "No pertenece a esta instalación. Ciérrala: haz clic con el botón derecho en \
                      su icono, junto al reloj, y luego en «Salir».",
    is_closed: "Ya está cerrada",
    app_stays: "Tasklumen no se cierra",
    app_stays_text: "Espera un poco más o finalízalo en el Administrador de tareas de Windows. Si \
                     continúas de todos modos, su configuración y su historial se quedan en este \
                     PC.",
    wait_longer: "Esperar más",
    open_task_manager: "Abrir el Administrador de tareas de Windows",
    go_on: "Continuar de todos modos",
    older: "Hay instalada una versión más nueva",
    older_text: "En este PC está la versión {installed}, y {version} es más antigua. Puede que la \
                 más antigua no entienda toda la configuración.",
    install_older: "Instalar la versión más antigua",

    installed: "Tasklumen {version} está instalado",
    in_start_menu: "Lo encuentras en el menú Inicio.",
    close_other_first: "Todavía se está ejecutando otra copia de Tasklumen. Ciérrala antes de \
                        abrir esta desde el menú Inicio.",
    in_order: "Tasklumen {version} está en orden",
    in_order_text: "Todos los archivos son correctos y el servicio responde.",
    removed: "Tasklumen se ha quitado",
    data_stays: "Su configuración y su historial siguen en esta carpeta, y puedes eliminarlos: \
                 {folder}",
    later: "Los archivos que aún están en uso desaparecerán la próxima vez que se inicie Windows.",
    previous_is_gone: "Windows vuelve a abrir su propio Administrador de tareas. La herramienta \
                       que se abría antes de Tasklumen ya no existe: {tool}",
    other_tool_stays: "Ahora se abre otra herramienta en lugar del Administrador de tareas de \
                       Windows, y el programa de instalación la ha dejado como está: {tool}",
    for_all_already: "Tasklumen está instalado para todos en este PC",
    for_all_already_text: "Una segunda copia solo para ti no se abriría nunca. Usa la del menú \
                           Inicio.",

    not_installed: "No se pudo instalar Tasklumen",
    not_updated: "No se pudo actualizar Tasklumen",
    not_mended: "No se pudo reparar Tasklumen",
    not_removed: "No se pudo quitar Tasklumen",
    not_replaced: "Tasklumen no puede abrirse en lugar del Administrador de tareas de Windows",
    not_given_back: "No se pudo recuperar el Administrador de tareas de Windows",
    nothing_changed: "No se cambió nada.",
    unfinished: "Todavía no está todo en orden. Vuelve a iniciar el programa de instalación, o \
                 abre la configuración de Windows, ve a las aplicaciones y elige «Modificar» en \
                 Tasklumen.",
    by_hand: "Si Ctrl+Mayús+Esc no abre nada, abre un terminal como administrador y ejecuta este \
              comando. Después, Windows volverá a abrir su propio Administrador de tareas:",
    misuse: "El programa de instalación no sabe qué hacer",
    misuse_text: "Inícialo sin ninguna palabra después de su nombre.",
    show_details: "Mostrar detalles",
    hide_details: "Ocultar detalles",

    busy: "El programa de instalación ya se está ejecutando. Espera a que termine y vuelve a \
           intentarlo.",
    no_administrator: "Esto necesita permisos de administrador, y Windows no los pide en este PC. \
                       Inicia sesión con la cuenta de un administrador y abre allí el programa de \
                       instalación.",
    windows_says: "Mensaje de Windows: {message}",
    journal_of: "El programa de instalación de la versión {version} empezó algo aquí y no lo \
                 terminó. Vuelve a iniciar esa versión del programa de instalación, o una más \
                 nueva.",
    journal_of_unknown: "Un programa de instalación más nuevo empezó algo aquí y no lo terminó. \
                         Descarga la versión más reciente del programa de instalación e iníciala.",
    not_ours: "El programa de instalación no ha creado esto, así que no lo toca: {path}",
    damaged: "Hay archivos de Tasklumen dañados o que faltan. Vuelve a descargar el programa de \
              instalación e inícialo.",
    blocked: "{file} no puede ejecutarse en este PC. Puede que lo bloquee un programa de seguridad \
              o una regla de tu organización.",
    service_is_silent: "El servicio de Tasklumen no responde.",
    app_stayed: "No se pudo cerrar Tasklumen.",
    no_user: "Nadie ha iniciado sesión aquí, así que la versión nueva no puede mostrar que \
              funciona.",
    not_proven: "La versión nueva no funcionó en este PC.",
    package: "La actualización está dañada o no viene de los creadores de Tasklumen.",
    not_local: "La actualización tiene que estar en una unidad de este PC.",
    too_old: "Esta versión ya no se debe instalar. Descarga la más reciente.",
    newer_is_there: "Está instalada la versión más nueva {installed}.",
    step_failed: "Uno de los pasos no funcionó.",
    only_installed: "Solo puede hacerlo la copia de la carpeta de programas.",
    only_without_administrator: "Una copia solo para ti se instala sin permisos de administrador. \
                                 Inicia el programa de instalación de la forma normal.",
    safe_mode: "Windows está en modo seguro.",
    unusual_path: "La ruta de la carpeta de programas tiene caracteres que una tarea programada de \
                   Windows no puede usar.",
    path_filter: "Otra herramienta ha cambiado cómo inicia Windows su Administrador de tareas.",
    policy: "Tu organización no te permite abrir un administrador de tareas.",
    app_locker: "Este PC tiene reglas sobre qué programas pueden ejecutarse. Podrían bloquear \
                 Tasklumen en cualquier momento, y entonces no se abriría ningún administrador de \
                 tareas.",
    other_tool: "Esta herramienta se abre en lugar del Administrador de tareas de Windows, y no \
                 has aceptado renunciar a ella: {tool}",
};
