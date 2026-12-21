### Tasklumen in Portuguese (Brazil): the sentences, buttons and reasons. The same names, marks and values as en-verdicts.ftl.
### The words of Windows in Brazilian Portuguese: memória, disco, unidade, Gerenciador de Tarefas, Segurança do Windows.
### Form of address: "você". A button is an infinitive: "Mostrar desempenho", "Finalizar tarefa".
### Numbers arrive with a decimal comma.

verdict-checking = Verificando o que o seu PC está fazendo…
verdict-calm = Seu PC está funcionando normalmente.<br/>Nada do que medimos o está deixando lento.
verdict-calm-with-note = Seu PC está funcionando normalmente.<br/>Vale saber:
verdict-unsure-normal = Não sabemos o que parece lento. Processador, memória e disco parecem normais.
verdict-unsure-busy = Seu PC está ocupado, mas nenhuma causa se destaca.
verdict-unsure-missing = { $count ->
    [one] Não temos certeza: falta { $count } medição agora.
   *[other] Não temos certeza: faltam { $count } medições agora.
}
verdict-unsure-back = Ainda não temos certeza: algumas medições estavam faltando há pouco.

mem-low-named = Seu PC está com pouca <res>memória</res>: { $free } livres de { $total }.<br/><lit>{ $app }</lit> usa mais, { $size }.
mem-low-growing = Seu PC está com pouca <res>memória</res>.<br/><lit>{ $app }</lit> passou de { $from } para { $to }.
mem-low = Seu PC está com pouca <lit>memória</lit>: { $free } livres de { $total }.
mem-commit = A <lit>memória</lit> do seu PC está quase esgotada, incluindo o espaço em disco usado como memória extra.
mem-commit-event = A <lit>memória</lit> do seu PC estava quase esgotada nos últimos minutos.
mem-growing-minutes = { $minutes ->
    [one] <lit>{ $app }</lit> usa cada vez mais <res>memória</res>: de { $from } para { $to } em { $minutes } minuto.
   *[other] <lit>{ $app }</lit> usa cada vez mais <res>memória</res>: de { $from } para { $to } em { $minutes } minutos.
}
mem-growing-hours = { $hours ->
    [one] <lit>{ $app }</lit> usa cada vez mais <res>memória</res>: de { $from } para { $to } em { $hours } hora.
   *[other] <lit>{ $app }</lit> usa cada vez mais <res>memória</res>: de { $from } para { $to } em { $hours } horas.
}

cpu-named = O <res>processador</res> está { $pct } ocupado.<br/><lit>{ $app }</lit> usa { $share } dele.
cpu-foreground = <lit>{ $app }</lit> está trabalhando muito: usa { $share } do <res>processador</res>.
cpu-many = { $count ->
    [one] <lit>O processador</lit> está { $pct } ocupado. { $count } aplicativo faz a maior parte do trabalho.
   *[other] <lit>O processador</lit> está { $pct } ocupado. { $count } aplicativos dividem a maior parte do trabalho.
}
cpu-busy = <lit>O processador</lit> está { $pct } ocupado.
cpu-driver = <lit>O processador</lit> está ocupado com sinais do hardware. Um dispositivo ou o driver dele pode precisar de atenção.

disk-busy-named = O <res>disco</res> está no limite.<br/><lit>{ $app }</lit> lê e grava mais, { $speed }.
disk-busy-likely = <lit>O disco</lit> está no limite.<br/>{ $app } parece ler e gravar mais.
disk-busy = <lit>O disco</lit> está no limite, então aplicativos e arquivos demoram mais para abrir.
disk-slow = <lit>Um disco</lit> está respondendo muito devagar: cada solicitação leva { $latency }.
disk-silent = <lit>Um disco</lit> não está respondendo. Os aplicativos que precisam dele têm que esperar.

throttle-heat = <lit>Seu PC</lit> está quente e reduziu a velocidade para { $pct } do normal.
throttle-power = O PC está mantendo o <lit>processador</lit> em { $pct } da velocidade normal.
throttle-saver = <lit>Seu PC</lit> está economizando energia, por isso está mais lento.

