# CAIPIRINHA | Comparação de CPU, RAM e streaming

Para validar a gravação no Windows, ative a comparação automática, selecione somente **Agrupar varreduras das filas** e use uma passagem por cenário. Verifique se o controle e o experimento terminaram. Uma falha de acesso ao trocar `run.tmp` por `run.json` permite uma nova tentativa automática. Preserve também a pasta da tentativa que falhou.

Nesta versão, a opção testa em conjunto o agrupamento das varreduras e a seleção direta quando resta uma única tarefa disponível. O contador de varreduras evitadas mede apenas o agrupamento. Para avaliar desempenho, use três pares completos com as mesmas configurações e compare FPS real, 1% low e tempo de quadro p99. No `VIdra.md`, a espera por dependências já faz parte da espera bloqueada. Evite somá-las.

Use a mesma compilação para todas as séries. A opção **3** do `VIdra-Manager.bat` gera o launcher e o runtime juntos. Extraia o pacote em uma pasta limpa, separada da instalação atual. Os ajustes na tela de benchmark só se aplicam às execuções iniciadas por ela.

## Teste do agendador de filas

Compile o launcher e o runtime juntos pela opção **3**. Em **Sistema → Benchmark**, use Atlantic, Series S, 1920×1080, DLSS Balanced, 6 threads, FPS livre, geração de quadros, VSync e Reflex desligados. Remova as variantes gráficas e desligue o rastreamento. Ative a comparação automática, o aquecimento e três repetições. Marque apenas **Agrupar varreduras das filas**. São oito passagens previstas, incluindo dois aquecimentos. Deixe `LARP_OPT_RELEASE_HELD` desativado, pois ele tem prioridade sobre este experimento.

Abra o último `Comparacao.md` e confira a seção **Filas durante o percurso** dos arquivos `VIdra.md`. Compare os tempos por quadro das rodadas correspondentes. Zero pedidos agrupados indica que o teste não evitou varreduras no intervalo observado. A espera por RELEASING soma várias threads. O tempo de processamento cobre o trabalho de liberação protegido pelo bloqueio. Tradução inclui trabalho local e espera. Esses tempos podem se sobrepor.

Para conferir a imagem, feche o launcher, defina `$env:LARP_QUEUE_SCHEDULER = '1'` no PowerShell e abra o launcher nesse terminal. Repita com `'0'` na mesma cena. Confira movimento, sombras, reflexos, carregamento de texturas e encerramento do jogo. Feche o terminal ao concluir.

## Comparação automática de CPU e streaming

1. Em **Sistema → Benchmark**, escolha **Atlantic**, Series S, 1920×1080, DLSS Balanced e **6 threads**. Mantenha texturas completas, VSync e Reflex desligados e FPS sem limite. Feche programas de captura. Mantenha a janela do jogo em foco.
2. Remova as variantes gráficas e desligue o rastreamento. Marque **Comparar experimentos automaticamente**, **Execução de aquecimento** e **3 repetições**.
3. Marque somente **CPU · antecipar a tradução de listas longas**, **CPU · ignorar posições de descritores sem uso** e **Streaming · reutilizar buffers de descompressão**. Inicie o benchmark uma vez.
4. O launcher executa o controle e as três opções isoladamente. São 16 execuções contando os quatro aquecimentos. Em uma rota de cinco minutos, reserve pelo menos 80 minutos, mais o tempo de carregamento e eventuais novas tentativas. Para uma série mais curta, selecione somente uma opção. Serão oito execuções.
5. Ao terminar, abra a pasta da passagem mais recente e consulte **Comparacao.md**. Cada pasta guarda a comparação acumulada até aquele momento. O relatório mostra a mediana do FPS, 1% low, p99 e picos por minuto. A variação usa a mediana das diferenças percentuais de FPS entre repetições de mesmo número e só aparece com a série completa.

Se os contadores do Windows pararem durante a captura, o launcher guarda os dados parciais e tenta a passagem mais uma vez. Uma segunda falha no aquecimento interrompe a série. Uma segunda falha de contadores durante uma medição deixa a série incompleta e o launcher continua as outras passagens. Não use passagens incompletas para estimar ganho.

Confira também `VIdra.md`. Posições de descritores ignoradas medem verificações evitadas, sem indicar quantos milissegundos foram economizados. Uma opção com zero ações registradas merece nova avaliação em outro trecho do jogo.

## Como conferir no jogo

