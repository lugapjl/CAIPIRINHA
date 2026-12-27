# VIdra | Comparação de CPU, RAM e streaming

Use a mesma compilação para todas as séries. A opção **3** do `VIdra-Manager.bat` gera o launcher e o runtime juntos. Extraia o pacote em uma pasta limpa, separada da instalação atual. Os ajustes na tela de benchmark só se aplicam às execuções iniciadas por ela.

## Primeira comparação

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
