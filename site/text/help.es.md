## Descarga y primer inicio

### ¿Qué archivo necesito? {#which-file}

La mayoría de los PC son x64. En Configuración > Sistema > Acerca de puedes ver de qué tipo es el tuyo. El programa de instalación instala Tasklumen para todos los usuarios del PC, y entonces pide un administrador, o solo para ti, y entonces no lo pide. La copia portátil es un archivo ZIP: descomprímelo e inicia `tasklumen.exe`. Los archivos están en la [página de inicio](/#download).

### ¿Qué versiones de Windows necesita? {#windows}

Windows 10 22H2 o Windows 11, x64 o ARM64. Aún no se ha probado en Windows 10, así que ayuda mucho que nos [cuentes]({repo}/issues/new/choose) cómo va allí, también si va bien.

### Windows dice «Windows protegió su PC» {#smartscreen}

Los archivos aún no están firmados, así que Windows no los conoce. Si descargaste el archivo de este sitio o de nuestra [página de versiones]({repo}/releases) y quieres continuar, elige *Más información* y luego *Ejecutar de todas formas*. En el PC de una empresa, puede que la empresa no lo permita.

La [Política de firma de código](/code-signing-policy/) explica cómo comprobar que tienes el archivo que publicamos.

### Tasklumen no se inicia y el Control inteligente de aplicaciones está activado {#smart-app-control}

El Control inteligente de aplicaciones (Smart App Control) es una parte de Windows 11 que bloquea los programas sin firma que no conoce. No permite hacer una excepción para un solo programa. Espera a una versión firmada. No desactives la protección por nosotros.

### Mi antivirus avisa de Tasklumen {#antivirus}

A veces los antivirus avisan por error de programas nuevos que poca gente tiene. No desactives el antivirus por nosotros. [Dinos]({repo}/issues/new/choose) cómo se llama, qué nombre da a la detección y qué versión de Tasklumen tienes.

### Alguien me pide que pegue un comando {#commands}

No somos nosotros. Nadie del proyecto se pondrá en contacto contigo por iniciativa propia para pedirte que pegues un comando, desactives una protección de Windows o instales un certificado. Tasklumen se publica en un solo lugar: las [versiones en GitHub]({repo}/releases).

## El día a día

### ¿Cómo lo abro rápido? {#shortcut}

Cuando cierras la ventana por primera vez, Tasklumen pregunta si debe quedarse en la bandeja. Mientras esté ahí, Ctrl+Alt+Esc lo abre, y en Windows no cambia nada.

### ¿Puede abrirse en lugar del Administrador de tareas de Windows? {#instead}

Sí, en la copia que el programa de instalación instala para todos los usuarios. En Configuración, en el grupo Administrador de tareas, activa «Abrir Tasklumen en su lugar». Desde entonces, Ctrl+Mayús+Esc y el menú de la barra de tareas abren Tasklumen. Windows pide primero un administrador.

Para ello cambia un valor del registro, y dos tareas programadas devuelven el Administrador de tareas de Windows si Tasklumen se daña. El Administrador de tareas de Windows en sí no cambia. El malware también usa ese valor, así que algunos programas de seguridad avisan de él o lo quitan. Puedes volver a desactivarlo en cualquier momento.

### Dice que mi PC funciona con normalidad, pero va lento {#still-slow}

Tasklumen solo nombra una causa cuando puede medirla. Elige «Sigue yendo lento» en la página Ahora. Después, «Grabar un minuto en este PC» crea una grabación que puedes guardar y adjuntar a un [informe]({repo}/issues/new/choose). En ella, tus aplicaciones se llaman App-A, App-B, etc.

### ¿Por qué falta la temperatura del procesador? {#temperature}

En muchos PC solo puede leerla un controlador, y Tasklumen no instala ninguno. Un valor que no puede leer aparece como no disponible, nunca como cero.

### ¿Qué idiomas habla? {#languages}

El idioma en que se muestra Windows, si Tasklumen lo conoce, y si no, inglés. Conoce el inglés, el hebreo, el alemán, el español, el francés, el portugués, el ruso, el chino y el japonés.

### ¿Funciona con un lector de pantalla? {#screen-reader}

Funciona con el Narrador en todas las páginas, en las preguntas, en los menús, en la ventana pequeña de la bandeja y en el widget. También respeta los temas de contraste de Windows. En [Novedades](/whats-new/) están los detalles.

## Actualizar y quitar

### ¿Cómo lo actualizo? {#update}

Si aceptaste en el programa de instalación o en Configuración, Tasklumen pregunta a GitHub una vez al día si hay una versión nueva, y solo la instala cuando presionas «Instalar». También puedes descargar el programa de instalación nuevo e iniciarlo. Pone la versión nueva en el lugar de la anterior, también con Tasklumen abierto, y tu configuración y el historial se conservan. Las versiones anteriores a la 1.0.0 no buscan versiones nuevas, así que hay que instalar la 1.0.0 sobre ellas a mano, una sola vez.

### ¿Cómo lo quito? {#remove}

En Windows, abre Configuración > Aplicaciones y desinstala Tasklumen. Pregunta si también debe eliminar tu configuración y el historial. Si tienes una copia portátil, desactiva «Iniciar con Windows» en su Configuración si lo habías activado, sal de Tasklumen y elimina su carpeta.

## Tus datos

### ¿Envía algo? {#sends}

Solo si aceptas que busque actualizaciones: entonces pregunta a GitHub una vez al día por la versión más reciente, y GitHub ve tu dirección IP. En la página [Privacidad](/privacy/) están los detalles.

### ¿Dónde está el historial? {#history}

En `%LOCALAPPDATA%\Tasklumen`, o junto al programa si es una copia portátil. En Configuración puedes desactivarlo, pausarlo, conservarlo durante 1, 7 o 30 días, o eliminarlo.

## Algo va mal

### ¿Dónde informo de un problema? {#report}

[En GitHub]({repo}/issues/new/choose). El formulario pide la versión, que aparece en Configuración, y lo que dice `tl doctor`. Lo que escribas allí es público, así que no incluyas nombres de archivos ni de personas. Para un problema de seguridad, usa el [formulario privado]({repo}/security/advisories/new).
