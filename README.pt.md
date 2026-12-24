# Memori

**Nunca perca o que importa.**

O Memori reúne lembretes recorrentes, calendário anual e alertas de jogos grátis em um só lugar. Anote tarefas que precisam ser feitas de tempos em tempos — como *entrar na conta de e-mail a cada 6 meses* ou *fazer backup do PC todo mês*. Quando o prazo chega, o Memori avisa com uma notificação do sistema (e, opcionalmente, pelo Telegram ou Discord). Depois de fazer, clique em **Conferido** e a contagem recomeça a partir de agora.

Ele também inclui uma área de **Calendário** separada, com eventos anuais: aniversários, feriados e datas especiais abrem um popup todo ano no dia e horário programados, com descrição e imagem opcionais. Ative calendários prontos, importe ou exporte os seus de um arquivo JSON/ICS ou de uma URL e gerencie seus próprios eventos na aba **Eventos**.

E uma tela de **Jogos Grátis** que verifica Epic Games, Steam, GOG e outras lojas em busca de jogos grátis, acesso antecipado e sorteios de chaves — e avisa você quando uma nova oferta aparece.

Aplicativo desktop nativo em Rust, leve, com temas escuro (inspirado no launcher da Epic Games) e claro, inglês como idioma padrão (além de português e espanhol) e dados 100% locais.

> **Sobre a renomeação:** o Memori antes se chamava Reminders Check. Para manter seus dados e notificações funcionando, a pasta de dados e o protocolo de notificação `reminders-check://` mantêm os nomes originais, backups antigos continuam sendo importados e o item de inicialização automática é migrado automaticamente.

![Janela principal do Memori](docs/screenshot-main.png)

## Funcionalidades

