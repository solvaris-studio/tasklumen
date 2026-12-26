use super::{Language, Texts};

pub(super) static TEXTS: Texts = Texts {
    language: Language::Portuguese,
    title: "Instalação do Tasklumen",

    install: "Instalar o Tasklumen {version}",
    update: "Atualizar o Tasklumen {installed} para {version}",
    mend: "Verificar e reparar o Tasklumen {version}",
    about_install: "O Tasklumen mostra o que deixa este PC lento. Se uma cópia instalada só para \
                    você estiver em execução, o instalador a fecha.",
    about_service: "Para todos, o instalador coloca o Tasklumen na pasta de programas e adiciona \
                    um serviço. Ele só é executado enquanto o Tasklumen precisa dele, e lê o que o \
                    Windows não mostra a mais ninguém.",
    about_replacement: "O Gerenciador de Tarefas do Windows fica como está. Na cópia para todos os \
                        usuários, as configurações deixam você escolher qual dos dois abre com \
                        Ctrl+Shift+Esc.",
    about_update: "O instalador fecha o Tasklumen enquanto troca os arquivos. Se a versão nova não \
                   funcionar neste PC, a antiga volta.",
    about_mend: "O instalador compara cada arquivo desta versão com a cópia dele e substitui o que \
                 estiver danificado ou faltando.",
    privacy: "Política de privacidade",
    for_all: "Instalar para todos neste PC",
    for_me: "Instalar só para mim",
    for_me_note: "Não é preciso um administrador. Esta cópia vê menos do Windows e dos outros \
                  usuários.",
    start_update: "Atualizar",
    start_mend: "Verificar e reparar",
    administrator: "O Windows pede um administrador.",
    update_check: "Procurar uma versão nova uma vez por dia",

    installing: "Instalando o Tasklumen",
    updating: "Atualizando o Tasklumen",
    mending: "Verificando o Tasklumen",
    removing: "Removendo o Tasklumen",
    replacing: "Alterando uma configuração do Windows",
    copying: "Copiando arquivos",
    service: "Configurando o serviço",
    launcher: "Trocando o programa que abre o Tasklumen",
    closing: "Fechando o Tasklumen",
    starting: "Iniciando o Tasklumen",
    finishing: "Concluindo",
    going_back: "Não funcionou. Tudo volta a ser como era.",
    taking_away: "Removendo arquivos",
    stay_on: "O instalador está alterando os arquivos do Tasklumen. Ele precisa de um momento.",

    held_open: "Outro programa está usando um arquivo do Tasklumen",
    held_open_by: "{file} está aberto em {programs}. Feche o programa e tente de novo.",
    held_open_by_unknown: "Um programa está com {file} aberto, e o Windows não sabe qual. Feche \
                           outros programas e tente de novo.",
    try_again: "Tentar de novo",
    stop: "Parar e desfazer tudo",
    other_copy: "Outra cópia do Tasklumen está em execução",
    other_copy_text: "Ela não pertence a esta instalação. Feche-a: clique com o botão direito no \
                      ícone dela, ao lado do relógio, e depois em “Sair”.",
    is_closed: "Ela já está fechada",
    app_stays: "O Tasklumen não fecha",
    app_stays_text: "Espere mais um pouco ou finalize-o no Gerenciador de Tarefas do Windows. Se \
                     você continuar mesmo assim, as configurações e o histórico dele ficam neste \
                     PC.",
    wait_longer: "Esperar mais",
    open_task_manager: "Abrir o Gerenciador de Tarefas do Windows",
    go_on: "Continuar mesmo assim",
    older: "Uma versão mais nova está instalada",
    older_text: "A versão {installed} está neste PC, e {version} é mais antiga. A mais antiga pode \
                 não entender todas as configurações.",
    install_older: "Instalar a versão mais antiga",

    installed: "O Tasklumen {version} está instalado",
    in_start_menu: "Você o encontra no menu Iniciar.",
    close_other_first: "Outra cópia do Tasklumen ainda está em execução. Feche-a antes de abrir \
                        esta pelo menu Iniciar.",
    in_order: "O Tasklumen {version} está em ordem",
    in_order_text: "Todos os arquivos estão corretos, e o serviço responde.",
    removed: "O Tasklumen foi removido",
    data_stays: "As configurações e o histórico dele ainda estão nesta pasta, e você pode \
                 excluí-los: {folder}",
    later: "Os arquivos que ainda estão em uso vão sumir na próxima vez que o Windows iniciar.",
    previous_is_gone: "O Windows voltou a abrir o próprio Gerenciador de Tarefas. A ferramenta que \
                       abria antes do Tasklumen não existe mais: {tool}",
    other_tool_stays: "Agora outra ferramenta abre em vez do Gerenciador de Tarefas do Windows, e \
                       o instalador a deixou como está: {tool}",
    for_all_already: "O Tasklumen está instalado para todos neste PC",
    for_all_already_text: "Uma segunda cópia só para você nunca abriria. Use a do menu Iniciar.",

    not_installed: "Não foi possível instalar o Tasklumen",
    not_updated: "Não foi possível atualizar o Tasklumen",
    not_mended: "Não foi possível reparar o Tasklumen",
    not_removed: "Não foi possível remover o Tasklumen",
    not_replaced: "O Tasklumen não pode abrir em vez do Gerenciador de Tarefas do Windows",
    not_given_back: "Não foi possível trazer de volta o Gerenciador de Tarefas do Windows",
    nothing_changed: "Nada foi alterado.",
    unfinished: "Ainda não está tudo em ordem. Inicie o instalador de novo, ou abra as \
                 configurações do Windows, vá até os aplicativos e escolha “Modificar” no \
                 Tasklumen.",
    by_hand: "Se Ctrl+Shift+Esc não abrir nada, abra um terminal como administrador e execute este \
              comando. Depois disso, o Windows volta a abrir o próprio Gerenciador de Tarefas:",
    misuse: "O instalador não sabe o que fazer",
    misuse_text: "Inicie-o sem nenhuma palavra depois do nome.",
    show_details: "Mostrar detalhes",
    hide_details: "Ocultar detalhes",

    busy: "O instalador já está em execução. Espere até ele terminar e tente de novo.",
    no_administrator: "Isto precisa de permissões de administrador, e o Windows não as pede neste \
                       PC. Entre com a conta de um administrador e inicie o instalador lá.",
    windows_says: "Mensagem do Windows: {message}",
    journal_of: "O instalador da versão {version} começou algo aqui e não terminou. Inicie de novo \
                 essa versão do instalador, ou uma mais nova.",
    journal_of_unknown: "Um instalador mais novo começou algo aqui e não terminou. Baixe a versão \
                         mais recente do instalador e inicie-a.",
    not_ours: "O instalador não criou isto, por isso não mexe nele: {path}",
    damaged: "Há arquivos do Tasklumen danificados ou faltando. Baixe o instalador de novo e \
              inicie-o.",
    blocked: "{file} não pode ser executado neste PC. Um programa de segurança ou uma regra da sua \
              organização pode estar bloqueando.",
    service_is_silent: "O serviço do Tasklumen não responde.",
    app_stayed: "Não foi possível fechar o Tasklumen.",
    no_user: "Ninguém entrou no Windows aqui, então a versão nova não pode mostrar que funciona.",
    not_proven: "A versão nova não funcionou neste PC.",
    package: "A atualização está danificada ou não vem dos criadores do Tasklumen.",
    not_local: "A atualização precisa estar em uma unidade deste PC.",
    too_old: "Esta versão não deve mais ser instalada. Baixe a mais recente.",
    newer_is_there: "A versão mais nova {installed} está instalada.",
    step_failed: "Uma das etapas não funcionou.",
    only_installed: "Só a cópia na pasta de programas pode fazer isto.",
    only_without_administrator: "Uma cópia só para você é instalada sem permissões de \
                                 administrador. Inicie o instalador da forma normal.",
    safe_mode: "O Windows está no modo de segurança.",
    unusual_path: "O caminho da pasta de programas tem caracteres que uma tarefa agendada do \
                   Windows não pode usar.",
    path_filter: "Outra ferramenta mudou a forma como o Windows inicia o Gerenciador de Tarefas \
                  dele.",
    policy: "Sua organização não permite que você abra um gerenciador de tarefas.",
    app_locker: "Este PC tem regras sobre quais programas podem ser executados. Elas podem \
                 bloquear o Tasklumen a qualquer momento, e aí nenhum gerenciador de tarefas \
                 abriria.",
    other_tool: "Esta ferramenta abre em vez do Gerenciador de Tarefas do Windows, e você não \
                 concordou em abrir mão dela: {tool}",
};
