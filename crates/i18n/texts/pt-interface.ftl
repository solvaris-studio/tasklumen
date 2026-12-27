### Tasklumen in Portuguese (Brazil): the texts of the interface. The same names, marks and values as en-interface.ftl.
### The words of Windows in Brazilian Portuguese, and "você". A button says what happens when it is pressed.
### A message that is missing here is shown in English. A test makes sure that none is.

## Navigation and title bar

nav-now = Agora
nav-processes = Processos
nav-performance = Desempenho
nav-history = Histórico de aplicativos
nav-startup = Aplicativos de inicialização
nav-users = Usuários
nav-details = Detalhes
nav-services = Serviços
nav-settings = Configurações
nav-fold = Mostrar só ícones
nav-unfold = Mostrar nomes
search = Pesquisar processos
search-history = Pesquisar aplicativos
search-startup = Pesquisar aplicativos de inicialização
search-users = Pesquisar usuários
search-services = Pesquisar serviços
search-settings = Pesquisar nas configurações
search-short = Pesquisar
search-clear = Limpar a pesquisa
window-minimize = Minimizar
window-maximize = Maximizar
window-restore = Restaurar
window-close = Fechar
# The demo in a browser. The second stands after "was not saved:", as the reason.
demo-opens-window = Esta é uma demonstração. Em um PC real, outra janela abre aqui.
demo-saves-nothing = a demonstração não salva arquivos.

## Resources. The same five words everywhere.

resource-processor = Processador
resource-memory = Memória
resource-disk = Disco
resource-network = Rede
resource-graphics = Vídeo

## Now

also = Também:
now-others = todos os outros
now-free = livre
now-recommended = recomendado
now-now = agora
now-ago = há { $seconds } s
now-hour = A última hora, minuto a minuto
now-hour-event = { $time } { $title }, { $length }
now-asked = Pedido. { $app } pode estar esperando sua resposta.
now-closed = { $app } foi fechado.
evidence-open = Mostrar o que foi medido
evidence-title = O que foi medido
evidence-reading = Medição
evidence-value = Valor
evidence-limit = Limite
evidence-held = Por
evidence-seconds = { $count } s
evidence-minutes = { $count } min
evidence-hours = { $count } h

## The readings in this table.

evidence-processor = Processador
evidence-interrupts = Sinais do hardware
evidence-one-part = Uma parte do processador
evidence-speed = Velocidade do processador
evidence-free = Memória livre
evidence-paging = Memória movida para o disco
evidence-taken = Memória, com a parte no disco
evidence-grown = Crescimento da memória dele
evidence-disk = Disco
evidence-latency = Tempo de cada solicitação
evidence-space = Espaço livre
evidence-graphics = Placa de vídeo
evidence-graphics-memory = Memória de vídeo
evidence-down = Recebendo
evidence-up = Enviando
evidence-resent = Dados reenviados
evidence-work = A parte dele no processador
evidence-work-disk = A parte dele na leitura e gravação
evidence-opening = Aplicativos abrindo
evidence-hung = Não está respondendo

## The same, where Windows said it. They have no value and no limit.

evidence-offline = Sem conexão com a internet
evidence-restart = O Windows aguarda uma reinicialização
evidence-update = O Windows está instalando atualizações
evidence-scan = A Segurança do Windows está verificando
evidence-warned = O Windows avisou: pouca memória
evidence-slowed = O Windows registrou: o PC está mais lento
evidence-heat = O Windows registrou: o PC está quente

## The pictures on Now: their headings, and the words at a line.

chart-speed = Velocidade no último minuto
chart-network = A rede no último minuto
chart-network-loss = Dados reenviados no último minuto
chart-interrupts = Sinais do hardware no último minuto
chart-latency = Tempo de cada solicitação no último minuto
chart-graphics = A placa de vídeo no último minuto
chart-graphics-memory = Memória de vídeo
chart-memory-over = Memória de { $app } em { $time }
chart-space = Espaço livre na unidade { $drive }
line-normal-speed = Velocidade normal
line-interrupts = Demais a partir daqui: { $limit }
line-loss = Instável a partir daqui: { $limit }
device-disk = Disco { $drive }

## One minute is recorded

now-recording = { $count } de { $total } segundos gravados
now-recording-stop = Parar
now-recording-show = Mostrar a gravação
now-recording-save = Salvar como arquivo

## Cooling tips, the page behind the button of throttle-heat

cooling-title = Dicas de resfriamento
cooling-surface = Coloque o PC sobre uma superfície dura e plana, para que o ar possa entrar.
cooling-vents = Tire a poeira das aberturas de ventilação.
cooling-fan = Verifique se o ventilador está girando.
cooling-apps = Feche os aplicativos mais ocupados até o PC esfriar.

## Processes

processes-count = { $count ->
    [one] { $count } processo
   *[other] { $count } processos
}
processes-none = { $count ->
    [one] { $count } processo usa { $size } de memória.
   *[other] { $count } processos usam { $size } de memória.
}
processes-selected = { $count ->
    [one] { $app } usa { $size } de memória.
   *[other] { $app } usa { $size } de memória em { $count } processos.
}
processes-selected-one = { $name } (PID { $pid }) usa { $size } de memória.
processes-selected-many = { $count } aplicativos usam juntos { $size } de memória.
processes-found = { $count ->
    [0] Nada corresponde a “{ $text }”.
    [one] { $count } processo corresponde a “{ $text }”.
   *[other] { $count } processos correspondem a “{ $text }”.
}
processes-hits = { $hits } de { $total }
processes-show-all = Mostrar os { $count } processos
processes-ask-close = Pedir para fechar
processes-ask-close-many = Pedir para { $count } aplicativos fecharem
processes-ask-none = Ele não tem nenhuma janela que possa fechar.
processes-ask-not = O Tasklumen não consegue pedir para este aplicativo fechar.
processes-end = Finalizar tarefa
processes-end-many = Finalizar { $count } tarefas
processes-run = Executar nova tarefa
processes-columns = Escolher colunas
processes-part-of-windows = Parte do Windows
processes-name = Nome
processes-group-apps = Aplicativos
processes-group-background = Segundo plano
processes-group-windows = Windows
processes-more = Mais { $count }, cada um abaixo de { $size }
processes-shared = Drivers e memória compartilhada
role-page = Página
role-extension = Extensão
role-graphics = Vídeo
role-network = Rede
role-storage = Armazenamento
role-audio = Som
role-video = Vídeo
role-printing = Impressão
role-crash-reports = Relatórios de erros
role-helper = Auxiliar
processes-state-efficiency = Modo de eficiência
processes-state-paused = Pausado
processes-state-not-responding = Não está respondendo
processes-state-update = Instalando uma atualização

## The menu of a row, and the question before "End task"