- **Formatos de data e hora do calendário**: em **Configurações → Calendário** (ou na aba **Todos**), escolha a ordem da data (Automático, Mês/Dia/Ano, Dia/Mês/Ano ou Ano/Mês/Dia) e o formato da hora (Automático, 12 horas `1 PM` ou 24 horas `13:00`), com uma prévia ao vivo.
- **Calendário anual (tela inicial)**: grade mensal totalmente separada dos lembretes. Os eventos se repetem todo ano no mês e dia deles, no horário programado, e abrem um popup com título, descrição e imagem opcional. Ao mudar o ano, uma transição suave de deslizamento/desaparecimento destaca o novo ano. Eventos baseados na Páscoa acompanham a data móvel automaticamente, e 29 de fevereiro cai em 28 de fevereiro em anos não bissextos.
- **Calendários prontos**: ative com um clique o **Calendário Ocidental** (Ano Novo, Dia de São Valentim, Páscoa, Halloween e Natal) ou os **Feriados do Brasil** (feriados nacionais, incluindo Páscoa e Natal). Cada um traz títulos, descrições e ilustrações no idioma escolhido; ao ativar um segundo pacote, feriados que já estão no seu calendário são ignorados.
- **Aba Eventos**: gerencie seus próprios eventos do calendário em uma aba dedicada **Calendário → Eventos**, separada dos pacotes de calendário e da importação/exportação. Cada evento abre um popup todo ano na data e horário programados.
- **Importar e exportar calendários**: em **Calendário → Calendários**, importe eventos de um arquivo local **JSON** ou **ICS** ou de uma **URL** da internet, escolhendo mesclar apenas os novos ou substituir todos os eventos. Exporte todos os seus eventos em um arquivo JSON de calendário.
- **Alertas de jogos grátis (opcional)**: ative **Alertas de jogos grátis** para saber de jogos grátis, acesso antecipado e sorteios de chaves da **Epic Games**, **Steam**, **GOG** e outras lojas. A tela explica que Jogos Grátis é um recurso online que precisa de internet para consultar as fontes e carregar as imagens. As ofertas são verificadas automaticamente em um intervalo configurável (padrão de 15 minutos, de 5 a 1440 minutos) em segundo plano e podem ser atualizadas manualmente. A lista mostra imagens de capa, com **Em breve** primeiro e **Ofertas ativas** depois. Os cartões **Em breve** usam um estilo tingido e mais apagado, com um botão **Em breve** desativado em vez de **Resgatar**, e os cartões ativos têm um selo **GRÁTIS** verde sólido (também exibido no popup de alerta). Você pode filtrar por plataforma (PC, console ou celular) e escolher quais lojas incluir; os filtros valem tanto para a lista exibida quanto para os alertas. Cada nova oferta ativa alerta uma vez pelo popup do app, notificação nativa e pelos canais remotos ativados (Telegram/Discord). A primeira verificação após ativar registra as ofertas atuais em silêncio, para você não ser inundado com ofertas antigas.
- **Ícones dos canais e explicações claras**: os cartões do Telegram e do Discord mostram seus ícones, e as Configurações explicam em inglês, português e espanhol por que o **WhatsApp** e o **Signal** não têm suporte.
- **Ícones de lojas e do projeto**: os chips das lojas em Jogos Grátis usam os logotipos da Epic Games, Steam, GOG e itch.io (com alternativa para outras lojas), e o botão **GitHub** em Configurações → Sobre abre a página do projeto.
- **Lembretes recorrentes** com intervalo em dias, semanas, meses ou anos.
- **Conferido reinicia o ciclo** a partir do momento do clique e mostra quando será o próximo aviso.
- **Avisos repetidos até você conferir**: defina de quanto em quanto tempo o aviso se repete e quantas vezes (ex.: a cada 15 minutos, mais 3 vezes).
- **Notificações nativas**: no Windows, um toast com os botões **Conferido** e **Abrir** — dá para marcar o lembrete como resolvido direto na notificação, sem abrir a janela.
- **Notificações remotas**: receba os avisos de vencimento no celular ou em outro dispositivo pelo **Telegram** (Bot API) ou pelo **Discord** (webhook). As mensagens são enviadas automaticamente em segundo plano somente quando um lembrete dispara ou quando aparece uma nova oferta de jogo grátis (se os alertas de Jogos Grátis estiverem ativados), respeitando as repetições dos lembretes. Há instruções passo a passo de configuração dentro das Configurações.
- **Temas escuro e claro**: escolha **Escuro** (padrão, inspirado no launcher da Epic Games) ou **Claro** nas Configurações. A mudança é aplicada na hora e fica salva com as suas configurações.
- **Idiomas**: o inglês é o idioma padrão da interface; você pode mudar para **Português (Brasil)** ou **Español** a qualquer momento nas Configurações. O app, o menu da bandeja, as notificações, os diálogos, os toasts, os nomes dos calendários e os formatos de data mudam na hora.
- **Configurações em abas**: **Configurações** tem as abas **Todos**, **Calendário**, **Lembretes** e **Jogos grátis**. Cada aba mostra apenas as suas opções, enquanto **Todos** (o padrão) mostra tudo junto.
- **Segundo plano e bandeja do sistema por padrão**: ao fechar a janela, o app continua rodando na bandeja para avisar dos lembretes e dos eventos do calendário. O menu da bandeja tem *Abrir*, *Novo lembrete* e *Sair*, e um clique esquerdo no ícone traz a janela de volta.
- **Iniciar com o computador por padrão**: o app abre minimizado na bandeja junto com o sistema. A cada execução, o caminho do executável no item de inicialização automática é atualizado.
- **Instância única**: abrir o executável de novo traz a janela da instância que já está rodando; nunca ficam duas bandejas abertas.
- **Backup em JSON**: exporte e importe seus lembretes **e eventos do calendário** para levar para outro computador ou recuperar depois de formatar. Na importação, escolha **mesclar** (adiciona só os itens novos, sem duplicar) ou **substituir**. Áudios próprios escolhidos para eventos do calendário e para os sons de notificação de lembrete/calendário são embutidos no backup (até 16 MB cada), então continuam funcionando mesmo se o arquivo original for movido ou o backup for restaurado em outro computador.
- **Organização**: grupos recolhíveis **Calendário**, **Lembretes** e **Jogos Grátis** na barra lateral; busca, filtros *Todos / Vencidos / Ativos / Pausados*, pausar e retomar, editar, excluir com confirmação, link clicável, barra de progresso do ciclo e contagem regressiva.
- **Dados locais**: tudo fica salvo no seu computador. O único tráfego de saída é para o Telegram/Discord (somente se você ativar esses canais), para URLs de calendário que você pedir para importar e para os feeds de jogos grátis e CDNs de imagens das lojas (GamerPower, Epic Games Store e os servidores das capas) quando a tela de Jogos Grátis é verificada ou os alertas de Jogos Grátis estão ativados.

