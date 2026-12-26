// The words of the site in Portuguese (Brazil). The same names as in `en.mjs`; the build stops if one is missing.

export default {
  code: 'pt',
  lang: 'pt-BR',
  dir: 'ltr',
  locale: 'pt_BR',
  path: '/pt/',
  name: 'Português',

  language: 'Idioma',
  skip: 'Ir para o conteúdo',
  menu: 'Páginas',
  nav: { download: 'Baixar', news: 'Novidades', help: 'Ajuda', privacy: 'Privacidade' },

  home: {
    title: 'Tasklumen: um gerenciador de tarefas para Windows que diz por que seu PC está lento',
    description:
      'O Tasklumen abre com uma frase simples sobre o que deixa seu PC lento, mostra o que foi medido e diz o que você pode fazer. Gratuito e de código aberto, para Windows 10 e 11.',
    heading: 'Um gerenciador de tarefas para Windows que diz por que seu PC está lento.',
    lead: 'Ele abre com uma conclusão: uma frase simples sobre o que deixa o PC lento, as medições que a sustentam e o que você pode fazer. Os números estão a um clique. Ele sugere, e você decide.',
    get: 'Baixar o Tasklumen',
    getNote: 'Gratuito e de código aberto, para Windows 10 22H2 e Windows 11.',

    stories: 'O que está deixando este PC lento?',
    story: { memory: 'Memória', processor: 'Processador', disk: 'Disco', calm: 'Nada' },
    storyAlt: {
      memory:
        'A página Agora diz: Seu PC está com pouca memória: 540 MB livres de 16,0 GB. Northwind Browser usa mais, 8,5 GB. Abaixo estão o motivo, um botão que pede para Northwind Browser fechar e colunas que comparam o que os aplicativos usam. A coluna de Northwind Browser está acesa.',
      processor:
        'A página Agora diz: O processador está 88% ocupado. Lanternfish Video usa 82% dele. Abaixo estão o motivo, um botão que pede para Lanternfish Video fechar e colunas que comparam o que os aplicativos usam. A coluna de Lanternfish Video está acesa.',
      disk: 'A página Agora diz: O disco está no limite. Saltmarsh Backup lê e grava mais, 70 MB/s. Abaixo estão o motivo, um botão que mostra os aplicativos por uso e colunas que comparam o que os aplicativos usam. A coluna de Saltmarsh Backup está acesa.',
      calm: 'A página Agora diz: Seu PC está funcionando normalmente. Nada do que medimos o está deixando lento. Abaixo estão um botão para quando ele ainda parece lento e a última hora, minuto a minuto. Nada está aceso.',
    },
    pictures: 'Imagens reais do Tasklumen no modo de demonstração: um PC fictício com aplicativos fictícios.',

    demoText:
      'A demonstração é a mesma interface no seu navegador, com um PC fictício. Ela só carrega depois do seu clique e não lê nada do seu PC.',
    demoButton: 'Experimentar no navegador',
    demoFrame: 'O Tasklumen com um PC fictício',
    demoLoading: 'A demonstração está carregando…',
    demoReady: 'Para sair da demonstração pelo teclado, pressione Esc duas vezes.',
    demoFailed: 'Este navegador não consegue executar a demonstração.',

    does: 'O que ele faz',
    lookBack: 'Ele olha para trás',
    lookBackText:
      'O que deixou o PC lento dez minutos atrás, ou na terça-feira passada? Você vê cada vez que algo o deixou lento, com o que o Tasklumen disse na hora. O histórico de 30 dias fica no seu PC, e em Configurações você o desativa ou exclui.',
    lookBackAlt:
      'Olhar para trás diz: Algo deixou seu PC lento 2 vezes nas últimas 24 horas. Um gráfico mostra quando, e uma lista cita o processador às 19:09, por causa de Lanternfish Video, e as atualizações do Windows às 16:47.',
    processes: 'Ele tem todas as páginas do Gerenciador de Tarefas',
    processesText:
      'Processos, desempenho, histórico de aplicativos, aplicativos de inicialização, usuários, detalhes e serviços. Um valor que ele não consegue ler aparece como ausente, nunca como zero.',
    processesAlt:
      'A página Processos diz: 187 processos usam 14,7 GB de memória. A tabela abaixo está ordenada por memória, com uma barra para cada aplicativo.',
    more: [
      [
        'Ele avisa quando não há uma causa clara',
        'Memória cheia, um disco que não dá conta, um processador que fica mais lento por causa do calor, uma atualização em segundo plano: cada caso tem sua própria regra, com medições. Se nada se encaixa, a frase diz isso.',
      ],
      [
        'Ele descobre o que mantém um arquivo aberto',
        '“Localizar um arquivo ou porta” diz qual programa mantém um arquivo ou uma pasta em uso, ou qual usa uma porta de rede.',
      ],
      [
        'Ele pergunta antes de finalizar qualquer coisa',
        '“Pedir para fechar” vem primeiro, para que o aplicativo possa perguntar sobre o trabalho não salvo. “Finalizar tarefa” diz o que será perdido.',
      ],
    ],

    doesNot: 'O que ele não faz',
    doesNotList: [
      'Ele não finaliza nem altera nada por conta própria. Ele sugere, e você clica.',
      'Ele não instala nenhum driver. Por isso a temperatura do processador não aparece em muitos PCs.',
      'Ele não tem conta, anúncios nem estatísticas de uso. O que ele vê [fica no seu PC](/privacy/).',
      'Ele não limpa, não otimiza e não repara o Windows.',
      'Ele não pergunta o motivo a um modelo de IA. A frase vem de regras fixas, e as medições estão logo abaixo dela.',
    ],

    download: 'Baixar',
    version: 'Versão {version}, lançada em {date}.',
    firstStart: 'Antes de abrir pela primeira vez',
    firstStartText: 'Os arquivos ainda não estão assinados. O Windows não os conhece, então pode mostrar um aviso.',
    firstStartList: [
      'Seu navegador pode dizer que o arquivo não é baixado com frequência.',
      'O Windows pode mostrar “O Windows protegeu o computador”. Se você baixou o arquivo daqui e quer continuar, escolha *Mais informações* e depois *Executar assim mesmo*.',
      '**Se o Controle Inteligente de Aplicativos (Smart App Control) estiver ativado, o Tasklumen provavelmente não vai abrir.** O Windows 11 não permite abrir exceção para um único programa. Espere por uma versão assinada. Não desative a proteção por nossa causa.',
    ],
    signing: 'Os detalhes estão na [Política de assinatura de código](/code-signing-policy/).',
    files: 'Arquivos',
    kindOfPc: 'A maioria dos PCs é x64. Configurações > Sistema > Sobre mostra qual é o tipo do seu.',
    setup: 'Instalador',
    setupText: 'Instala o Tasklumen para todos neste PC, o que pede um administrador, ou só para você, o que não pede.',
    portable: 'Portátil',
    portableText: 'Não instala nada. Descompacte o arquivo ZIP e abra `tasklumen.exe`.',
    fileLabel: { setup: 'Instalador para {arch}', portable: 'ZIP portátil para {arch}' },
    check: 'Verifique o arquivo que você baixou',
    checkText:
      'Compare o SHA-256 do seu arquivo com o que está aqui. Isso mostra de onde o arquivo vem. Não prova que um programa é inofensivo. O código-fonte é público.',
    checkMore: 'O GitHub gerou cada arquivo a partir do código-fonte público e guarda um registro disso. Com a linha de comando do GitHub:',
    allReleases: '[Esta versão no GitHub]({page}), junto com as anteriores',

    measured: 'O que medimos',
    measuredText:
      'Medido em um PC com Windows 11 x64: uma compilação final (release) da versão {version}, como cópia portátil, enquanto outros programas usavam de {othersLow} a {othersHigh} do processador. No seu PC, os números serão outros.',
    measuredHead: ['O quê', 'Resultado', 'Como foi medido'],
    measuredRows: [
      ['Da abertura até os dados reais na tela', '{start}', 'Mediana de {startRuns} aberturas com os arquivos já em cache'],
      ['Troca de página', '{page}', 'Mediana de {pageRuns} trocas, no máximo {pageMost}'],
      ['Uso do processador com a janela aberta', '{window}', '{windowMinutes} minutos, enquanto gravava o histórico'],
      ['Uso do processador como ícone na área de notificação', '{tray}', '2 minutos'],
    ],
    measuredOpen: 'A memória estava em {memoryFirst} depois do primeiro minuto e em {memoryLast} depois de {memoryMinutes} minutos, com no máximo {memoryMost}. O que acontece ao longo de dias ainda não foi medido.',

    open: 'Código aberto',
    openText:
      'O código está no GitHub sob a licença MIT ou a Apache 2.0, à sua escolha. A maior parte dele é escrita com ferramentas de IA. Cada alteração precisa passar em testes automatizados antes de ser incorporada.',
    openLinks: [
      ['Código-fonte', '{repo}'],
      ['Próximos passos', '{repo}/blob/main/ROADMAP.md'],
      ['Relatar um problema', '{repo}/issues/new/choose'],
    ],
  },

  news: {
    title: 'Novidades do Tasklumen',
    description: 'O que mudou em cada versão do Tasklumen, o gerenciador de tarefas para Windows que diz por que seu PC está lento.',
    heading: ['A versão mais recente é a', '{version}.'],
    lead: 'Ela foi lançada em {date}. [Baixe-a](/#download) ou leia o que mudou em cada versão.',
    language: 'A lista de alterações está em inglês.',
    next: 'O que vem na próxima versão',
    nextText: 'Estas alterações estão prontas, mas ainda não estão em nenhuma versão para baixar.',
    version: 'Versão {version}',
  },

  help: {
    title: 'Ajuda do Tasklumen',
    description:
      'Qual arquivo baixar, o que fazer com um aviso do Windows, como atualizar e remover o Tasklumen e onde relatar um problema.',
    heading: ['Algo não funciona?', 'Comece aqui.'],
    lead: 'Se a sua pergunta não está aqui, [faça-a no GitHub]({repo}/issues/new/choose). O que se escreve lá é público, então não inclua nomes de arquivos nem de pessoas.',
  },

  privacy: {
    title: 'Privacidade no Tasklumen',
    description:
      'O que o Tasklumen vê fica no seu PC: sem conta, sem anúncios, sem estatísticas de uso. O que o aplicativo guarda, quando ele consulta o GitHub e o que este site faz.',
    heading: ['O que o Tasklumen vê', 'fica no seu PC.'],
    lead: 'Sem conta, sem anúncios, sem estatísticas de uso. Esta página diz o que o aplicativo guarda, quando ele acessa a internet e o que este site faz.',
    app: 'O aplicativo',
    site: 'Este site',
    outdated:
      'O texto em inglês mudou depois que esta tradução foi escrita. Até a tradução ser atualizada, vale o [texto em inglês]({repo}/blob/main/PRIVACY.md).',
  },

  signing: {
    title: 'Política de assinatura de código do Tasklumen',
    description: 'Os arquivos do Tasklumen ainda não estão assinados com um certificado de assinatura de código. O que isso significa e como verificar o que você baixou.',
    heading: ['Os arquivos do Tasklumen', 'ainda não estão assinados.'],
    lead: 'Por isso, o Windows pode mostrar um aviso na primeira vez que você abrir o programa. Esta página diz o que isso significa e como verificar o que você baixou.',
  },

  missing: {
    title: 'Página não encontrada',
    description: 'Este endereço não leva a nenhuma página.',
    heading: 'Não há nenhuma página neste endereço.',
    text: 'Ela pode ter mudado de lugar. Estas são as páginas do site:',
    home: 'Início',
  },

  footer: {
    signing: 'Política de assinatura de código',
    source: 'Código-fonte',
    security: 'Relatar um problema de segurança',
    maker: 'Feito pela Solvaris: [mais aplicativos, jogos e extensões](https://solvaris-website.pages.dev/)',
    support:
      'O Tasklumen é gratuito. Se ele ajuda você, é possível apoiá-lo no [Ko-fi](https://ko-fi.com/solvaris1), no [Buy Me a Coffee](https://buymeacoffee.com/solvaris) ou no [Patreon](https://www.patreon.com/c/Solvaris).',
    independent:
      'O Tasklumen é um projeto independente, sem vínculo com a Microsoft. Microsoft e Windows são marcas do grupo de empresas Microsoft.',
  },
};