menu-ask-close = Pedir para fechar
menu-end = Finalizar tarefa
menu-end-tree = Finalizar a tarefa e tudo o que ela iniciou
menu-efficiency-on = Ativar o modo de eficiência
menu-efficiency-off = Desativar o modo de eficiência
menu-details = Mostrar detalhes
menu-file = Abrir local do arquivo
menu-copy = Copiar nome e PID
end-title = Finalizar { $app }?
end-title-one = Finalizar { $app } (PID { $pid })?
end-title-many = Finalizar { $count } tarefas?
end-text = Ele não poderá pedir para você salvar. O trabalho não salvo é perdido.
end-text-many = Eles não poderão pedir para você salvar. O trabalho não salvo é perdido.
end-text-started = Tudo o que ele iniciou também é finalizado: { $count } processos no total. Eles não poderão pedir para você salvar. O trabalho não salvo neles é perdido.
end-text-windows = Isto faz parte do Windows. O Windows pode parar de funcionar ou reiniciar.
end-cancel = Cancelar
end-failed = Não foi possível finalizar { $app }. O Windows não permite.
efficiency-failed = Não foi possível mudar o modo de eficiência de { $app }. O Windows não permite.
file-failed = Não foi possível mostrar o arquivo do programa de { $app }.

## A value that cannot be read: a dash, and these words on hover, on focus and for the screen reader

missing-title = Não é possível ler { $reading }
missing-not-sampled = Medindo
missing-not-supported = Indisponível neste PC
missing-needs-service = Precisa do serviço do Tasklumen
missing-access-denied = O Windows não permite
missing-source-failed = Não foi possível ler
missing-paused = Pausado para economizar energia
missing-partial-title = Pelo menos { $value }
missing-partial = { $count ->
    [one] Não é possível ler { $count } processo: { $reason }
   *[other] Não é possível ler { $count } processos: { $reason }
}

## Performance

range-minute = 1 minuto
range-ten-minutes = 10 minutos
range-hour = 1 hora
range-day = 24 horas
range-later = Períodos mais longos virão com o histórico dos últimos 30 dias.
performance-stat = Mínimo { $low }, média { $mean }, máximo { $high }
performance-busiest = Os mais ocupados agora
performance-show-processes = Mostrar em Processos
performance-cores = { $cores } núcleos, dois threads cada
performance-cores-plain = { $cores } núcleos
performance-cores-fast = { $cores } núcleos rápidos
performance-cores-efficient = { $cores } núcleos eficientes
performance-cores-note = A linha acima de uma coluna é a carga mais alta do último minuto.
performance-nothing = Nenhuma medição neste período
performance-minute = { $name } no último minuto
performance-network-service = Qual aplicativo usa a rede, só o serviço do Tasklumen consegue mostrar.
performance-wifi = Mostrar o nome e o sinal do Wi-Fi
performance-map = O que está na memória
performance-map-rest = Mais { $count }
performance-map-free = Livre
performance-map-shared = Drivers, compartilhada
fact-speed = Velocidade
fact-base-speed = Velocidade base
fact-processes = Processos
fact-threads = Threads
fact-handles = Identificadores
fact-uptime = Tempo ativo
fact-cache = Cache L1, L2, L3
fact-temperature = Temperatura
fact-available = Disponível
fact-cached = Em cache
fact-committed = Confirmada
fact-read-back = Lida de volta do disco
fact-paged-pool = Pool paginado
fact-non-paged-pool = Pool não paginado
fact-slots = Slots usados
fact-answer-time = Tempo de resposta
fact-free-space = Espaço livre
fact-type = Tipo
fact-read = Lido
fact-written = Gravado
fact-in-use = Em uso
fact-received = Recebido
fact-sent = Enviado
fact-link-speed = Velocidade do link
fact-adapter = Adaptador
fact-ipv4 = Endereço IPv4
fact-ipv6 = Endereço IPv6
fact-graphics-memory = Memória de vídeo
fact-fan = Ventilador
fact-power = Energia

services-title = { $running } de { $count } serviços estão em execução.
services-is-running = { $name } está em execução.
services-is-stopped = { $name } está parado.
services-is-starting = { $name } está iniciando.
services-is-stopping = { $name } está parando.
services-is-paused = { $name } está pausado.
services-count = { $count ->
    [one] { $count } serviço
   *[other] { $count } serviços
}
services-name = Nome
services-what = O que faz
services-state = Estado
services-starts = Inicialização
services-pid = PID
services-start = Iniciar
services-stop = Parar
services-restart = Reiniciar
services-reading = Lendo os serviços…
services-failed = Não foi possível ler os serviços.
services-unchanged = Nada foi alterado neste PC.
services-no-pid = Sem PID. Este serviço não está em execução.
services-no-description = Sem descrição. O fabricante deste serviço não escreveu nenhuma.
service-running = Em execução
service-stopped = Parado
service-starting = Iniciando…
service-stopping = Parando…
service-paused = Pausado
service-pausing = Pausando…
service-resuming = Retomando…
service-start-automatic = Automático
service-start-delayed = Automático, atrasado
service-start-manual = Quando necessário
service-start-disabled = Desativado

## What the service of Tasklumen does for an administrator (service.md 6, 7). { $name } is the name of a service or of an app.

