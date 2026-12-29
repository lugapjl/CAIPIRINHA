# CAIPIRINHA 1.0.5 | Comparação A, B e C

**A versão nova ainda não demonstrou ganho.** O teste de 64 MiB ficou pendente. Em C, o arquivo `victory.log` registrou `read_return_limit_mb=128` inclusive nas leituras de pressão crítica.

As três capturas de 26/12/2026 usaram Atlantic, Series S, DLSS Ultra Performance (640×368 para 1920×1080), texturas completas, sem geração de quadros, VSync, limite de FPS ou controle adaptativo.

| Captura | Build | Aquecimento registrado | Duração | FPS da captura |
| --- | --- | --- | ---: | ---: |
| A | c9ba169 | Sim, repetição 3 | 300 s | 25,65 |
| B | f7c06d6 | Sim, repetição 1 | 212,7 s, falha de coleta | 24,65 |
| C | f7c06d6 | Não, repetição 1 | 300 s | 24,81 |

B parou com `Windows load counters stopped responding` em `run.json`. O erro se refere à coleta. B e C têm o mesmo hash de executável. A causa de C permanecer em 128 MiB não aparece nos arquivos.

## Primeiros 200 segundos de voo

| Captura | FPS médio | 1% low | p95 | p99 | Quadros >50 ms | >100 ms | RAM disponível mínima |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| A | 25,29 | 15,16 | 50,24 ms | 56,69 ms | 266 | 2 | 374 MiB |
| B | 24,64 | 15,14 | 51,09 ms | 57,89 ms | 310 | 1 | 717 MiB |
| C | 24,41 | 14,80 | 51,40 ms | 58,68 ms | 354 | 1 | 306 MiB |

Dados de `frames.csv` até 200 s, descartando o primeiro intervalo vazio. O 1% low é 1.000 dividido pela média em ms do 1% de intervalos mais longos, arredondando a quantidade para cima. Os percentis usam a posição arredondada para cima. A RAM é a disponível no sistema segundo `resources.json`, alinhada pelo relógio QPC. O uso médio de CPU do sistema ficou entre 99,94% e 100% nessa janela.

B ficou 2,6% abaixo de A e teve 44 quadros a mais acima de 50 ms. A diferença entre as capturas isoladas não basta para atribuir regressão ao código. A média das três passagens anteriores de A foi 25,10 FPS, com variação de 24,66 a 25,65 FPS.

## Próxima comparação

1. Priorizar a falha dos contadores em B. Comparar três passagens completas e aquecidas por versão, alternando a ordem e mantendo os gráficos iguais. Guardar todas as repetições.
2. Para C, fechar o launcher por completo e abri-lo na mesma janela do PowerShell após definir `$env:LARP_MIPS_CRITICAL_POOL_MB = "64"`. Confirmar no primeiro trecho crítico de `victory.log` que o limite mudou para 64 antes de repetir. Se continuar em 128, investigar a passagem da variável até o runtime.
3. Comparar a mediana de FPS, p99, quadros acima de 50 e 100 ms por minuto e RAM disponível. Conferir texturas e movimento em sessão separada. Manter o limite padrão até confirmar benefício.
