# CAIPIRINHA 1.0.5 | Atlantic · XIzwUV

**Prioridade para o próximo teste** — medir o efeito de reduzir de seis para cinco as threads de tradução. O tempo gasto priorizando os lotes foi pequeno. A maior parte do tempo dos envios lentos foi de espera.

## Resultado

Passagem completa de 300,1 s após aquecimento, Series S, DLSS Ultra Performance (640×368 para 1920×1080), sem geração de quadros, VSync ou limite de FPS. Rastreamento de CPU ligado, lotes experimentais desligados, cache de 128 MiB. O rastreamento tem custo e esta passagem não deve entrar na média de desempenho.

| Indicador | Medição |
| --- | ---: |
| FPS médio / 1% low | 24,40 / 14,86 |
| Tempo de quadro p50 / p95 / p99 | 40,62 / 52,27 / 60,72 ms |
| Intervalos acima de 50 ms / 100 ms | 608 / 1 entre 7.321 |
| Maior intervalo | 109,0 ms |
| CPU média do sistema durante o voo | 99,99% |
| CPU dos processos do benchmark durante o voo | 11,27 de 12 processadores lógicos equivalentes |
| RAM livre mínima / pico residente do jogo | 628 / 9.956 MiB |
| Pico de VRAM / orçamento inicial da captura | 4.731 / 11.293 MiB |
| Atividade média estimada das filas da GPU | 77,9% |

## Onde investigar

Dos 3.100 envios de pelo menos 10 ms da sessão, aproximadamente 2.977 ocorreram no voo. A thread 25108 fez todos esses envios. Dos 34,93 s acumulados neles, 29,73 s foram gastos aguardando comandos (85,1%), 4,97 s em execução local e 0,028 s na priorização e notificação. A espera específica por outra submissão registrou zero. A espera inclui o tempo até a thread voltar a executar. O log não distingue integralmente atraso de escalonamento de trabalho ainda em curso.

Em 38 dos 39 alertas de quadro lento do voo, o caminho de tradução acumulou pelo menos 10 ms. A exceção foi o pior quadro, com 68,1 ms de espera pela GPU e 2,6 ms no caminho de tradução. A atividade das filas não mede diretamente o uso físico da GPU.

A RAM entrou em estado crítico às 22:15:10 UTC. O p99 passou de 56,45 ms no terceiro quarto para 66,63 ms no último. As cenas também mudaram. A captura não demonstra paginação nem estabelece a RAM como causa dos picos.

## Próxima comparação

Manter a mesma build, rota e gráficos. Desligar o rastreamento, manter os lotes experimentais desligados e o cache em 128 MiB. Comparar o padrão de seis threads com cinco usando `LARP_THIN_THREADS=5`. Confirmar `threads=5` na linha `deferred lists: list calls` de `victory.log`. Fazer um aquecimento e três medições por condição. Comparar medianas de FPS, p99 e quadros acima de 50 ms por minuto. Verificar a imagem separadamente. Se reduzir as threads aumentar a espera ou piorar a fluidez, manter seis.

Em seguida, comparar 128 e 64 MiB mantendo fixa a contagem de threads. Conferir se o limite reduzido esteve ativo durante o voo e se recusou devoluções ao cache.

## Método

Dados de `run.json`, `frames.csv`, `resources.json`, `victory.log` e `vram-observed.json`. O 1% low é 1.000 dividido pela média dos 74 maiores intervalos em milissegundos. Os quatro trechos do CSV somam exatamente os 7.321 intervalos do resumo. Os horários do log foram alinhados ao relógio QPC pela diferença mediana nas linhas de telemetria. Os tempos de espera não equivalem a ganhos recuperáveis de FPS.