admin-explain-title = Pedir um administrador ao Windows?
# { $what } is admin-explain-service or admin-explain-startup.
admin-explain-text = { $what } O Windows pergunta agora, e uma vez basta até você sair do Tasklumen. Enquanto o acesso de administrador durar, outros programas da sua conta poderiam usá-lo pelo Tasklumen: abra mão dele pelo escudo na barra de título ou pelo menu do ícone quando terminar. Você vê o que muda antes de qualquer coisa mudar.
admin-explain-go = Pedir ao Windows
admin-explain-service = Iniciar e parar serviços precisa de um.
admin-explain-startup = Alternar um aplicativo que inicia para todos os usuários precisa de um.
admin-go-start = Iniciar
admin-go-stop = Parar
admin-go-restart = Reiniciar
admin-go-enable = Ativar
admin-go-disable = Desativar
admin-title-start = Iniciar { $name }?
admin-title-stop = Parar { $name }?
admin-title-restart = Reiniciar { $name }?
admin-title-enable = Iniciar { $name } com o Windows?
admin-title-disable = Parar de iniciar { $name } com o Windows?
admin-text-start = O Windows também inicia os serviços de que ele precisa.
admin-text-stop = Os programas que o usam podem não funcionar até ele voltar a ser executado.
admin-text-restart = Os programas que o usam podem parar de funcionar por um momento.
admin-text-enable = O aplicativo inicia para cada usuário que entrar.
admin-text-disable = O aplicativo para de iniciar quando um usuário entra. Ele continua instalado.
# { $names } are the names of services.
admin-also-start = { $count ->
    [one] Outro serviço inicia junto: { $names }.
   *[other] Mais { $count } serviços iniciam junto: { $names }.
}
admin-also-stop = { $count ->
    [one] Um serviço precisa dele e para antes: { $names }.
   *[other] { $count } serviços precisam dele e param antes: { $names }.
}
admin-also-restart = { $count ->
    [one] Um serviço precisa dele. Ele para antes e inicia de novo depois: { $names }.
   *[other] { $count } serviços precisam dele. Eles param antes e iniciam de novo depois: { $names }.
}
admin-names-more = { $names } e mais { $count }
admin-asking = Perguntando ao serviço do Tasklumen…
admin-approving = Aguardando um administrador responder à pergunta do Windows…
admin-acting-start = Iniciando { $name }…
admin-acting-stop = Parando { $name }…
admin-acting-restart = Reiniciando { $name }…
admin-acting-enable = Ativando { $name }…
admin-acting-disable = Desativando { $name }…
admin-done-start = { $name } foi iniciado.
admin-done-stop = { $name } foi parado.
admin-done-restart = { $name } foi reiniciado.
admin-done-enable = { $name } volta a iniciar com o Windows.
admin-done-disable = { $name } não inicia mais com o Windows.
admin-done-start-more = { $count ->
    [one] { $name } e outro serviço foram iniciados.
   *[other] { $name } e mais { $count } serviços foram iniciados.
}
admin-done-stop-more = { $count ->
    [one] { $name } e um serviço que precisa dele foram parados.
   *[other] { $name } e { $count } serviços que precisam dele foram parados.
}
admin-done-restart-more = { $count ->
    [one] { $name } e um serviço que precisa dele foram reiniciados.
   *[other] { $name } e { $count } serviços que precisam dele foram reiniciados.
}
# { $why } is one of the reasons below.
admin-not-start = { $name } não foi iniciado. { $why }
admin-not-stop = { $name } não foi parado. { $why }
admin-not-restart = { $name } não foi reiniciado. { $why }
admin-not-enable = { $name } não foi ativado. { $why }
admin-not-disable = { $name } não foi desativado. { $why }
admin-why-error = O Windows respondeu com o erro { $code }.
admin-why-slow = Não terminou em 30 segundos.
admin-why-critical = O Windows para de funcionar sem ele.
admin-why-protected = O Windows o protege.
admin-why-core = É uma parte central do Windows.
admin-why-security = Ele protege este PC. O próprio programa dele pode desativá-lo.
admin-why-self = Faz parte do Tasklumen.
admin-why-hosts = Outros serviços são executados no processo dele.
admin-why-too-many = Serviços demais precisam dele.
admin-why-gone = Ele não existe mais.
admin-why-changed = Algo mudou nesse meio-tempo. Veja a lista e tente de novo.
admin-why-acl = O Windows não permite, nem para um administrador.
admin-why-unchecked = O Tasklumen não conseguiu verificar, então não mexe nele.
admin-refused = O Tasklumen não mexe em { $name }. { $why }
admin-not-approved = Nada foi alterado: nenhum administrador aprovou.
admin-missing-installed = Isto precisa de um administrador, pelo serviço do Tasklumen, que este PC não tem.
admin-missing-copy = Isto precisa de um administrador, e só a cópia do Tasklumen instalada pelo instalador pode pedir um. Esta cópia não pode.
admin-no-answer = O serviço do Tasklumen não respondeu. Nada foi alterado.
admin-grant-ended = A aprovação do administrador terminou. Nada foi alterado.
admin-expired = A pergunta ficou aberta por mais de um minuto. Nada foi alterado.
admin-lost = A conexão com o serviço do Tasklumen caiu durante o trabalho. A lista mostra o que está em execução agora.
# The shield in the title bar while an administrator has approved. It cannot be turned off.
admin-shield = Administrador
admin-give-up = Abrir mão
admin-shield-tip = O Tasklumen pode agir como administrador até ser fechado. “Abrir mão” encerra isso agora.
admin-tray = Pode agir como administrador até ser fechado

startup-title = { $count ->
    [0] Nenhum aplicativo inicia com o Windows.
    [one] Um aplicativo inicia com o Windows.
   *[other] { $count } aplicativos iniciam com o Windows.
}
startup-count = { $count ->
    [one] { $count } entrada
   *[other] { $count } entradas
}
startup-reading = Lendo os aplicativos que iniciam com o Windows…
startup-failed = Não é possível ler os aplicativos que iniciam com o Windows.
startup-nothing = Nenhum aplicativo inicia com o Windows.
startup-on = Iniciar com o Windows
startup-off = Não iniciar
startup-starts-with = { $app } inicia com o Windows
startup-asks = O Windows vai pedir permissão
startup-name = Nome
startup-impact = Deixa a inicialização lenta
startup-publisher = Editor
startup-starts = Inicia
startup-high = Alto
startup-medium = Médio
startup-low = Baixo
startup-is-on = Ativado
startup-is-off = Desativado
startup-task = Tarefa agendada
startup-package = Aplicativo da Store
startup-admin = Só um administrador pode alternar este, e o Tasklumen ainda não pode pedir um.
startup-in-settings = Aplicativos da Store são alternados nas Configurações do Windows, em Aplicativos, Inicialização.
startup-is-task = Uma tarefa agendada é alternada no Agendador de Tarefas.
startup-unknown = O Windows não disse se este está ativado.
startup-gone = { $app } não está mais na lista do Windows. Abra a página de novo para ver a lista nova.
startup-refused = Não foi possível alternar { $app }. O Windows não permite.
startup-no-impact = Não se sabe o quanto deixa a inicialização lenta.
startup-no-publisher = O editor não é conhecido.
users-title-you = { $name } usa { $size } de memória em { $count ->
    [one] um processo
   *[other] { $count } processos
}.
users-title-away = { $name } entrou, mas está ausente, e usa { $size } de memória.
users-title-other = { $name } também entrou e usa { $size } de memória.
users-title-windows = O Windows e os serviços usam { $size } de memória em { $count ->
    [one] um processo
   *[other] { $count } processos
}.
users-title-alone = Só você entrou neste PC.
users-session = Sessão { $id }
users-you = Você
users-disconnected = Desconectado
users-windows = Windows e serviços
users-more = { $count ->
    [one] mais um processo
   *[other] mais { $count } processos
}
users-name = Nome
users-signed-in = Entrou
users-cpu = Processador
users-memory = Memória
users-disk = Disco
users-network = Rede
users-disconnect = Desconectar
users-sign-out = Sair
users-later = Desconectar e sair virão em uma versão posterior.
users-no-signin = Não é possível ler a hora de entrada.
users-no-cpu = Não é possível ler o uso do processador.
users-no-disk = Não é possível ler o uso do disco.
users-no-net = Não é possível ler o uso da rede.
details-title = { $name }, PID { $pid }, usa { $size } de memória.
details-title-all = { $count } processos usam { $size } de memória.
details-none = Nenhum processo corresponde a “{ $filter }”.
details-name = Nome
details-pid = PID
details-status = Status
details-user = Usuário
details-cpu = Processador
details-memory = Memória, MB
details-cpu-time = Tempo de processador
details-running = Em execução
details-suspended = Suspenso
details-not-responding = Não está respondendo
details-efficiency = Modo de eficiência
details-no-user = Não é possível ler o usuário.
details-no-cpu = Não é possível ler o uso do processador.
value-of = { $value } de { $total }
value-per-second = { $count } por segundo
value-active = { $pct } ocupado
value-uptime = { $days } dias { $hours } h