update-installing = O <lit>Windows</lit> está instalando atualizações.<br/>Ele usa { $pct } do <res>processador</res>.
update-installing-disk = O <lit>Windows</lit> está instalando atualizações.<br/>Ele faz { $pct } da <res>leitura e gravação</res>.
update-maintenance = O <lit>Windows</lit> está fazendo a manutenção das atualizações.<br/>Ele usa { $pct } do <res>processador</res>.
update-maintenance-disk = O <lit>Windows</lit> está fazendo a manutenção das atualizações.<br/>Ele faz { $pct } da <res>leitura e gravação</res>.
update-running = O <lit>Windows</lit> está instalando atualizações.

av-scan = A <lit>Segurança do Windows</lit> está verificando seus arquivos.<br/>Ela usa { $pct } do <res>processador</res>.
av-scan-disk = A <lit>Segurança do Windows</lit> está verificando seus arquivos.<br/>Ela faz { $pct } da <res>leitura e gravação</res>.
av-scan-plain = A <lit>Segurança do Windows</lit> está verificando seus arquivos.
av-busy = A <lit>Segurança do Windows</lit> usa { $pct } do <res>processador</res>.

gpu-busy = A <res>placa de vídeo</res> está { $pct } ocupada.<br/><lit>{ $app }</lit> usa mais.
gpu-busy-generic = <lit>A placa de vídeo</lit> está { $pct } ocupada.
gpu-memory = <lit>A memória de vídeo</lit> está quase cheia: { $size } de { $total }.

startup-busy = { $count ->
    [one] <lit>Seu PC</lit> ainda está iniciando. { $count } aplicativo está abrindo.
   *[other] <lit>Seu PC</lit> ainda está iniciando. { $count } aplicativos estão abrindo.
}

space-critical = <lit>A unidade { $drive }</lit> está cheia: restam apenas { $free } livres. O Windows pode não funcionar direito.

net-full = <lit>Sua conexão de rede</lit> está no limite, então páginas e downloads podem ficar lentos.
net-full-named = Sua <res>conexão de rede</res> está no limite.<br/><lit>{ $app }</lit> usa mais, { $speed }.
net-loss = <lit>Sua rede</lit> não está confiável: { $pct } dos dados precisaram ser reenviados.
net-offline = <lit>Seu PC</lit> não está conectado à internet.

hung-named = <lit>{ $app }</lit> não está respondendo.
hung-many = { $count ->
    [one] <lit>{ $count } aplicativo</lit> não está respondendo.
   *[other] <lit>{ $count } aplicativos</lit> não estão respondendo.
}

## Only ever an "also" line. No subject, so no <lit>.

cpu-one-core = { $app } mantém uma parte do <res>processador</res> no limite. Talvez não consiga ir mais rápido.
disk-busy-other = <res>A unidade { $drive }</res> está no limite.
gpu-own = { $app } usa toda a <res>placa de vídeo</res>. Isso é normal em jogos e edição de vídeo.
space-low = <res>A unidade { $drive }</res> está quase cheia: { $free } livres de { $total }.
update-restart = O Windows precisa reiniciar para terminar de instalar as atualizações.

## The reason (proof.md 3). Never with the name of the app, because the sentence has it.

