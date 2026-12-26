// The words of the site in Spanish. The same names as in `en.mjs`; the build stops if one is missing.

export default {
  code: 'es',
  lang: 'es',
  dir: 'ltr',
  locale: 'es_ES',
  path: '/es/',
  name: 'Español',

  language: 'Idioma',
  skip: 'Ir al contenido',
  menu: 'Páginas',
  nav: { download: 'Descargar', news: 'Novedades', help: 'Ayuda', privacy: 'Privacidad' },

  home: {
    title: 'Tasklumen: un administrador de tareas para Windows que te dice por qué tu PC va lento',
    description:
      'Tasklumen empieza con una frase clara sobre qué ralentiza tu PC, muestra en qué se basa y dice qué puedes hacer. Gratis y de código abierto, para Windows 10 y 11.',
    heading: 'Un administrador de tareas para Windows que te dice por qué tu PC va lento.',
    lead: 'Empieza por la conclusión: una frase clara sobre qué ralentiza el PC, en qué se basa y qué puedes hacer. Los números están a un clic. Tasklumen propone y tú decides.',
    get: 'Descargar Tasklumen',
    getNote: 'Gratis y de código abierto, para Windows 10 22H2 y Windows 11.',

    stories: '¿Qué ralentiza este PC?',
    story: { memory: 'Memoria', processor: 'Procesador', disk: 'Disco', calm: 'Nada' },
    storyAlt: {
      memory:
        'La página Ahora dice: Tu PC tiene poca memoria: 540 MB libres de 16,0 GB. Northwind Browser es la que más usa, 8,5 GB. Debajo están el motivo, un botón que pide a Northwind Browser que se cierre y unas columnas que comparan lo que usan las aplicaciones. La columna de Northwind Browser está iluminada.',
      processor:
        'La página Ahora dice: El procesador está ocupado al 88%. Lanternfish Video usa el 82%. Debajo están el motivo, un botón que pide a Lanternfish Video que se cierre y unas columnas que comparan lo que usan las aplicaciones. La columna de Lanternfish Video está iluminada.',
      disk: 'La página Ahora dice: El disco está al máximo. Saltmarsh Backup es la que más lee y escribe, 70 MB/s. Debajo están el motivo, un botón que muestra las aplicaciones por uso y unas columnas que comparan lo que usan las aplicaciones. La columna de Saltmarsh Backup está iluminada.',
      calm: 'La página Ahora dice: Tu PC funciona con normalidad. Nada de lo que podemos medir lo ralentiza. Debajo están un botón por si sigue yendo lento y la última hora, minuto a minuto. No hay nada iluminado.',
    },
    pictures: 'Imágenes reales de Tasklumen en su modo de demostración: un PC inventado con aplicaciones inventadas.',

    demoText:
      'La demostración es la misma interfaz en tu navegador, con un PC inventado. Solo se carga cuando haces clic y no lee nada de tu PC.',
    demoButton: 'Probar en el navegador',
    demoFrame: 'Tasklumen con un PC inventado',
    demoLoading: 'Cargando la demostración…',
    demoReady: 'Para salir de la demostración con el teclado, presiona Esc dos veces.',
    demoFailed: 'Este navegador no puede ejecutar la demostración.',

    does: 'Qué hace',
    lookBack: 'Mira atrás',
    lookBackText:
      '¿Qué ralentizó el PC hace diez minutos, o el martes pasado? Ves cada vez que algo lo ralentizó y lo que Tasklumen dijo entonces. El historial de 30 días se queda en tu PC, y en Configuración puedes desactivarlo o eliminarlo.',
    lookBackAlt:
      'Mirar atrás dice: Algo ralentizó tu PC 2 veces en las últimas 24 horas. Un gráfico muestra cuándo, y una lista indica el procesador a las 19:09, por Lanternfish Video, y las actualizaciones de Windows a las 16:47.',
    processes: 'Tiene todas las páginas del Administrador de tareas',
    processesText:
      'Procesos, rendimiento, historial de aplicaciones, aplicaciones de arranque, usuarios, detalles y servicios. Un valor que no puede leer aparece como no disponible, nunca como cero.',
    processesAlt:
      'La página Procesos dice: 187 procesos usan 14,7 GB de memoria. La tabla de debajo está ordenada por memoria, con una barra para cada aplicación.',
    more: [
      [
        'Dice cuándo no hay una causa clara',
        'Memoria llena, un disco que no da abasto, un procesador que baja su velocidad por el calor, una actualización en segundo plano: cada caso tiene su propia regla, basada en mediciones. Si ninguna se cumple, la frase lo dice.',
      ],
      [
        'Encuentra qué mantiene abierto un archivo',
        '«Buscar un archivo o puerto» dice qué programa mantiene abierto un archivo o una carpeta, o cuál usa un puerto de red.',
      ],
      [
        'Pregunta antes de finalizar nada',
        'Primero está «Pedir que se cierre», para que la aplicación pueda preguntar por el trabajo sin guardar. «Finalizar tarea» dice qué se va a perder.',
      ],
    ],

    doesNot: 'Qué no hace',
    doesNotList: [
      'No finaliza ni cambia nada por su cuenta. Propone, y tú haces clic.',
      'No instala ningún controlador. Por eso en muchos PC falta la temperatura del procesador.',
      'No tiene cuenta, ni anuncios, ni estadísticas de uso. Lo que ve [se queda en tu PC](/privacy/).',
      'No limpia, optimiza ni repara Windows.',
      'No pregunta el motivo a un modelo de IA. La frase sale de reglas fijas, y debajo están las mediciones.',
    ],

    download: 'Descargar',
    version: 'Versión {version}, publicada el {date}.',
    firstStart: 'Antes del primer inicio',
    firstStartText: 'Los archivos aún no están firmados. Windows no los conoce, así que puede que te avise.',
    firstStartList: [
      'Puede que el navegador diga que el archivo no se descarga habitualmente.',
      'Puede que Windows muestre «Windows protegió su PC». Si descargaste el archivo desde aquí y quieres continuar, elige *Más información* y luego *Ejecutar de todas formas*.',
      '**Si el Control inteligente de aplicaciones (Smart App Control) está activado, lo más probable es que Tasklumen no se inicie.** Windows 11 no permite hacer una excepción para un solo programa. Espera a una versión firmada. No desactives la protección por nosotros.',
    ],
    signing: 'Los detalles están en la [Política de firma de código](/code-signing-policy/).',
    files: 'Archivos',
    kindOfPc: 'La mayoría de los PC son x64. En Configuración > Sistema > Acerca de puedes ver de qué tipo es el tuyo.',
    setup: 'Programa de instalación',
    setupText:
      'Instala Tasklumen para todos los usuarios del PC, y entonces pide un administrador, o solo para ti, y entonces no lo pide.',
    portable: 'Versión portátil',
    portableText: 'No instala nada. Descomprime el archivo ZIP e inicia `tasklumen.exe`.',
    fileLabel: { setup: 'Programa de instalación para {arch}', portable: 'ZIP portátil para {arch}' },
    check: 'Comprueba el archivo que descargaste',
    checkText:
      'Compara el SHA-256 de tu archivo con el que aparece aquí. Eso muestra de dónde viene el archivo. No demuestra que un programa sea inofensivo. El código fuente es público.',
    checkMore: 'GitHub compiló cada archivo a partir del código público y guarda un registro de ello. Con la línea de comandos de GitHub:',
    allReleases: '[Esta versión en GitHub]({page}), junto con las anteriores',

    measured: 'Qué medimos',
    measuredText:
      'Medido en un solo PC con Windows 11 x64: la compilación final de la versión {version}, como copia portátil, mientras otros programas usaban entre el {othersLow} y el {othersHigh} del procesador. En tu PC los números serán otros.',
    measuredHead: ['Qué', 'Resultado', 'Cómo se midió'],
    measuredRows: [
      ['Desde el inicio hasta ver datos reales en pantalla', '{start}', 'Mediana de {startRuns} inicios en caliente'],
      ['Cambio a otra página', '{page}', 'Mediana de {pageRuns} cambios, {pageMost} como máximo'],
      ['Uso del procesador con la ventana abierta', '{window}', '{windowMinutes} minutos, mientras guardaba su historial'],
      ['Uso del procesador como icono en la bandeja', '{tray}', '2 minutos'],
    ],
    measuredOpen:
      'La memoria era de {memoryFirst} después del primer minuto y de {memoryLast} después de {memoryMinutes} minutos, con un máximo de {memoryMost}. Lo que ocurre a lo largo de varios días aún no se ha medido.',

    open: 'Código abierto',
    openText:
      'El código está en GitHub con la licencia MIT o la Apache 2.0, la que prefieras. La mayor parte está escrita con herramientas de IA. Cada cambio tiene que superar pruebas automáticas antes de incorporarse.',
    openLinks: [
      ['Código fuente', '{repo}'],
      ['Hoja de ruta', '{repo}/blob/main/ROADMAP.md'],
      ['Informar de un problema', '{repo}/issues/new/choose'],
    ],
  },

  news: {
    title: 'Novedades de Tasklumen',
    description:
      'Los cambios de cada versión de Tasklumen, el administrador de tareas para Windows que dice por qué tu PC va lento.',
    heading: ['La versión más reciente es la', '{version}.'],
    lead: 'Se publicó el {date}. [Descárgala](/#download) o lee qué cambió en cada versión.',
    language: 'La lista de cambios está escrita en inglés.',
    next: 'Qué traerá la próxima versión',
    nextText: 'Estos cambios están terminados, pero aún no están en ninguna versión que se pueda descargar.',
    version: 'Versión {version}',
  },

  help: {
    title: 'Ayuda de Tasklumen',
    description:
      'Qué archivo descargar, qué hacer ante un aviso de Windows, cómo actualizar y quitar Tasklumen, y dónde informar de un problema.',
    heading: ['¿Algo no funciona?', 'Empieza por aquí.'],
    lead: 'Si tu pregunta no está aquí, [hazla en GitHub]({repo}/issues/new/choose). Lo que escribas allí es público, así que no incluyas nombres de archivos ni de personas.',
  },

  privacy: {
    title: 'Privacidad de Tasklumen',
    description:
      'Lo que ve Tasklumen se queda en tu PC: sin cuenta, sin anuncios, sin estadísticas de uso. Qué guarda la aplicación, cuándo pregunta a GitHub y qué hace este sitio web.',
    heading: ['Lo que ve Tasklumen', 'se queda en tu PC.'],
    lead: 'Sin cuenta, sin anuncios, sin estadísticas de uso. Esta página dice qué guarda la aplicación, cuándo se conecta a internet y qué hace este sitio web.',
    app: 'La aplicación',
    site: 'Este sitio web',
    outdated:
      'El texto en inglés ha cambiado desde que se escribió esta traducción. Hasta que se actualice, el que vale es [el texto en inglés]({repo}/blob/main/PRIVACY.md).',
  },

  signing: {
    title: 'Política de firma de código de Tasklumen',
    description:
      'Los archivos de Tasklumen aún no están firmados con un certificado de firma de código. Qué significa eso y cómo comprobar una descarga.',
    heading: ['Los archivos de Tasklumen', 'aún no están firmados.'],
    lead: 'Por eso puede que Windows te avise en el primer inicio. Esta página dice qué significa eso y cómo comprobar una descarga.',
  },

  missing: {
    title: 'Página no encontrada',
    description: 'Esta dirección no lleva a ninguna página.',
    heading: 'No hay ninguna página en esta dirección.',
    text: 'Puede que haya cambiado de sitio. Estas son las páginas del sitio web:',
    home: 'Inicio',
  },

  footer: {
    signing: 'Política de firma de código',
    source: 'Código fuente',
    security: 'Informar de un problema de seguridad',
    maker: 'Creado por Solvaris: [más aplicaciones, juegos y extensiones](https://solvaris-website.pages.dev/)',
    support:
      'Tasklumen es gratis. Si te sirve, puedes apoyarlo en [Ko-fi](https://ko-fi.com/solvaris1), [Buy Me a Coffee](https://buymeacoffee.com/solvaris) o [Patreon](https://www.patreon.com/c/Solvaris).',
    independent:
      'Tasklumen es un proyecto independiente y no está afiliado a Microsoft. Microsoft y Windows son marcas comerciales del grupo de empresas Microsoft.',
  },
};