## Settings, what the page says about its own file. The second one also stands on Now, above what is said about the history.

settings-unreadable = Não é possível ler o arquivo de configurações. Por isso, nada é gravado e nada pode ser alterado aqui. O Tasklumen continua tentando por alguns segundos, e de novo na próxima vez que for iniciado.
settings-damaged = O arquivo de configurações estava danificado, por isso o Tasklumen voltou a usar os valores padrão. A lista de aplicativos que não são gravados também está vazia.

## Settings, the group History (system-surfaces.md 2.3). A change works at once; there is no "Save".

settings-history = Histórico
settings-keep = Manter um histórico neste PC
settings-keep-text = Nomes de aplicativos e o que eles usaram. Sem títulos de janelas nem nomes de arquivos. Nada é enviado.
settings-keep-for = Manter por
# $size: the size of the file, with its unit.
settings-keep-for-text = O arquivo tem agora { $size }. Ele não é criptografado: os programas executados na sua conta podem lê-lo.
settings-keep-for-no-size = Ele não é criptografado: os programas executados na sua conta podem lê-lo.
settings-days = { $days ->
    [one] { $days } dia
   *[other] { $days } dias
}
settings-pause = Pausar o histórico
settings-pause-text = Nada é gravado até lá. Olhar para trás mostra uma lacuna.
settings-pause-hour = 1 hora
settings-pause-tomorrow = Até amanhã
# { $time } is a time of day, such as 15:32.
settings-paused = O histórico está pausado até { $time }
settings-paused-tomorrow = O histórico está pausado até amanhã
settings-go-on = Continuar
settings-not-recorded = Aplicativos que não são gravados
settings-not-recorded-none = Nenhum. O que um aplicativo assim usa só conta na soma de todos os outros, inclusive o que usou antes.
settings-not-recorded-text = O que eles usam só conta na soma de todos os outros aplicativos. Os nomes deles ficam só no arquivo de configurações.
settings-not-recorded-add = Adicionar um aplicativo
settings-not-recorded-again = Gravar de novo
settings-not-recorded-choose = Os aplicativos dos últimos 30 dias
settings-not-recorded-reading = Lendo os aplicativos…
settings-not-recorded-nothing = Nenhum aplicativo foi gravado nos últimos 30 dias.
# { $app } is the name of the app.
ask-not-record = Parar de gravar { $app }?
ask-not-record-text = O que ele usou até agora passa para a soma de todos os outros aplicativos e não poderá mais ser mostrado separadamente, e o que o Tasklumen descobriu sobre ele é excluído. O nome dele fica só nas configurações.
ask-not-record-button = Parar de gravar
settings-copy = Salvar uma cópia
settings-copy-text = Um arquivo para uma planilha ou um programa. Ele só vai para onde você o salvar.
settings-copy-button = Salvar
settings-copy-saving = Salvando a cópia…
# { $file } is the name of the file, without its folder.
settings-copy-saved = Salvo como { $file }.
settings-copy-saved-table = Salvo como { $file }. Um nome terminado em .json salva tudo, para um programa.
settings-copy-empty = Nada foi gravado ainda.
# { $why } is what Windows said.
settings-copy-failed = A cópia não foi salva: { $why }
settings-delete = Excluir o histórico
settings-delete-text = Um histórico excluído não pode ser recuperado.
settings-delete-off = Enquanto estiver desativado, não há histórico.
settings-deleting = A exclusão ainda está terminando.
settings-deleted = Histórico excluído.
settings-last-hour = Última hora
settings-last-day = Último dia
settings-delete-all = Excluir tudo
settings-cancel = Cancelar

## The questions before history is deleted. "Cancel" comes first and has the focus, so Enter never deletes.

ask-delete-all = Excluir todo o histórico?
ask-delete-all-text = { $days ->
    [one] O histórico do último dia é removido deste PC. Ele não pode ser recuperado. Suas configurações ficam.
   *[other] O histórico dos últimos { $days } dias é removido deste PC. Ele não pode ser recuperado. Suas configurações ficam.
}
ask-delete-hour = Excluir o histórico da última hora?
ask-delete-day = Excluir o histórico das últimas 24 horas?
ask-delete-part-text = “Histórico de aplicativos” soma dias inteiros, por isso cada dia tocado por esse período é excluído por completo ali. Um histórico excluído não pode ser recuperado. Suas configurações ficam.
ask-delete-button = Excluir
ask-turn-off = Desativar o histórico?
ask-turn-off-text = { $days ->
    [one] O histórico do último dia é removido deste PC, e nada mais é guardado a partir de agora. Ele não pode ser recuperado.
   *[other] O histórico dos últimos { $days } dias é removido deste PC, e nada mais é guardado a partir de agora. Ele não pode ser recuperado.
}
ask-turn-off-button = Desativar

## Settings, the group Window, and what the title bar says while the numbers stand still.

settings-window = Janela
settings-speed = Velocidade de atualização
speed-high = Alta
speed-normal = Normal
speed-low = Baixa
speed-paused = Pausada
# One line each: otherwise the choices move away from the mouse.
settings-speed-high = Os números mudam duas vezes por segundo. Usa mais processador.
settings-speed-normal = Os números mudam a cada segundo.
settings-speed-low = Os números mudam a cada 4 segundos. F5 mede na hora.
settings-speed-paused = Os números ficam parados. F5 mede uma vez.
# { $time } is a time of day with seconds, such as 15:32:08.
speed-paused-at = Pausado às { $time }
speed-go-on = Continuar
early-paused = Resultado inicial. F5 mede de novo.

## "Record one minute": what the title bar says about it, and the line under the button on Now.

# The short ones stand in a narrow window.
minute-runs = Gravando: { $count } de 60 segundos
minute-runs-short = { $count } de 60 s
minute-ready = Gravado: { $count ->
    [one] { $count } segundo
   *[other] { $count } segundos
}
minute-ready-short = Gravado
minute-saving = Salvando a gravação…
minute-saving-short = Salvando…
minute-saved = Salvo como { $file }
minute-saved-short = Salvo
# { $why } is what Windows says.
minute-failed = A gravação não foi salva: { $why }
minute-failed-short = Não salva
minute-stop = Parar
minute-save = Salvar
minute-save-it = Salvar a gravação
minute-discard = Descartar a gravação
minute-close = Fechar
minute-note-runs = Gravando, { $count } de 60 segundos. Use o PC como quando ele parece lento e deixe esta janela aberta.
minute-note-ready = Ela só existe nesta janela até você salvá-la. No arquivo, seus aplicativos se chamam App-A, App-B e assim por diante.
minute-note-saved = Salvo como { $file }. Dê uma olhada antes de entregá-lo a alguém.