why-easing = Está um pouco melhor do que antes. Esta mensagem some quando continuar claramente melhor.
why-mem-paging = { $count ->
    [one] O Windows precisa ler do disco em vez da memória { $count } vez por segundo. Neste PC, a memória está baixa quando restam { $limit } ou menos.
   *[other] O Windows precisa ler do disco em vez da memória { $count } vezes por segundo. Neste PC, a memória está baixa quando restam { $limit } ou menos.
}
why-mem-limit = Neste PC, a memória está baixa quando restam { $limit } ou menos. Os aplicativos podem responder devagar.
why-mem-low-growing = { $free } livres de { $total }. Neste PC, a memória está baixa quando restam { $limit } ou menos.
why-mem-commit = { $size } de { $total } estão em uso, incluindo a memória extra no disco. Se acabar, os aplicativos podem não abrir ou fechar sem aviso.
why-mem-commit-event = O Windows informou isso. Um aplicativo pode ter fechado sozinho.
why-mem-growing-service = A memória dele cresceu sem parar, e quase nada foi devolvido. Reiniciar o PC libera essa memória.
why-mem-growing = A memória dele cresceu sem parar, e quase nada foi devolvido. Em alguns trabalhos, isso é normal.
why-cpu-foreground = Você está usando este aplicativo, então isso pode ser normal. Outros aplicativos podem ter que esperar.
why-cpu-most = Isso é mais do que todos os outros aplicativos juntos. Outros aplicativos podem ter que esperar.
why-cpu-busy = Com o processador tão ocupado, tudo pode responder devagar.
why-app-unknown = Por enquanto, não conseguimos ver qual aplicativo usa mais.
why-cpu-driver-one = Uma parte do processador passa { $pct } do tempo com sinais dos dispositivos. Normalmente são só alguns por cento.
why-cpu-driver = Os sinais dos dispositivos ocupam { $pct } do tempo do processador. Normalmente são só alguns por cento.
why-disk-silent = { $count ->
    [one] O disco está ocupado há { $count } segundo sem concluir nenhuma solicitação. Se isso acontecer com frequência, copie seus arquivos importantes para outro disco.
   *[other] O disco está ocupado há { $count } segundos sem concluir nenhuma solicitação. Se isso acontecer com frequência, copie seus arquivos importantes para outro disco.
}
why-disk-wait = Cada solicitação ao disco leva { $latency }. Para este disco, menos de { $limit } é normal.
why-disk-likely = Cada solicitação ao disco leva { $latency }, quando menos de { $limit } é normal. O Tasklumen só consegue adivinhar qual aplicativo é.
why-disk-slow = Para o disco { $drive }, menos de { $limit } é normal. Se isso acontecer com frequência, copie seus arquivos importantes para outro disco.
why-disk-slow-plain = Para este disco, menos de { $limit } é normal. Se isso acontecer com frequência, copie seus arquivos importantes para outro disco.
why-throttle-heat = O processador fica mais lento até esfriar. Enquanto isso, todos os aplicativos ficam mais lentos.
why-throttle-power-battery = O PC está na bateria, e muitos notebooks ficam mais lentos assim. Ligar o carregador pode ajudar.
why-throttle-power = Pode ser calor, um carregador fraco, as configurações de energia ou um limite do fabricante do PC.
why-throttle-power-desktop = Pode ser calor, as configurações de energia ou um limite do fabricante do PC.
why-throttle-saver = O Windows está configurado para economizar energia. A bateria está em { $pct }.
why-throttle-saver-on = O Windows está configurado para economizar energia. Você pode mudar isso a qualquer momento.
why-update-long = Está demorando mais do que o normal. Reiniciar o PC pode ajudar.
why-update = As atualizações ocupam o PC por um tempo e depois terminam sozinhas. Você pode continuar trabalhando.
why-av-scan = Uma verificação ocupa o PC por um tempo e depois termina sozinha. Você pode continuar trabalhando.
why-av-busy = A Segurança do Windows verifica cada arquivo que os aplicativos abrem ou alteram, então copiar ou descompactar muitos arquivos a mantém ocupada.
why-gpu-shared = Nenhum aplicativo usa a maior parte dela.
why-gpu-busy-one = Enquanto isso, vídeos e janelas nesta placa podem travar. Seu PC tem outra placa.
why-gpu-busy = Enquanto isso, vídeos e outros aplicativos podem travar.
why-gpu-memory = Se acabar, jogos e vídeos podem travar.
why-startup = Isso costuma melhorar depois de alguns minutos.
why-space = O Windows precisa de espaço livre aqui para atualizações e para os próprios arquivos.
why-space-memory = O Windows usa o espaço livre aqui como memória extra.
why-net-full-service = A conexão está transferindo { $speed } de { $limit }. Qual aplicativo a usa, só o serviço do Tasklumen consegue mostrar.
why-net-full = A conexão está transferindo { $speed } de { $limit }.
why-net-loss = Causas comuns são um sinal de Wi-Fi fraco, um cabo solto ou um roteador sobrecarregado.
why-net-offline = Verifique o cabo ou a conexão Wi-Fi. Os aplicativos que não precisam da internet continuam funcionando.
why-hung-seconds = { $count ->
    [one] A janela dele não responde há { $count } segundo. O aplicativo ainda pode terminar o trabalho.
   *[other] A janela dele não responde há { $count } segundos. O aplicativo ainda pode terminar o trabalho.
}
why-hung-minutes = { $minutes ->
    [one] A janela dele não responde há { $minutes } minuto. O aplicativo ainda pode terminar o trabalho.
   *[other] A janela dele não responde há { $minutes } minutos. O aplicativo ainda pode terminar o trabalho.
}
why-hung-hours = { $hours ->
    [one] A janela dele não responde há { $hours } hora.
   *[other] A janela dele não responde há { $hours } horas.
}
why-hung-many = Eles ainda podem terminar o trabalho.
why-unsure-over = Processador, memória e disco voltaram a parecer normais.
why-unsure-cpu-one = Nos últimos 20 segundos, o processador esteve { $pct } ocupado, mais da metade por um só aplicativo. Outros aplicativos podem responder um pouco mais devagar.
why-unsure-cpu = Nos últimos 20 segundos, o processador esteve em média { $pct } ocupado. Os aplicativos podem responder um pouco mais devagar.
why-unsure-disk = Nos últimos 20 segundos, o disco esteve ocupado { $pct } do tempo, e cada solicitação levou { $latency }. Abrir e salvar arquivos pode demorar mais.
why-unsure-mem = Nos últimos 20 segundos, { $free } de memória estavam livres de { $total }. Trocar de aplicativo pode demorar mais.
why-unsure-missing = Falta: { $names }.
why-unsure-back = Todas as medições voltaram. Leva mais alguns segundos.
why-unsure-speed = Mas o PC está mantendo o processador em { $pct } da velocidade normal. Você pode estar sentindo isso.
why-unsure-low = Mas o processador está { $pct } ocupado, em parte com trabalho que dá passagem aos outros aplicativos. Você pode estar sentindo isso.
why-unsure-also = A linha abaixo pode ter relação. Se não tiver, grave um minuto enquanto estiver lento.
why-unsure-normal = Se puder, grave um minuto enquanto estiver lento. Quem ajudar você verá no arquivo o que aconteceu.

