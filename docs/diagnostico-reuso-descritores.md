# Diagnóstico de igualdade de descritores

> Registro histórico. A instrumentação descrita abaixo foi removida do runtime durante a preparação do próximo release. Os dados de sessões anteriores continuam úteis para análise; o comando não ativa essa medição em builds posteriores à remoção.

Essa medição não reutiliza descritores. Cada captura é lida pelo caminho normal antes da comparação. É uma investigação, não um teste de desempenho nem prova de que reutilizar conteúdo seria seguro.

Compile runtime e launcher da mesma revisão. Feche completamente o launcher antes de iniciar uma nova sessão. Na pasta do launcher, abra o PowerShell e rode:

```powershell
$env:LARP_LOG_DESCRIPTOR_REUSE_PROBE = '1'
$env:LARP_LOG_BENCHMARK = '1'
.\vodka-continued-launcher.exe
```

Execute uma passagem do benchmark desejado e envie a pasta ou ZIP completo, incluindo `run.json` e `victory.log`. O launcher também define `LARP_LOG_BENCHMARK` no benchmark. Sem essa variável, a medição não é ativada. Para desligar, feche o launcher e use uma nova janela do PowerShell sem essas variáveis. Os números de FPS dessa sessão não são comparáveis com uma build de pontuação, pois o diagnóstico faz trabalho extra.

Procure a linha `descriptor reuse probe active (diagnostic only)` e as linhas `benchmark: descriptor reuse probe` no `victory.log`. Elas usam QPC e valores cumulativos desde o início do processo. A análise deve calcular a diferença entre amostras dentro da janela de voo de `run.json`, nunca usar o último número como se fosse só do percurso. Reinícios produzem novos contadores.

- `sampled`: uma de cada 64 capturas candidatas por thread, não o total real.
- `ineligible`: amostras vazias, inválidas ou com mais de 128 registros.
- `compared`: amostras elegíveis para as quais havia, no cache diagnóstico local à mesma thread, outra captura do mesmo endereço e das mesmas posições na mesma ordem.
- `equal_tables`: comparações em que todos os registros foram iguais.
- `compared_records` e `equal_records`: quantidade de registros comparados e iguais nessas comparações.
- `evicted`: amostras que substituíram uma entrada de diagnóstico com chave diferente na mesma posição da tabela limitada.

O diagnóstico cobre apenas capturas completas de tabelas transitórias inteiramente dentro do heap; capturas esparsas, persistentes e metades adicionais não entram. Cada thread guarda até 1.024 capturas de até 128 registros, distribuídas em 256 conjuntos de quatro posições; um conjunto cheio usa substituição circular. O armazenamento é alocado sob demanda e pode consumir alguns megabytes por thread. Amostragem, colisões, concorrência, alterações entre amostras, ABA e reutilização de endereços podem alterar o resultado. Registros iguais não provam que se possa evitar a leitura, nem que recursos, gerações ou sincronização continuem válidos. `compared=0` significa que não houve comparação possível, não que todas as tabelas eram diferentes. Não extrapolar os valores para todas as capturas nem para ganho de FPS. Compare `evicted` e `compared` com `sampled`: muitas substituições e poucas comparações continuam indicando cobertura insuficiente.