Em **Configurações → Avançado → Desempenho experimental ao jogar**, ligue somente a opção que deseja conferir e inicie o jogo. A máscara de descritores corresponde à opção de ignorar posições sem uso. Confira luzes, reflexos, sombras, texturas e objetos em movimento. Se houver artefatos, desligue a opção e reinicie. **Padrão** respeita as variáveis de ambiente manuais. O benchmark usa suas próprias escolhas.

## Comparação manual

Para testar a antecipação de listas longas na rota Atlantic, faça duas séries com DLSS Balanced, 6 threads, aquecimento e três repetições. Na primeira, deixe todos os experimentos desligados. Na segunda, ligue apenas **CPU · antecipar a tradução de listas longas**. Desative o rastreamento nas duas séries. Mantenha os demais ajustes iguais. Essa comparação é independente das séries A a D abaixo.

Confira **Listas longas antecipadas** em `VIdra.md`. O contador registra as escolhas da nova regra entre a primeira e a última amostra do percurso. Zero indica que a regra não entrou em ação nesse intervalo. Compare as medianas de FPS, 1% low, p99 e quadros acima de 50 ms. Verifique se texturas e objetos aparecem no momento esperado em uma sessão separada.

1. Em **Sistema → Benchmark**, escolha **Atlantic**. A opção **Atlantic Coast** usa outra rota.
2. Mantenha o perfil Series S, saída em 1920×1080, DLSS Ultra Performance, texturas completas, VSync, Reflex e suavização do ritmo de quadros desligados. Ative **FPS sem limite**. O benchmark já desliga a geração de quadros.
3. Selecione **6** em **Threads de tradução de comandos** para fixar o número usado no controle. Use as configurações atuais sem variantes. Mantenha o mesmo cache de shaders, feche gravações e evite tirar o foco do jogo.
4. Para investigar os picos, faça uma passagem separada com **Registrar threads de CPU e envios lentos** ligado. Deixe os experimentos desligados. Confira `VIdra.md` e a seção `frame_context` em `resources.json`. A instrumentação detalhada pode afetar os tempos.
5. Desligue o rastreamento. Ative **Execução de aquecimento** e selecione **3** repetições por série. Comece pelas séries A e B.

| Série | Única diferença em relação a A | O que verificar no relatório |
| --- | --- | --- |
| A | Todos os experimentos desligados | 6 de 6 threads, cache de 128 MiB |
| B | CPU · antecipar tarefas curtas de tradução | Tarefas curtas antecipadas e variação dos quadros acima de 50 ms |
| C | RAM · liberar buffers ociosos sob pressão crítica | Amostras críticas, bytes liberados e buffers sem acerto |
| D | Streaming · reutilizar buffers de descompressão | Alocações reutilizadas, tempo de descompressão e falhas |

Em C e D, desligue o experimento anterior. Mantenha **lotes pequenos** e **cache de 64 MiB** desligados em todas as séries desta tabela. Para comparar cinco threads, repita A mudando somente o número de threads.

## Como interpretar

- Compare a mediana das três passagens de cada série para FPS médio, 1% low, p99 e quadros acima de 50 e 100 ms por minuto. Para converter a contagem em taxa, multiplique por 60 e divida pela duração em segundos.
- Se uma diferença for pequena ou inconsistente, repita na ordem inversa, B antes de A, com o mesmo aquecimento. Verifique se algum ganho na média veio junto de piora nos picos.
- Uma opção ativa com zero ações durante a captura pode ter atuado só no carregamento. O traço indica ausência de leitura. O total de bytes liberados ou reutilizados ao longo da rota pode contar o mesmo espaço várias vezes.
- As faltas de página incluem as resolvidas em RAM. Parte das leituras pode vir do cache do Windows. Os tempos de espera por tradução podem estar incluídos no tempo total de tradução.
- Faça uma verificação visual separada da medição. Confira se texturas, objetos e sombras aparecem no mesmo momento ao repetir o trajeto. Investigue qualquer falha de leitura ou mudança visual antes de manter o ajuste.

Em **Histórico → Detalhes**, abra a pasta de cada passagem. Para analisar a série, compacte as pastas completas das passagens medidas e do diagnóstico, preservando `VIdra.md`, `resources.json`, `vodka.json` e a subpasta do VIrage com `run.json`, `victory.log` e `frames.csv`. Guarde os arquivos localmente e confira os caminhos pessoais presentes nos logs antes de compartilhar.