## The names of missing readings, for $names and for the full list.

list-join = { $first }, { $second }
reading-processor = processador
reading-memory = memória
reading-disk = disco
reading-network = rede
reading-graphics = placa de vídeo
reading-hung = aplicativos que não respondem
reading-services = serviços do Windows
reading-events = eventos do Windows
reading-power = limites de energia e velocidade

## How sure (proof.md 4): how certain Tasklumen is of its answer. Nothing about security.

sure-high-seconds = { $count ->
    [one] Muito seguro, medido por { $count } segundo.
   *[other] Muito seguro, medido por { $count } segundos.
}
sure-medium-seconds = { $count ->
    [one] Razoavelmente seguro, medido por { $count } segundo.
   *[other] Razoavelmente seguro, medido por { $count } segundos.
}
sure-high-minutes = { $count ->
    [one] Muito seguro, medido por { $count } minuto.
   *[other] Muito seguro, medido por { $count } minutos.
}
sure-medium-minutes = { $count ->
    [one] Razoavelmente seguro, medido por { $count } minuto.
   *[other] Razoavelmente seguro, medido por { $count } minutos.
}
sure-high-hours = { $count ->
    [one] Muito seguro, medido por { $count } hora.
   *[other] Muito seguro, medido por { $count } horas.
}
sure-medium-hours = { $count ->
    [one] Razoavelmente seguro, medido por { $count } hora.
   *[other] Razoavelmente seguro, medido por { $count } horas.
}
sure-high-reported = Muito seguro, informado pelo Windows.
sure-medium-reported = Razoavelmente seguro, informado pelo Windows.
sure-early = { $needed ->
    [one] Resultado inicial, ainda medindo: { $count } de { $needed } segundo.
   *[other] Resultado inicial, ainda medindo: { $count } de { $needed } segundos.
}
sure-early-once = { $count ->
    [one] Resultado inicial, medido só por { $count } segundo.
   *[other] Resultado inicial, medido só por { $count } segundos.
}
label-early = Resultado inicial, ainda medindo
label-ended = Isso foi agora há pouco, medindo de novo
measured-seconds = { $count ->
    [one] Medido por { $count } segundo.
   *[other] Medido por { $count } segundos.
}
measured-minutes = { $count ->
    [one] Medido por { $count } minuto.
   *[other] Medido por { $count } minutos.
}
measured-hours = { $count ->
    [one] Medido por { $count } hora.
   *[other] Medido por { $count } horas.
}
checking-progress = { $needed ->
    [one] { $count } de { $needed } segundo
   *[other] { $count } de { $needed } segundos
}

