# Experimentos de CPU no Atlantic

As opções abaixo são experimentais e iniciam desligadas. Compile o launcher e o runtime da mesma revisão antes de testar. Feche o launcher já aberto para que uma nova instância receba as variáveis.

As opções adicionais `LARP_DSTORAGE_YIELD_TRANSLATION=1` e `LARP_DSTORAGE_ZLIB_PARTIAL_RECLAIM=1` também são experimentais. A primeira adia temporariamente leituras auxiliares não urgentes durante uma espera de tradução. A segunda reduz parcialmente o cache zlib sob pressão de RAM. Mantenha ambas em `0` nas comparações de prioridade e descritores. Avalie cada uma em uma passagem separada após validar a build e confira o estado efetivo em `victory.log`. A política integral `LARP_DSTORAGE_ZLIB_RECLAIM` tem precedência quando ativada.

No PowerShell, entre na pasta que contém `vodka-continued-launcher.exe`. Execute um único bloco por vez, sem fechar o PowerShell enquanto usa o launcher.

Controle, com ambas as opções desligadas:

```powershell
$env:LARP_THIN_EARLY_TAIL = '0'
$env:LARP_DESCRIPTOR_GROUP_READ = '0'
$env:LARP_DSTORAGE_YIELD_TRANSLATION = '0'
$env:LARP_DSTORAGE_ZLIB_PARTIAL_RECLAIM = '0'
.\vodka-continued-launcher.exe
```

Prioridade antecipada para a lista que bloqueia o envio:

```powershell
$env:LARP_THIN_EARLY_TAIL = '1'
$env:LARP_DESCRIPTOR_GROUP_READ = '0'
$env:LARP_DSTORAGE_YIELD_TRANSLATION = '0'
$env:LARP_DSTORAGE_ZLIB_PARTIAL_RECLAIM = '0'
.\vodka-continued-launcher.exe
```

Leitura agrupada de descritores:

```powershell
$env:LARP_THIN_EARLY_TAIL = '0'
$env:LARP_DESCRIPTOR_GROUP_READ = '1'
$env:LARP_DSTORAGE_YIELD_TRANSLATION = '0'
$env:LARP_DSTORAGE_ZLIB_PARTIAL_RECLAIM = '0'
.\vodka-continued-launcher.exe
```

Streaming com preferência à tradução:

```powershell
$env:LARP_THIN_EARLY_TAIL = '0'
$env:LARP_DESCRIPTOR_GROUP_READ = '0'
$env:LARP_DSTORAGE_YIELD_TRANSLATION = '1'
$env:LARP_DSTORAGE_ZLIB_PARTIAL_RECLAIM = '0'
.\vodka-continued-launcher.exe
```

Descarte parcial do cache zlib:

```powershell
$env:LARP_THIN_EARLY_TAIL = '0'
$env:LARP_DESCRIPTOR_GROUP_READ = '0'
$env:LARP_DSTORAGE_YIELD_TRANSLATION = '0'
$env:LARP_DSTORAGE_ZLIB_RECLAIM = '0'
$env:LARP_DSTORAGE_ZLIB_PARTIAL_RECLAIM = '1'
.\vodka-continued-launcher.exe
```

No benchmark, mantenha a mesma rota, opções gráficas, aquecimento e quantidades de threads em todas as condições. Desligue o rastreamento de CPU e a comparação automática de experimentos. Antes de repetir com outra condição, feche completamente o launcher e execute o bloco correspondente. As variáveis alteradas nesse PowerShell não são permanentes.

O relatório de cada passagem registra o pedido e o estado efetivo da prioridade antecipada e da leitura agrupada, as threads de renderização e tradução, a CPU e a memória durante o percurso. A prioridade antecipada também registra oportunidades e concessões. Para as opções de streaming e cache zlib, confira o estado em `victory.log`. Um valor ausente ou uma opção não confirmada impede concluir que o experimento foi aplicado. A leitura agrupada exige as faixas agrupadas de descritores e é desativada pelo modo de leitura de passagem única.

Compare FPS médio, 1% low, p99 e os intervalos acima de 50 e 100 ms. Faça pelo menos uma passagem aquecida por condição para triagem e repita as condições promissoras em ordem alternada. Verifique a imagem em sessões separadas. Uma diferença em uma única passagem não comprova ganho.