## Capturas de tela

| Calendário (tema Escuro) | Lembretes |
| --- | --- |
| ![Calendário](docs/screenshot-main.png) | ![Lembretes](docs/screenshot-reminders.png) |
| **Aba Eventos** | **Gerenciador de calendários** |
| ![Aba Eventos](docs/screenshot-events.png) | ![Gerenciador de calendários](docs/screenshot-calendars.png) |
| **Novo evento do calendário** | **Popup de evento do calendário** |
| ![Novo evento do calendário](docs/screenshot-event-editor.png) | ![Popup de evento do calendário](docs/screenshot-calendar-popup.png) |
| **Novo lembrete** | **Configurações** |
| ![Novo lembrete](docs/screenshot-editor.png) | ![Configurações](docs/screenshot-settings.png) |
| **Notificação do Windows** | **Tema claro** |
| ![Notificação do Windows](docs/screenshot-notification.png) | ![Tema claro](docs/screenshot-main-light.png) |
| **Configurações no tema claro** | **Jogos Grátis** |
| ![Configurações no tema claro](docs/screenshot-settings-light.png) | ![Tela de Jogos Grátis](docs/screenshot-free-games.png) |

### Notificações remotas

![Configurações de notificações remotas](docs/screenshot-remote.png)

### Por que WhatsApp e Signal não têm suporte

![Cartões de explicação do WhatsApp e do Signal](docs/screenshot-unsupported.png)

### Tutorial de configuração do Telegram

![Tutorial de configuração do Telegram](docs/screenshot-tutorial.png)

## Calendário

A tela de **Calendário** é a primeira ao abrir o app e fica no seu próprio grupo da barra lateral, separada dos lembretes:

- **Calendário → Mês**: grade mensal (começando na segunda-feira) com etiquetas de eventos em cada data. Clique em um dia para ver os eventos no painel lateral, dê um clique duplo no dia (ou use **Novo evento neste dia**) para criar um evento naquela data, clique no botão de mês/ano para abrir uma tabela seletora e ir direto a qualquer mês e ano, e use as setas ou **Hoje** para navegar. Ao mudar o ano, o rótulo do ano desliza e a grade desaparece/pisca brevemente para deixar a transição bem visível; clicar nas setas de ano dentro do seletor de mês também desliza/desaparece o rótulo do ano.
- **Calendário → Eventos**: gerencie seus próprios eventos — crie novos e edite ou exclua qualquer evento em **Meus eventos**.
- **Calendário → Calendários**: a caixa de importação/exportação fica no topo, seguida pelos calendários prontos. Importe ou exporte calendários de uma URL ou arquivo, ou ative e remova pacotes prontos. Seus próprios eventos ficam na aba **Eventos**.

### Eventos

Cada evento se repete **todo ano** no mês e dia dele, na hora e minuto programados:

- **Título**, **descrição** opcional e **imagem** opcional (PNG ou JPEG; imagens grandes são redimensionadas automaticamente para no máximo 900 px e guardadas dentro do seu arquivo de dados).
- **Eventos baseados na Páscoa** (data móvel) são suportados, por exemplo Domingo de Páscoa ou Páscoa + 60 dias. Ao editar um evento você pode trocá-lo para uma data fixa a qualquer momento.
- Quando chegam o dia e o horário programados, o app mostra um popup dentro do app (com imagem, título, data, hora e descrição), envia uma notificação nativa e traz a janela para frente. O botão **Abrir no calendário** vai direto para aquela data. Cada evento dispara uma vez por ano.
- Exemplo: um evento em 25 de dezembro às 09:00 com o título *Natal*, a descrição *Hoje é Natal. Feliz Natal!* e uma ilustração abre todo ano em 25 de dezembro às 09:00.

### Calendários prontos

| Calendário | Eventos |
| --- | --- |
| **Calendário Ocidental** | Ano Novo (1º de jan, 00:00), Dia de São Valentim (14 de fev, 09:00), Páscoa (móvel, 09:00), Halloween (31 de out, 09:00), Natal (25 de dez, 09:00) |
| **Feriados do Brasil** | Ano Novo, Páscoa, Tiradentes (21 de abr), Independência (7 de set), Nossa Senhora Aparecida (12 de out), Finados (2 de nov), Proclamação da República (15 de nov), Natal |