## The note under the button (proof.md 5), and labels of buttons and links.

note-close-memory = Libera cerca de { $size }. Salve seu trabalho no aplicativo antes: nem todos perguntam.
note-close-processor = Libera cerca de { $share } do processador. Salve seu trabalho no aplicativo antes: nem todos perguntam.
note-close = Salve seu trabalho no aplicativo antes: nem todos perguntam.
note-reopen = Salve seu trabalho no aplicativo antes: nem todos perguntam. Ao reabrir, ele costuma usar menos memória.
note-hung-explorer = É melhor esperar um pouco. Se você fechá-lo, a barra de tarefas e a área de trabalho também fecham.
note-hung = Você pode fechá-lo lá. O trabalho não salvo é perdido.
note-hung-many = Você pode fechá-los lá. O trabalho não salvo é perdido.
note-processes = Mostra todos os aplicativos, os mais ocupados primeiro.
note-processes-plain = Mostra todos os aplicativos e o que eles usam.
note-startup = Lá você escolhe quais aplicativos iniciam quando você entra.
note-settings-update = Lá você pode pausar as atualizações.
note-settings-maintenance = Lá você vê as atualizações instaladas.
note-settings-scan = Lá você vê as verificações da Segurança do Windows.
note-settings-security = Lá você vê o que a Segurança do Windows está fazendo.
note-settings-saver = Lá você pode desativar a economia de energia.
note-settings-storage = Lá o Windows mostra o que ocupa espaço.
note-settings-network = Lá você pode verificar a conexão.
note-cooling = Mostra alguns passos simples que podem ajudar.
note-record = Nada é enviado. A gravação só fica guardada se você a salvar.
action-ask-close = Pedir para { $app } fechar
action-show-app = Mostrar este aplicativo
action-about-service = Sobre o serviço
action-show-memory = Mostrar o que usa a memória
action-show-processes = Mostrar aplicativos por uso
action-show-details = Mostrar detalhes do processo
action-show-performance = Mostrar desempenho
action-show-startup = Mostrar aplicativos de inicialização
action-open-settings = Abrir as Configurações do Windows
action-open-security = Abrir a Segurança do Windows
action-cooling-help = Mostrar dicas de resfriamento
action-record = Gravar um minuto neste PC
action-feels-slow = Ainda parece lento
nav-look-back = Olhar para trás

## The picture (proof.md 6).

title-windows-update = Windows Update
title-windows-security = Segurança do Windows
chart-disk = O disco no último minuto
now-in-all = no total
now-no-app = usado por nenhum aplicativo
now-ago-minutes = { $minutes ->
    [one] há { $minutes } min
   *[other] há { $minutes } min
}
now-ago-hours = { $hours ->
    [one] há { $hours } h
   *[other] há { $hours } h
}

## The last hour on the calm page (proof.md 7).