## Settings, the group Tray, and the question at the first close of the window (contracts.md 12.6).

settings-tray = Área de notificação
settings-start = Iniciar com o Windows
settings-start-text = Ao entrar, só o ícone aparece na área de notificação, sem janela.
settings-start-refused = O Windows não permitiu a alteração, então nada mudou.
settings-stay = Ficar na área de notificação ao fechar a janela
settings-stay-text = O ícone mostra o quanto o processador está ocupado e acende quando o Tasklumen encontra o que deixa o PC lento.
settings-stay-on = O ícone mostra o quanto o processador está ocupado e acende quando o Tasklumen encontra o que deixa o PC lento. Ctrl+Alt+Esc abre a janela.
settings-stay-taken = O ícone mostra o quanto o processador está ocupado e acende quando o Tasklumen encontra o que deixa o PC lento. Outro programa usa Ctrl+Alt+Esc, então só um clique no ícone abre a janela.
settings-widget = Widget flutuante
settings-widget-off = Uma janela pequena que fica na frente e diz o que deixa o PC lento.
settings-widget-on = Ele fica na frente. Arraste-o para onde quiser; um clique abre o Tasklumen.

# The group AI assistants. "tl mcp" is a command and stays as it is.
settings-assistants = Assistentes de IA
settings-assistants-now = Deixar os assistentes de IA consultarem o Tasklumen
settings-assistants-now-text = Um assistente que você conectar com “tl mcp” poderá ler os nomes dos seus aplicativos e o que eles usam. Ele não pode alterar nada. A maioria dos assistentes envia o que lê ao seu fabricante.
settings-assistants-history = Também o histórico
settings-assistants-history-text = O que deixou este PC lento antes e quais aplicativos usaram mais naquele momento.

# The group Task Manager: whether Ctrl+Shift+Esc opens Tasklumen. "Ctrl+Alt+Esc" stays as it is.
settings-task-manager = Gerenciador de Tarefas
settings-instead = Abrir o Tasklumen no lugar
settings-instead-off = Muitas vezes Ctrl+Alt+Esc basta, e não muda nada no Windows.
settings-instead-on = Ctrl+Shift+Esc e o menu da barra de tarefas abrem o Tasklumen em vez do Gerenciador de Tarefas do Windows.
settings-instead-other = Agora { $tool } abre em vez do Gerenciador de Tarefas do Windows.
settings-instead-removed = O Gerenciador de Tarefas do Windows volta a abrir, porque algo removeu a alteração. Programas de segurança costumam fazer isso. Ctrl+Alt+Esc não precisa de nenhuma alteração.
settings-instead-portable = Isto precisa da versão instalada.
settings-instead-running = O instalador está fazendo a alteração. O Windows pede um administrador primeiro.
settings-instead-unchanged = Nada foi alterado.
settings-instead-safe-mode = Nada foi alterado. O Windows está no modo de segurança.
settings-instead-unusual-path = Nada foi alterado. O caminho da pasta de programas tem caracteres que uma tarefa agendada do Windows não pode usar.
settings-instead-path-filter = Nada foi alterado. Outra ferramenta mudou a forma como o Windows inicia o Gerenciador de Tarefas dele.
settings-instead-policy = Nada foi alterado. Sua organização não permite que você abra um gerenciador de tarefas.
settings-instead-app-locker = Nada foi alterado. Este PC tem regras sobre quais programas podem ser executados. Elas podem bloquear o Tasklumen a qualquer momento, e aí nenhum gerenciador de tarefas abriria.
settings-instead-blocked = Nada foi alterado. O Tasklumen não pode iniciar no lugar do Gerenciador de Tarefas do Windows neste PC. Um programa de segurança ou uma regra da sua organização pode estar bloqueando.
settings-own = Gerenciador de Tarefas do Windows
settings-own-text = Abre o Gerenciador de Tarefas do Windows, também enquanto o Tasklumen abre no lugar dele.
settings-own-open = Abrir
instead-ask = Abrir o Tasklumen em vez do Gerenciador de Tarefas do Windows?
instead-ask-other = Agora { $tool } abre no lugar dele. O Tasklumen o substitui, e desativar isto traz { $tool } de volta, se ainda estiver lá.
instead-ask-shortcut = Ctrl+Alt+Esc abre o Tasklumen sem mudar nada no Windows, enquanto o Tasklumen ficar na área de notificação. Se isso bastar, pare aqui.
instead-ask-change = Se você ativar isto, o Windows inicia o Tasklumen em vez do próprio Gerenciador de Tarefas. Para isso, o instalador define um valor no Registro e adiciona duas tarefas agendadas, que trazem de volta o Gerenciador de Tarefas do Windows se o Tasklumen for danificado. O próprio Gerenciador de Tarefas do Windows não é alterado.
instead-ask-security = Alguns programas de segurança, como Kaspersky e Malwarebytes, alertam sobre esse valor ou o removem, porque malwares também o usam. Você pode desativá-lo aqui a qualquer momento. Sem o Tasklumen, remova o Tasklumen em Configurações > Aplicativos, ou digite isto em um terminal executado como administrador: { $command }
instead-ask-go = Ativar