Na primeira execução da versão 1.3.0 (ou ao abrir dados antigos sem eventos de calendário), o Calendário Ocidental é ativado automaticamente. Cada pacote pode ser removido depois sem afetar os seus próprios eventos.

### Importar calendários

- **Da internet**: cole uma URL `http://` ou `https://` de um calendário JSON ou ICS. O app conecta com timeout de 10 segundos (25 segundos no total), aceita até 2 MB e nunca mostra a URL em mensagens de erro.
- **De um arquivo**: escolha um arquivo local `.json` ou `.ics`.
- Antes de importar, uma prévia mostra o nome do calendário, quantos eventos foram encontrados e quantos são novos; escolha **Mesclar com os atuais** (adiciona apenas eventos que ainda não estão no seu calendário, comparando pelo identificador) ou **Substituir todos os eventos**.

Formatos aceitos:

- **JSON** — um arquivo de calendário exportado pelo app ou um objeto flexível com um array `events`. Cada evento aceita `title` (ou `name`/`summary`), `description` (ou `notes`), `month` + `day`, ou `date` (`"MM-DD"`, `"YYYY-MM-DD"` ou `"DD/MM/YYYY"`), `hour`/`minute` (ou `time: "HH:MM"`), `easter_offset` e uma `image` opcional em data URL.
- **ICS** — entradas `VEVENT` com `SUMMARY`, `DESCRIPTION`, `DTSTART` e `RRULE`. Eventos anuais (ou sem `RRULE`) são importados; eventos de dia inteiro usam 09:00 por padrão. Eventos com outras frequências (como semanal) são ignorados. `X-WR-CALNAME` é usado como nome do calendário.

```json
{
  "name": "Meu calendário",
  "events": [
    {
      "title": "Aniversário da mãe",
      "description": "Ligar e desejar feliz aniversário!",
      "date": "05-12",
      "time": "09:00"
    },
    {
      "title": "Páscoa",
      "easter_offset": 0,
      "time": "09:00"
    }
  ]
}
```

### Exportar eventos do calendário

**Exportar meus eventos** na tela de Calendários grava um arquivo JSON legível que pode ser importado de novo pelo app ou editado à mão:

```json
{
  "app": "Memori",
  "format": 1,
  "kind": "calendar",
  "exported_at": "2026-12-19T18:00:00Z",
  "name": "Calendário",
  "events": [ ... ]
}
```

## Jogos grátis

A tela de **Jogos Grátis** fica no seu próprio grupo da barra lateral (**Jogos Grátis → Ofertas**) e segue a ideia dos bots de jogos grátis do Discord:

- **O que mostra**: jogos grátis ativos, ofertas de acesso antecipado e sorteios de chaves da **Epic Games**, **Steam**, **GOG** e outras lojas. As ofertas **Em breve** aparecem primeiro, seguidas de **Ofertas ativas**. Os cartões **Em breve** usam um estilo tingido e levemente apagado e mostram um botão **Em breve** desativado em vez de **Resgatar**. Cada cartão mostra a imagem de capa, a loja, o tipo de oferta, um selo **GRÁTIS** verde sólido, o valor original (quando disponível), datas de início/término, a descrição e, nas ofertas ativas, um botão **Resgatar** que abre a página da loja. O popup de alerta também exibe uma capa larga e o selo **GRÁTIS** verde.
- **Recurso online**: a tela de Jogos Grátis inclui um aviso explicando que funciona online — precisa de conexão com a internet para consultar as fontes do GamerPower e da Epic Games Store e carregar as imagens dos jogos, e enquanto o Memori estiver rodando as ofertas são verificadas automaticamente no intervalo definido nas Configurações.
- **Fontes**: [GamerPower](https://www.gamerpower.com/) (ofertas de PC, console e celular, acesso antecipado e sorteios de chaves) e o feed oficial de promoções gratuitas da **Epic Games Store**. Duplicados são unidos, dando preferência à entrada oficial da Epic, e se uma fonte falhar a outra ainda é exibida. As imagens de capa são carregadas em segundo plano pela URL da oferta, reduzidas para uma miniatura e mantidas apenas na memória.
- **Alertas e filtros**: ative **Alertas de jogos grátis** na tela de Jogos Grátis ou em **Configurações → Jogos grátis**. Escolha a plataforma (**Todas**, **PC**, **Console** ou **Celular**) e quais lojas incluir (**Epic Games**, **Steam**, **GOG**, **itch.io**, **STOVE**, **IndieGala**, **DRM-Free**, **Lenovo**, **PC** e **Mobile**); lojas desmarcadas ficam ocultas na lista e não geram alertas. A primeira verificação bem-sucedida registra as ofertas já ativas sem alertar; depois disso, cada nova oferta ativa que corresponde aos filtros alerta uma vez. Ofertas futuras aparecem na lista, mas só alertam quando ficam ativas. Desativar os alertas limpa os popups pendentes; ativar de novo registra as ofertas atuais em silêncio antes de alertar sobre novas.
- **Canais**: cada nova oferta mostra um popup e um toast dentro do app, envia uma notificação nativa do sistema e, se configurado, uma mensagem remota pelo Telegram/Discord. A janela é trazida para frente quando um alerta chega.
- **Verificações automáticas**: com os alertas ativos, as ofertas são verificadas no intervalo configurado (padrão de **15 minutos**, ajustável de **5 a 1440 minutos**, inclusive com o app na bandeja) e podem ser atualizadas manualmente em **Atualizar**. Abrir a tela também carrega as ofertas mesmo com os alertas desligados.
- **Estado local**: o estado de ativação, a marca de linha de base, o intervalo de verificação, os filtros de plataforma e lojas e a lista de ofertas já vistas (até 2000 ids) ficam em `reminders.json`; configurações não entram nos backups exportados. As imagens de capa ficam em cache apenas na memória e não são gravadas em disco nem nos backups.

## Como funciona

- **Ciclo**: cada lembrete guarda uma *âncora* (o momento da última conferência ou da criação) e um intervalo. O próximo vencimento é a âncora + intervalo. A barra de progresso mostra quanto do ciclo já passou.
- **Conferido**: ao clicar em **Conferido** (no cartão, no aviso dentro do app ou no botão da notificação do Windows), a âncora vira "agora", o contador de avisos do ciclo é zerado e a contagem regressiva começa de novo.
- **Avisos repetidos**: se o lembrete vencer e você ainda não tiver conferido, o app repete o aviso conforme o intervalo e o limite de repetições escolhidos. Ao atingir o limite, o lembrete continua marcado como **Vencido** até você conferir.
- **Pausar**: um lembrete pausado não dispara avisos nem aparece em *Vencidos*; a contagem continua de onde parou quando ele é retomado.

## Temas

Abra **Configurações → Tema do app** para escolher:

- **Escuro** (padrão) — inspirado no launcher da Epic Games: superfícies em carvão/quase preto, bordas discretas, texto branco e azul Epic como destaque.
- **Claro** — superfícies claras e de alto contraste com o mesmo azul de destaque.

O tema muda na hora em todo o app (cartões, modais, campos, toasts) e fica salvo em `reminders.json`. Arquivos de dados antigos sem configuração de tema passam a usar o tema Escuro.

## Idioma

O inglês é o padrão. Abra **Configurações → Idioma da interface** para escolher:

- English
- Português (Brasil)
- Español

A mudança é aplicada imediatamente em toda a interface, no menu da bandeja, nos toasts, nos botões das notificações do Windows e nos diálogos de arquivo. As datas e horas também seguem o idioma selecionado:

| Idioma | Exemplo |
| --- | --- |
| English | `Dec 17, 2026 at 2:30 PM` |
| Português (Brasil) | `17/12/2026 às 14:30` |
| Español | `17/12/2026 a las 14:30` |

Os formatos automáticos seguem o idioma acima. Você pode alterar a ordem da data e o formato de 12/24 horas em **Configurações → Calendário** (ou **Configurações → Todos → Calendário**), com uma prévia ao vivo.

## Notificações remotas

O Memori pode enviar uma mensagem de alerta sempre que um lembrete dispara (o primeiro aviso e cada repetição) para um ou para os dois canais abaixo. O envio acontece em uma thread em segundo plano, então a interface nunca trava.

> **Observação:** as notificações remotas são apenas de alerta (mão única). Marcar o lembrete como conferido continua sendo feito no app ou na notificação do sistema. O WhatsApp e o Signal não têm suporte — veja [WhatsApp](#whatsapp-sem-suporte) e [Signal](#signal-sem-suporte) abaixo e os cartões de explicação dentro do app em **Configurações → Notificações remotas**.

Cada cartão de notificação remota em **Configurações → Notificações remotas** tem o ícone do canal e um botão **Como configurar** que abre as mesmas instruções passo a passo abaixo, em inglês, português ou espanhol.

### Telegram

1. Abra o Telegram e pesquise por **BotFather**. Clique no verificado — ele é um bot oficial do Telegram que serve para usuários criarem bots.
2. Clique em **Start Bot**, digite `/newbot` e digite um nome para o seu bot.
3. Escolha o username do seu bot. Ele deve terminar em `bot` — por exemplo `tetris_bot`, `archivedbot` ou `WipedBot`. Com Telegram Premium você também pode usar `agent`, `ai`, `app` ou `game`.
4. Agora copie o **token do bot** que foi gerado.
5. Converse com o bot no privado, ou adicione-o a um grupo e digite `/start@nome_do_seu_bot` (usando o username do seu bot).
6. Abra o navegador e digite, trocando `SEU_TOKEN_AQUI` pelo token do seu bot:

   ```text
   https://api.telegram.org/botSEU_TOKEN_AQUI/getUpdates
   ```

7. Procure por `"chat":{"id":` na resposta — esse número é o **Chat ID**.
8. No Memori, abra **Configurações → Notificações remotas → Telegram**, ative, cole o **token do bot** e o **Chat ID** e clique em **Enviar teste**.

#### Formatos dos Chat IDs

| Tipo de chat | Formato do ID | Exemplo |
| --- | --- | --- |
| Chat privado | Número positivo | `123456789` |
| Grupo comum | Número negativo | `-987654321` |
| Supergrupo / Canal | Começa com `-100` | `-1001234567890` |

> **Por que não usar um token de bot compartilhado?** O Memori é um app desktop de código aberto, então um token do desenvolvedor embutido no programa poderia ser extraído e usado por qualquer pessoa (spam, limites de taxa, bloqueio do bot). Além disso, o Telegram exige que cada chat inicie o bot antes de receber mensagens, e um bot compartilhado precisaria de um servidor confiável para parear os usuários com segurança. Criar o seu próprio bot mantém as credenciais privadas e funciona sem servidor.

### Discord

1. Abra **Server Settings → Integrations → Create Webhook** (em algumas versões, **New Webhook**).
2. Dê um nome, escolha o canal e clique em **Copy Webhook URL** (parecida com `https://discord.com/api/webhooks/...`).
3. No Memori, abra **Configurações → Notificações remotas → Discord**, ative, cole a **URL do webhook** e clique em **Enviar teste**.

Somente URLs `https://` hospedadas em domínios do Discord (`discord.com`, `discordapp.com`, `ptb.discord.com`, `canary.discord.com`) são aceitas. As mensagens são cortadas para caber no limite de 2000 caracteres do Discord e as menções são desativadas.

### WhatsApp (sem suporte)

O WhatsApp não oferece uma API gratuita e aberta para contas pessoais. Mensagens automáticas oficiais exigem a **Plataforma WhatsApp Business (Meta)**, com conta comercial verificada e modelos de mensagem pagos. Bibliotecas não oficiais que conectam um número pessoal violam os termos do WhatsApp e podem levar ao banimento do número. Por isso, o Memori não inclui o WhatsApp.

### Signal (sem suporte)

O Signal não tem uma API oficial de bots para enviar mensagens automáticas. A única forma de automatizar uma conta do Signal é hospedar por conta própria uma ponte como o `signal-cli`, vinculada a um número de telefone, o que exige um computador ou servidor ligado o tempo todo e manutenção constante. Por isso, o Memori não inclui o Signal.

As duas explicações aparecem dentro das Configurações em inglês, português e espanhol, ao lado dos ícones do WhatsApp e do Signal.

### Credenciais e privacidade

- Tokens de bot, IDs de chat e URLs de webhook ficam salvos localmente em `reminders.json` no seu computador.
- As credenciais **não entram nos backups exportados**.
- Mensagens de erro exibidas na interface nunca incluem tokens ou URLs de webhook.

## Baixar e executar

Os executáveis de cada versão podem ser baixados na aba **Actions** (artefatos `memori-windows`, `memori-linux` e `memori-macos` gerados pelo workflow de build) ou compilados a partir do código-fonte.

### Windows

Requer Windows 10 ou 11. O executável é `memori.exe` e não precisa de instalação — coloque-o em qualquer pasta e execute. O ícone, os metadados e os recursos do Windows são embutidos no próprio `.exe`.

- As notificações usam o AppUserModelID `Kapie77.Memori` e o protocolo `reminders-check://` (mantido por compatibilidade com notificações existentes), registrados automaticamente em `HKCU\Software\Classes` na primeira execução (não pede privilégios de administrador).
- O botão **Conferido** do toast ativa `reminders-check://check/<id>`; o **Abrir** ativa `reminders-check://open`. Se o app estiver fechado, o Windows o inicia e a ação é aplicada assim que ele abre.
- Se você mover o executável para outra pasta, execute-o uma vez para atualizar o registro do protocolo e o caminho da inicialização automática.

### Linux

Requer Rust 1.92 ou mais recente e as bibliotecas de desenvolvimento gráfico (exemplo para Ubuntu/Debian):

```bash
sudo apt-get install -y build-essential pkg-config libx11-dev libxcb1-dev \
  libxkbcommon-dev libxkbcommon-x11-dev libgl1-mesa-dev libegl1-mesa-dev \
  libwayland-dev libxcursor-dev libxrandr-dev libxi-dev \
  libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev
cargo build --release
./target/release/memori
```

- A bandeja usa o backend **KSNI (StatusNotifierItem)** — funciona em KDE Plasma, GNOME com extensão de AppIndicator, Xfce, Cinnamon, entre outros. Se não houver bandeja disponível, o app abre com a janela visível normalmente.
- As notificações usam o serviço de notificações do ambiente desktop via D-Bus (`notify-rust`).

### macOS

Requer as ferramentas de linha de comando do Xcode (`xcode-select --install`):

```bash
cargo build --release
./target/release/memori
```

- O ícone fica na barra de menus; as notificações usam a Central de Notificações via `osascript`; o início automático usa um LaunchAgent.

### Compilando no Windows

Requer Rust 1.92+ com o toolchain MSVC (Visual Studio Build Tools com *Desenvolvimento para desktop com C++* e Windows SDK).

```powershell
git clone https://github.com/Kapie77/Reminders-Check.git
cd Reminders-Check
cargo build --release
.\target\release\memori.exe
```

O workflow em `.github/workflows/build.yml` compila e testa automaticamente nas três plataformas a cada push.

## Uso

### Bandeja e segundo plano

- Fechar a janela pelo **X** esconde o app na bandeja (pode ser desligado em **Configurações → Continuar em segundo plano ao fechar**). Na primeira vez, uma notificação explica que ele continua rodando.
- Para encerrar de verdade, clique com o botão direito no ícone da bandeja e escolha **Sair**.
- Para reabrir, clique no ícone ou simplesmente execute o app de novo: a instância em segundo plano traz a janela para frente.
- Com **Iniciar com o computador** ligado (padrão), o app é iniciado com o argumento `--minimized` e já começa escondido na bandeja. A cada execução, o caminho do executável no item de inicialização é atualizado, então mover o app não quebra o início automático.

### Iniciar automaticamente com o sistema

Ativado por padrão em **Configurações → Iniciar com o computador**:

| Sistema | Mecanismo |
| --- | --- |
| Windows | Valor `Memori` em `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` com `--minimized` (um item `Reminders Check` existente é migrado automaticamente) |
| Linux | Arquivo `.desktop` em `~/.config/autostart` (XDG Autostart) |
| macOS | LaunchAgent em `~/Library/LaunchAgents` |

### Backup e restauração

Em **Exportar backup**, o app sugere um nome como `memori-backup-2026-12-19.json` e grava todos os lembretes **e eventos do calendário** em JSON legível. Em **Importar backup**, escolha o arquivo e como aplicar:

- **Mesclar com os atuais**: adiciona apenas lembretes e eventos do calendário que ainda não existem na sua lista (comparando pelo identificador) e informa quantos são novos.
- **Substituir todos os lembretes e eventos**: apaga os lembretes e eventos do calendário atuais e usa somente o conteúdo do backup.

O formato do backup é:

```json
{
  "app": "Memori",
  "format": 3,
  "exported_at": "2026-12-19T18:00:00Z",
  "reminders": [ ... ],
  "calendar_events": [ ... ],
  "notification_sounds": { ... }
}
```

A importação também aceita backups antigos dos formatos 1 e 2, backups exportados com o nome antigo Reminders Check, um arquivo de dados do app ou uma lista simples de lembretes. Configurações e credenciais de notificações remotas não fazem parte dos backups, exceto os áudios próprios dos sons de lembrete/calendário (embutidos em `notification_sounds`) e dos eventos (embutidos em cada evento como `sound_custom_data`). A exportação de calendário na tela **Calendários** também embute os áudios próprios dos eventos.

### Onde ficam os dados

| Sistema | Arquivo |
| --- | --- |
| Windows | `%APPDATA%\Kapie77\RemindersCheck\data\reminders.json` |
| Linux | `~/.local/share/reminderscheck/reminders.json` (ou `$XDG_DATA_HOME/reminderscheck/reminders.json`) |
| macOS | `~/Library/Application Support/com.Kapie77.RemindersCheck/reminders.json` |

Os nomes das pastas mantêm os identificadores originais `RemindersCheck`/`reminderscheck` para preservar os dados existentes após a renomeação para Memori.

O arquivo é gravado de forma atômica. Se estiver corrompido, ele é preservado como `reminders.corrupted-AAAAMMDD-HHMMSS.json` e o app inicia avisando, sem perder o arquivo original.

## Estrutura do projeto

```
src/
  main.rs      ponto de entrada, argumentos (--minimized), instância única
  app.rs       interface egui, tela do calendário, lógica de avisos, modais, backup, configurações
  model.rs     modelo de dados (lembrete, intervalo, ciclo, eventos do calendário, configurações)
  calendar.rs  calendário anual: pacotes prontos, imagens, importação JSON/ICS/URL, exportação
  freegames.rs jogos grátis: feeds GamerPower e Epic Games Store, capas, filtragem, deduplicação, alertas
  storage.rs   persistência local, exportação e importação de backups
  i18n.rs      traduções (English, Português do Brasil, Español)
  remote.rs    envio de notificações para Telegram e Discord
  notify.rs    notificações nativas por sistema operacional
  tray.rs      ícone e menu da bandeja do sistema
  instance.rs  instância única e ativação pelo protocolo reminders-check://
  autostart.rs início automático com o sistema
  theme.rs     paletas (escura inspirada na Epic e clara), fontes (Inter) e estilo visual
  widgets.rs   componentes de interface desenhados sob medida
assets/
  icon.png, icon.ico, fonts/ (Inter, licença SIL OFL em fonts/OFL.txt)
  channels/    ícones do WhatsApp, Signal, Telegram e Discord
  icons/       ícones das marcas GitHub, Epic Games, Steam, GOG e itch.io
  calendar/    ilustrações dos calendários prontos
docs/          capturas de tela usadas neste README
build.rs       ícone e metadados do executável no Windows
```

## Testes

```bash
cargo test
```

Os testes cobrem o cálculo de ciclos e meses (inclusive fim de mês), repetição de avisos até o limite, reset do ciclo ao conferir, serialização dos dados, gravação/leitura em disco, backup corrompido, exportação/importação (incluindo eventos do calendário), o protocolo de ativação, a internacionalização (datas, plurais, frases), os padrões das configurações, os envios/erros de Telegram e Discord (contra um servidor HTTP simulado local), o calendário (datas da Páscoa, anos bissextos, disparo anual, calendários prontos e remoção de duplicados, leitura de JSON/ICS, exportação/importação de calendário e imagens em data URL) e os jogos grátis (leitura do GamerPower e da Epic Games Store, filtragem, junção e remoção de duplicados, extração e preferência de imagens de capa, decodificação de miniaturas, comportamento de linha de base/alerta único, limpeza da lista de vistos e validação de URLs).

## Licença

Copyright (C) 2026 Kapie77.

Este projeto é software livre distribuído sob a **GNU General Public License v3.0 ou posterior** (`GPL-3.0-or-later`). Veja [LICENSE](LICENSE) para o texto completo.

A fonte [Inter](https://rsms.me/inter/), incluída em `assets/fonts/`, é licenciada sob a SIL Open Font License 1.1 (veja `assets/fonts/OFL.txt`).

---

[Read this documentation in English](README.md)