now-hour-line = Acima desta linha, um PC pode parecer lento
now-hour-gap-before = Nada gravado
now-hour-gap = O Tasklumen não estava em execução
now-hour-gap-inside = Nada foi medido aqui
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
short-with-app-likely = { $what }, provavelmente { $app }
short-memory = Pouca memória
short-commit = Memória quase esgotada
short-growing = Memória crescendo
short-processor = Processador ocupado
short-driver = Processador ocupado com dispositivos
short-one-core = Parte do processador no limite
short-disk = Disco ocupado
short-drive-busy = Unidade { $drive } ocupada
short-disk-slow = Disco lento
short-heat = Mais lento pelo calor
short-power = Mais lento por limite de energia
short-saver = Economia de energia ativada
short-update = Atualizações do Windows
short-restart = Reinício necessário para atualizações
short-scan = Verificação de segurança
short-security = Segurança do Windows ocupada
short-graphics = Placa de vídeo ocupada
short-graphics-memory = Memória de vídeo quase cheia
short-startup = PC iniciando
short-space-low = Unidade { $drive } quase cheia
short-space = Unidade { $drive } cheia
short-network = Rede no limite
short-loss = Rede instável
short-offline = Sem internet
short-hung = Aplicativo não responde
short-hung-many = Aplicativos não respondem
short-calm = Funcionando normalmente
short-unsure = Ocupado, causa incerta
short-no-reading = Medições faltando
short-marked-slow = Marcado como lento
short-checking = Verificando

## The first line of a Performance page (proof.md 11). $name and $drive come from the page.

head-processor-slowed = O <res>processador</res> está { $pct } ocupado e limitado a { $limit } da velocidade normal.
head-processor-low = O <res>processador</res> está { $pct } ocupado, em parte com trabalho que dá passagem aos outros aplicativos.
head-processor-normal = O <res>processador</res> está { $pct } ocupado. Isso é normal.
head-processor = O <res>processador</res> está { $pct } ocupado.
head-memory-low = A <res>memória</res> está ficando baixa: { $free } livres de { $total }.
head-memory-commit = A <res>memória</res> está quase esgotada: { $size } em uso de { $total }, incluindo a memória extra no disco.
head-memory-normal = <res>Memória</res>: { $free } livres de { $total }. Isso é suficiente.
head-memory = <res>Memória</res>: { $free } livres de { $total }.
head-disk-silent = { $count ->
    [one] O <res>disco { $drive }</res> está ocupado há { $count } segundo sem concluir nenhuma solicitação.
   *[other] O <res>disco { $drive }</res> está ocupado há { $count } segundos sem concluir nenhuma solicitação.
}
head-disk-plain = O <res>disco { $drive }</res> está ocupado { $pct } do tempo.
head-disk-fast = O <res>disco { $drive }</res> está ocupado { $pct } do tempo e responde rápido: { $latency } por solicitação.
head-disk-normal = O <res>disco { $drive }</res> está ocupado { $pct } do tempo. Isso é normal.
head-disk = O <res>disco { $drive }</res> está ocupado { $pct } do tempo. Cada solicitação leva { $latency }.
head-network-full = <res>{ $name }</res> está transferindo { $speed } de { $limit }.
head-network-loss = <res>{ $name }</res> não está confiável: { $pct } dos dados precisaram ser reenviados.
head-network = <res>{ $name }</res>: recebendo { $down }, enviando { $up }.
head-graphics-memory = <res>{ $name }</res> está com pouca memória: { $size } em uso de { $total }.
head-graphics-normal = <res>{ $name }</res> está { $pct } ocupada. Isso é normal.
head-graphics = <res>{ $name }</res> está { $pct } ocupada.
head-missing = <res>{ $name }</res>: nenhuma medição agora.

## The lines in the charts (proof.md 11).

line-busy = Muito ocupado a partir daqui
line-low = Quase cheio a partir daqui
line-slow = Lento a partir daqui: { $limit }
line-full = Considerado cheio a partir daqui: { $limit }

## The processes inside an app (proof.md 12).

role-main = Processo principal
row-window-more = { $count ->
    [one] { $title } e mais { $count }
   *[other] { $title } e mais { $count }
}
row-more = { $count ->
    [one] mais { $count } processo
   *[other] mais { $count } processos
}