# The group Updates: whether Tasklumen asks GitHub once a day for a new version (PRIVACY.md). "GitHub",
# "Scoop" and "scoop update tasklumen" stay as they are. { $version } is a number such as 0.2.0.
settings-updates = Atualizações
settings-updates-check = Procurar uma versão nova uma vez por dia
settings-updates-not-asked = O Tasklumen não pergunta nada até você ativar isto. Aí ele pergunta ao GitHub, que vê seu endereço IP, como em qualquer download.
settings-updates-off = O Tasklumen não pergunta nada. O instalador da página de versões instala uma versão mais nova.
settings-updates-on = O Tasklumen pergunta ao GitHub uma vez por dia, que vê seu endereço IP, como em qualquer download.
settings-updates-no-keys = Esta versão ainda não tem chaves para verificar uma versão nova, então não pergunta nada. O instalador da página de versões instala uma versão mais nova.
settings-updates-asking = Perguntando ao GitHub qual é a versão mais recente.
settings-updates-newest = Esta é a versão mais recente.
settings-updates-newer = A versão { $version } saiu. O instalador dela, na página de versões, a instala por cima desta.
settings-updates-scoop = A versão { $version } saiu. O Scoop atualiza esta cópia: scoop update tasklumen
settings-updates-unverified = As informações da atualização não puderam ser verificadas, então nada foi guardado.
settings-updates-unconfirmed = Não foi possível confirmar que esta é a versão mais recente.
settings-updates-unpublished = No momento, não há informações de atualização no GitHub. O Tasklumen pergunta de novo mais tarde.
settings-updates-unreachable = Não foi possível acessar o GitHub. O Tasklumen pergunta de novo mais tarde.
settings-updates-now = Procurar agora
settings-updates-here = A versão { $version } saiu, e esta cópia pode instalá-la.
# The row of a newer version that this copy installs. { $percent } is a whole number from 0 to 100.
settings-update = Versão { $version }
settings-update-ready = “Instalar” a baixa do GitHub, e o instalador a coloca no lugar após a aprovação do Windows. O Tasklumen fecha por um momento e abre de novo.
settings-update-ready-app = “Instalar” a baixa do GitHub e a coloca no lugar desta cópia. O Tasklumen fecha por um momento e abre de novo com a versão nova.
settings-update-downloading = Baixando: { $percent }% concluído.
settings-update-setup = O instalador está instalando. O Windows pede um administrador primeiro, e a janela do instalador mostra o resto.
settings-update-exchanging = Os arquivos novos estão ocupando o lugar dos antigos, e a versão nova está iniciando. A janela dela aparece no lugar desta.
settings-update-download-failed = O download não terminou, e nada foi alterado. “Instalar” tenta de novo.
settings-update-damaged = O download não correspondia à versão, nem na segunda vez, então foi excluído e nada foi alterado.
settings-update-no-setup = O instalador desta cópia está faltando ou não inicia. O instalador da página de versões repara o Tasklumen e instala a versão nova.
settings-update-not-installed = O instalador não a instalou, e nada foi alterado: a janela dele disse por quê, ou ninguém aprovou no Windows.
settings-update-not-exchanged = Os arquivos novos não puderam substituir os antigos, e nada foi alterado: a pasta pode ser somente leitura, o disco pode estar cheio ou um arquivo pode estar em uso. A página de versões também tem a versão nova.
settings-update-not-proven = A versão nova não mostrou os dados dela aqui a tempo, então os arquivos dela foram removidos e esta versão voltou. Nada mais foi alterado.
settings-update-install = Instalar
settings-update-cancel = Cancelar
settings-releases = Versões
settings-releases-text = Cada versão do Tasklumen com o instalador dela e o que mudou, no GitHub.
settings-releases-open = Abrir
settings-crashes = Relatórios de falhas
settings-crashes-send = Enviar um relatório depois de uma falha
settings-crashes-no-server = Esta versão ainda não tem um endereço para relatórios de falhas. Ela não grava, não pergunta e não envia nada.
settings-crashes-never-text = Nada é enviado. O que uma falha deixou neste PC é excluído na próxima inicialização.
settings-crashes-ask-text = Depois de uma falha, a próxima inicialização mostra o relatório inteiro e só o envia se você concordar.
settings-crashes-always-text = Depois de uma falha, a próxima inicialização envia o relatório sem perguntar: a versão do Tasklumen, a versão do Windows e o lugar no código.
settings-crashes-sending = Enviando o relatório…
settings-crashes-sent = O relatório foi enviado.
settings-crashes-not-sent = Não foi possível enviar o relatório. Ele fica neste PC até a próxima inicialização.
settings-crashes-refused = O servidor não aceitou o relatório, por isso ele foi excluído.
settings-crashes-never = Nunca
settings-crashes-ask = Perguntar sempre
settings-crashes-always = Sempre
crash-ask = O Tasklumen fechou inesperadamente. Enviar um relatório?
crash-ask-text = Este é o relatório inteiro. Ele vai para a Solvaris, que cria o Tasklumen, e não contém nomes dos seus aplicativos, dos seus arquivos ou de pessoas.
crash-ask-send = Enviar
crash-ask-delete = Não enviar
widget-off = Desativado
widget-small = Pequeno
widget-medium = Médio
widget-large = Grande
widget-hide = Ocultar o widget
ask-stay = Manter o Tasklumen na área de notificação?
ask-stay-text = O ícone dele mostra o quanto o processador está ocupado e acende quando o Tasklumen encontra o que deixa o PC lento. Um clique nele ou Ctrl+Alt+Esc abre esta janela de novo. Você pode mudar isso em Configurações.
ask-stay-text-taken = O ícone dele mostra o quanto o processador está ocupado e acende quando o Tasklumen encontra o que deixa o PC lento. Um clique nele abre esta janela de novo. Você pode mudar isso em Configurações.
ask-stay-button = Manter na área de notificação
ask-stay-quit = Sair

## The menu of the icon in the tray, and what it says when no window opens.

tray-open = Abrir o Tasklumen
tray-windows = Abrir o Gerenciador de Tarefas do Windows
tray-give-up-admin = Abrir mão do acesso de administrador
tray-quit = Sair
tray-no-window = A janela não pôde ser aberta. O Gerenciador de Tarefas do Windows abre no lugar.

## App history (system-pages.md 2.1): what each app used over whole days. "Approximate" is part of the label, because the time is added up from samples.

history-today = Hoje
history-clear = Limpar o histórico
history-name = Nome
history-apps = { $count ->
    [one] { $count } aplicativo
   *[other] { $count } aplicativos
}
history-cpu = Tempo de processador, aproximado
history-io = Lido e gravado
history-net = Rede
history-more = { $count ->
    [0] Outros aplicativos e partes do Windows
    [one] Mais { $count } aplicativo ou parte do Windows
   *[other] Mais { $count } aplicativos e partes do Windows
}
history-no-net = Não é possível ler o uso da rede. Isso precisa do serviço do Tasklumen, que não estava em execução enquanto este aplicativo era usado.
history-net-part = O uso da rede só foi medido enquanto o serviço do Tasklumen estava em execução.
history-nothing = { $days ->
    [1] Nada foi gravado hoje ainda.
   *[other] Nada foi gravado nos últimos { $days } dias ainda.
}
history-off = Enquanto estiver desativado, não há histórico. Ele pode ser ativado em Configurações.
history-since = Gravado neste PC desde { $day } de { $month ->
    [1] janeiro
    [2] fevereiro
    [3] março
    [4] abril
    [5] maio
    [6] junho
    [7] julho
    [8] agosto
    [9] setembro
    [10] outubro
    [11] novembro
   *[12] dezembro
}. Nada se sabe de antes disso.

## Look back (system-surfaces.md 2.2). <b>...</b> is the number that the title stresses.

