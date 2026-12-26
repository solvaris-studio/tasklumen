## Baixar e abrir pela primeira vez

### De qual arquivo eu preciso? {#which-file}

A maioria dos PCs é x64. Configurações > Sistema > Sobre mostra qual é o tipo do seu. O instalador instala o Tasklumen para todos no PC, o que pede um administrador, ou só para você, o que não pede. A cópia portátil é um arquivo ZIP: descompacte-o e abra `tasklumen.exe`. Os arquivos estão na [página inicial](/#download).

### De quais versões do Windows ele precisa? {#windows}

Windows 10 22H2 ou Windows 11, x64 ou ARM64. Ele ainda não foi testado no Windows 10, então um [relato]({repo}/issues/new/choose) de quem o usa lá ajuda, mesmo que tudo tenha dado certo.

### O Windows diz “O Windows protegeu o computador” {#smartscreen}

Os arquivos ainda não estão assinados, então o Windows não os conhece. Se você baixou o arquivo deste site ou da nossa [página de versões]({repo}/releases) e quer continuar, escolha *Mais informações* e depois *Executar assim mesmo*. Em um PC de empresa, a empresa pode proibir isso.

A [Política de assinatura de código](/code-signing-policy/) diz como verificar se você tem o arquivo que publicamos.

### O Tasklumen não abre, e o Controle Inteligente de Aplicativos está ativado {#smart-app-control}

O Controle Inteligente de Aplicativos (Smart App Control) é uma parte do Windows 11 que bloqueia programas sem assinatura que ele não conhece. Ele não permite abrir exceção para um único programa. Espere por uma versão assinada. Não desative a proteção por nossa causa.

### Meu antivírus alerta sobre o Tasklumen {#antivirus}

Programas novos, que pouca gente tem, às vezes são apontados por engano. Não desative o antivírus por nossa causa. [Conte para nós]({repo}/issues/new/choose) o nome dele, o nome da detecção e a versão do Tasklumen.

### Alguém me pede para colar um comando {#commands}

Não somos nós. Ninguém do projeto vai procurar você por iniciativa própria e pedir que cole um comando, desative uma proteção do Windows ou instale um certificado. O Tasklumen é publicado em um só lugar: as [versões no GitHub]({repo}/releases).

## No dia a dia

### Como faço para abri-lo rápido? {#shortcut}

Quando você fecha a janela pela primeira vez, o Tasklumen pergunta se deve ficar na área de notificação. Enquanto ele está lá, Ctrl+Alt+Esc o abre, e nada muda no Windows.

### Ele pode abrir no lugar do Gerenciador de Tarefas do Windows? {#instead}

Sim, na cópia que o instalador instala para todos. Em Configurações, no grupo Gerenciador de Tarefas, ative “Abrir o Tasklumen no lugar”. A partir daí, Ctrl+Shift+Esc e o menu da barra de tarefas abrem o Tasklumen. Antes, o Windows pede um administrador.

Para isso, um valor no Registro muda, e duas tarefas agendadas trazem de volta o Gerenciador de Tarefas do Windows se o Tasklumen for danificado. O próprio Gerenciador de Tarefas do Windows não é alterado. Malwares também usam esse valor, por isso alguns programas de segurança alertam sobre ele ou o removem. Você pode desativar isso a qualquer momento.

### Ele diz que meu PC está funcionando normalmente, mas o PC parece lento {#still-slow}

O Tasklumen só aponta uma causa quando consegue medi-la. Escolha “Ainda parece lento” na página Agora. “Gravar um minuto neste PC” faz então uma gravação que você pode salvar e anexar a um [relato]({repo}/issues/new/choose). Nela, seus aplicativos se chamam App-A, App-B e assim por diante.

### Por que a temperatura do processador não aparece? {#temperature}

Em muitos PCs, só um driver consegue lê-la, e o Tasklumen não instala nenhum. Um valor que ele não consegue ler aparece como ausente, nunca como zero.

### Quais idiomas ele fala? {#languages}

O idioma de exibição do Windows, se o Tasklumen o conhecer; se não, inglês. Ele conhece inglês, hebraico, alemão, espanhol, francês, português, russo, chinês e japonês.

### Ele funciona com leitor de tela? {#screen-reader}

Funciona com o Narrador, em todas as páginas, nas perguntas, nos menus, na janela pequena da área de notificação e no widget. Ele também segue os temas de contraste do Windows. Os detalhes estão em [Novidades](/whats-new/).

## Atualizar e remover

### Como faço para atualizá-lo? {#update}

Se você concordou com isso no instalador ou em Configurações, o Tasklumen pergunta ao GitHub uma vez por dia se há uma versão nova e só a instala quando você clica em “Instalar”. Você também pode baixar o instalador novo e abri-lo. Ele coloca a versão nova no lugar da antiga, mesmo com o Tasklumen aberto, e suas configurações e o histórico ficam. As versões anteriores à 1.0.0 não procuram versões novas, então instale a 1.0.0 por cima delas manualmente, uma única vez.

### Como faço para removê-lo? {#remove}

No Windows, abra Configurações > Aplicativos e remova o Tasklumen. Ele pergunta se suas configurações e o histórico também devem ser excluídos. No caso de uma cópia portátil, desative “Iniciar com o Windows” nas configurações dela, se você tiver ativado, saia do Tasklumen e exclua a pasta dele.

## Seus dados

### Ele envia alguma coisa? {#sends}

Só se você concordar com a procura de atualizações: aí ele pergunta ao GitHub uma vez por dia qual é a versão mais recente, e o GitHub vê seu endereço IP. Os detalhes estão na página [Privacidade](/privacy/).

### Onde fica o histórico? {#history}

Em `%LOCALAPPDATA%\Tasklumen` ou, em uma cópia portátil, ao lado do programa. Em Configurações você pode desativá-lo, pausá-lo, mantê-lo por 1, 7 ou 30 dias ou excluí-lo.

## Algo está errado

### Onde relato um problema? {#report}

[No GitHub]({repo}/issues/new/choose). O formulário pede a versão, que aparece em Configurações, e o que `tl doctor` diz. O que se escreve lá é público, então não inclua nomes de arquivos nem de pessoas. Para um problema de segurança, use o [formulário privado]({repo}/security/advisories/new).