look-title-hour = { $count ->
    [0] Nada deixou seu PC lento na última hora.
    [one] Algo deixou seu PC lento <b>uma vez</b> na última hora.
   *[other] Algo deixou seu PC lento <b>{ $count } vezes</b> na última hora.
}
look-title-day = { $count ->
    [0] Nada deixou seu PC lento nas últimas 24 horas.
    [one] Algo deixou seu PC lento <b>uma vez</b> nas últimas 24 horas.
   *[other] Algo deixou seu PC lento <b>{ $count } vezes</b> nas últimas 24 horas.
}
look-title-week = { $count ->
    [0] Nada deixou seu PC lento nos últimos 7 dias.
    [one] Algo deixou seu PC lento <b>uma vez</b> nos últimos 7 dias.
   *[other] Algo deixou seu PC lento <b>{ $count } vezes</b> nos últimos 7 dias.
}
look-title-month = { $count ->
    [0] Nada deixou seu PC lento nos últimos 30 dias.
    [one] Algo deixou seu PC lento <b>uma vez</b> nos últimos 30 dias.
   *[other] Algo deixou seu PC lento <b>{ $count } vezes</b> nos últimos 30 dias.
}
look-off = Olhar para trás precisa do histórico.
look-open-settings = Abrir Configurações
look-back = Voltar
look-yesterday = Ontem
look-at-yesterday = Ontem às { $time }
look-date = { $day } de { $month ->
    [1] janeiro
    [2] fevereiro
    [3] março
    [4] abril
    [5] maio
    [6] junho
    [7] julho
    [8] agosto
    [9] setembro
    [10] outubro
    [11] novembro
   *[12] dezembro
}
look-seconds = { $seconds } s
look-minutes = { $minutes } min
look-hours = { $minutes ->
    [0] { $hours } h
   *[other] { $hours } h { $minutes } min
}
look-gap-times = De { $from } a { $to }
look-gap-off = O PC estava desligado
look-gap-asleep = O PC estava em suspensão
look-gap-paused = O histórico estava pausado
look-gap-not-running = O Tasklumen não estava em execução
look-gap-unknown = Nada foi medido aqui
look-said = O que o Tasklumen disse às { $time }
look-when = De { $from } a { $to }, { $length }.
look-show-app = Mostrar { $app } em Processos
look-app-gone = { $app } não está em execução agora.
look-open = Olhar para trás
look-range-off = O histórico não é mantido por tanto tempo.
look-list = O que deixou o PC lento
look-row = { $time }, { $title }, { $length }
look-row-day = { $day }, { $time }, { $title }, { $length }
look-picture = { $range }. { $times }. { $count ->
    [0] Nada ficou acima da linha.
    [one] Uma vez acima da linha.
   *[other] { $count } vezes acima da linha.
}
look-picture-gap = { $times }, { $words }.
look-picture-at = { $day } { $time }
look-picture-waiting = { $range }. { $times }.

## The command line: `tl history` and `tl ps`.

past-processor = Usou mais processador, em média
past-memory = Usou mais memória, em média
past-nothing = Nada foi gravado neste período.
past-since = Gravado desde: { $day } { $time }
past-until = Gravado até: { $day } { $time }
ps-more = { $count ->
    [one] Há mais 1. Adicione --all para vê-lo.
   *[other] Há mais { $count }. Adicione --all para vê-los.
}

## Themes, in Settings. The names of the six further themes are names and are not translated.

theme-title = Tema
theme-windows = Igual ao Windows
theme-light = Claro
theme-dark = Escuro
theme-accent = Usar a cor de destaque do Windows
theme-contrast = Um tema de contraste do Windows está ativado. Ele é usado no lugar desta escolha.
theme-replaced = { $count ->
    [one] { $count } cor foi substituída porque era difícil de ler: { $names }
   *[other] { $count } cores foram substituídas porque eram difíceis de ler: { $names }
}
theme-refused = Este arquivo não é um tema do Tasklumen.

## For the screen reader only

a11y-head = { $head }. { $text }
a11y-percent = { $value } por cento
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
a11y-column-lit = { $app }, { $value }, citado na frase
a11y-row-lit = { $name }, citado na frase
a11y-show-in = { $words }, mostrar em { $page }
a11y-others = Todos os outros juntos, { $value }
a11y-free = Livre, { $value }
a11y-reading = { $resource }, { $value }
a11y-reading-of = { $resource }, { $pct }, { $value } de { $total }
a11y-reading-over = { $resource }, { $value }, acima da marca de { $limit }
a11y-series = { $title }. Agora { $now }, mínimo { $low }, máximo { $high }.
a11y-series-limit = { $title }. Agora { $now }, mínimo { $low }, máximo { $high }. A marca está em { $limit }.
a11y-series-none = { $title }. Nenhuma medição neste período.
a11y-no-reading = sem medição
a11y-hour = A última hora. { $count ->
    [0] Nenhum minuto ficou acima da linha.
    [one] { $count } minuto ficou acima da linha.
   *[other] { $count } minutos ficaram acima da linha.
}
a11y-tile = { $app }, { $value } de { $total }
a11y-missing = { $reading }: não é possível ler, { $why }
a11y-by-app = { $resource } por aplicativo
a11y-devices = Dispositivos
a11y-device-lit = { $reading }, informado na página “{ $page }”
a11y-adapter = { $name }, recebido { $down }, enviado { $up }
a11y-range = Período mostrado
a11y-core = Núcleo { $core }, agora { $now }, máximo { $high }
a11y-core-two = Núcleo { $core }, primeiro thread agora { $now }, máximo { $high }, segundo thread agora { $other }, máximo { $other-high }
a11y-thread = Thread { $core }, agora { $now }, máximo { $high }
a11y-sorted-a = Ordenado por { $column }, de A a Z
a11y-sorted = Ordenado por { $column }, do maior para o menor
a11y-sorted-up = Ordenado por { $column }, do menor para o maior

## The names of groups that are parts of Windows
title-shared-host = Host de serviço ({ $count } serviços)
title-nothing-to-see = (nome sem caracteres visíveis)
title-virtual-machines = Máquinas virtuais

## The command palette (system-pages.md 2.7). { $app } is the name of an app.
palette-field = Aplicativo, página, comando, arquivo ou porta
palette-esc = Esc
palette-find = Localizar
palette-apps = Aplicativos e processos
palette-commands = Comandos
palette-pages = Páginas
palette-history = Histórico
palette-numbers = Números
palette-services = Serviços
palette-last = Usado por último
palette-find-path = Qual aplicativo usa este arquivo ou pasta?
palette-find-port = Qual aplicativo usa a porta { $port }?
palette-ask-close = Pedir para { $app } fechar
palette-end = Finalizar { $app }…
palette-file = Abrir o local do arquivo de { $app }
palette-ended = Finalizado
palette-pause-hour = Pausar o histórico por uma hora
palette-pause-tomorrow = Pausar o histórico até amanhã
palette-save-copy = Salvar uma cópia do histórico
palette-measure = Medir agora
palette-pause = Pausar os números
palette-go-on = Deixar os números continuarem
# { $text } is what was typed.
palette-nothing = Nada se chama “{ $text }”.
palette-what = Digite o nome de um aplicativo, uma página, um comando ou um serviço, o caminho de um arquivo ou um número de porta.

## Find (system-pages.md 2.6): which app uses a file, a folder or a port. <b>...</b> is what the title stresses.
nav-find = Descobrir quem usa um arquivo, uma pasta ou uma porta
find-open = Localizar um arquivo ou porta
find-back = Voltar para Processos
find-title = Qual aplicativo usa isto?
find-field = Um arquivo, uma pasta ou um número de porta
find-choose-file = Escolher arquivo
find-choose-folder = Escolher pasta
find-wrong = Isto não é um caminho nem um número de porta.
find-hint-file = Um arquivo ou uma pasta
find-hint-file-what = Por que um arquivo não pode ser excluído, movido ou renomeado. Você também pode arrastá-lo para cá.
find-hint-port = Um número de porta
find-hint-port-what = Qual aplicativo responde neste PC, por exemplo 5173.
find-not-kept = O Tasklumen não guarda o que você procura.
find-looking = Procurando aplicativos que usam isto…
find-looking-file = Procurando aplicativos que usam este arquivo…
find-looking-folder = Procurando aplicativos que usam esta pasta…
find-looking-port = Procurando o aplicativo que usa a porta { $port }…
find-stop = Parar de procurar
find-seconds = Leva no máximo 3 segundos.
find-file = { $app } está com este arquivo aberto.
find-file-many = { $count ->
    [one] <b>{ $count } aplicativo</b> está com este arquivo aberto.
   *[other] <b>{ $count } aplicativos</b> estão com este arquivo aberto.
}
find-folder = { $app } usa algo desta pasta.
find-folder-many = { $count ->
    [one] <b>{ $count } aplicativo</b> usa algo desta pasta.
   *[other] <b>{ $count } aplicativos</b> usam algo desta pasta.
}
find-port = { $app } usa a porta { $port }.
find-port-many = { $count ->
    [one] <b>{ $count } aplicativo</b> usa a porta { $port }.
   *[other] <b>{ $count } aplicativos</b> usam a porta { $port }.
}
find-nobody-file = <b>Nenhum aplicativo</b> está com este arquivo aberto.
find-nobody-folder = <b>Nenhum aplicativo</b> usa esta pasta.
# Some processes could not be checked, so nothing is said about all apps.
find-nobody-partial = <b>Nenhum aplicativo</b> encontrado.
find-nobody-port = <b>Nenhum aplicativo</b> usa a porta { $port }.
find-nobody-port-why = Esta página continua procurando, então um aplicativo que começar a usá-la aparecerá aqui.
find-port-left = Um aplicativo fechou uma conexão nela. O Windows mantém a porta reservada por alguns minutos depois.
find-permissions-file = Se o Windows ainda não deixar excluí-lo ou movê-lo, as permissões do arquivo podem ser a causa.
find-permissions-folder = Se o Windows ainda não deixar excluí-la ou movê-la, as permissões da pasta podem ser a causa.
find-partial = A lista pode não estar completa.
find-partial-file = Alguns processos pertencem ao Windows ou a outro usuário e não puderam ser verificados.
find-partial-folder = Alguns processos pertencem ao Windows ou a outro usuário e não puderam ser verificados, e uma pasta grande pode levar mais de 3 segundos.
find-partial-stopped = A busca parou antes de terminar.
find-only-this-pc = Só os aplicativos deste PC aparecem, não os do outro computador.
find-likely-means = “Provável” significa que o Windows associa o arquivo a este aplicativo, mas o aplicativo não confirmou que precisa dele.
find-again = Verificar de novo
find-location = Abrir local do arquivo
find-location-failed = Não foi possível mostrar este local.
find-nothing-there = Não há nada neste caminho.
find-nothing-there-why = Pode ter sido movido, renomeado ou excluído.
find-denied = O Windows não deixa o Tasklumen olhar.
find-denied-why = Pode pertencer ao Windows ou a outro usuário.
find-failed = O Tasklumen não conseguiu olhar.
find-failed-why = O Windows informou o erro { $code }.
find-ports-failed = Não foi possível ler as portas.
find-server = Este caminho leva a outro computador, <b>{ $server }</b>.
find-server-why = Para olhar lá, o Windows entra em { $server } com o seu nome. Um servidor em que você não confia poderia se aproveitar disso.
find-server-not-yet = O Tasklumen não entrou em contato com ele. Além disso, ele só vê os aplicativos deste PC, não os de { $server }.
find-server-no = Não olhar
find-server-yes = Olhar em { $server }
find-app = Aplicativo
find-uses = Usa
find-sure = Certeza
find-protocol = Protocolo
find-here = Neste PC
find-there = Outro lado
find-certain = Certo
find-likely = Provável
find-folder-itself = A própria pasta
# { $file } is the first one, { $count } how many more there are.
find-uses-more = { $file } e mais { $count }
find-more = e mais { $count }
find-rows-more = { $count ->
    [one] Mais { $count } conexão não é exibida.
   *[other] Mais { $count } conexões não são exibidas.
}
find-so-far = { $count } até agora
find-entries = { $count ->
    [one] { $count } entrada
   *[other] { $count } entradas
}
find-state-waiting = Aguardando conexões
find-state-connected = Conectado
find-state-connecting = Conectando
find-state-closing = Fechando
# UDP, which has no connections.
find-state-open = Aberto
find-no-app = Não é possível ler o aplicativo. Ele terminou antes que o Tasklumen pudesse perguntar, ou acabou de iniciar.
find-no-other-side = Ainda não há outro lado. O aplicativo aguarda uma conexão.
find-no-other-side-udp = O UDP funciona sem um outro lado fixo.

## The question of the app while setup removes Tasklumen.

uninstall-ask = Excluir também suas configurações e o histórico?
uninstall-text = Eles estão em { $folder }. Um histórico excluído não pode ser recuperado. O que você mantiver estará lá de novo na próxima vez que instalar o Tasklumen.
# A copy for one user removes itself: Windows' own buttons Sim, Não and Cancelar answer it.
uninstall-own-ask = Remover o Tasklumen deste PC?
uninstall-own-data = Suas configurações e o histórico estão em { $folder }. “Sim” também os exclui, e um histórico excluído não pode ser recuperado. “Não” os mantém para a próxima vez que você instalar o Tasklumen. “Cancelar” não muda nada.
uninstall-own-running = O Tasklumen não fechou, então nada foi removido. Abrir o Gerenciador de Tarefas do Windows para finalizá-lo?
uninstall-own-in-use = Há programas usando estes arquivos do Tasklumen: { $files }. Nada mais foi removido. Feche esses programas e remova o Tasklumen de novo.
uninstall-own-program = O Tasklumen foi removido, mas a pasta dele não pôde ser excluída: { $folder }. Você mesmo pode excluí-la.

## The page Now at the first start.

first-title = Vale saber
first-history = { $days ->
    [one] O histórico fica guardado neste PC por { $days } dia
   *[other] O histórico fica guardado neste PC por { $days } dias
}
first-history-text = Nomes de aplicativos e o que eles usaram. Nada é enviado.
first-off = Desativar
first-settings = Todas as configurações
