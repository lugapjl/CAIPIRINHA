# Investigação: releituras de descritores

## Conclusão

Ainda não há prova de cobertura de todas as escritas nem medida da fração de registros que um novo cache poderia reutilizar. Não ativar um cache baseado apenas na notificação de preenchimento. O modelo em `scripts/evidence/descriptor_guard_study.rs` demonstra uma trava sintética, não uma integração ao runtime.

## Ciclo e caminhos observados

- O detour das duas funções conhecidas de preenchimento transitório chama a função original antes de `tablefill::filled`. O aviso é local à thread, contém endereço e layout, mantém apenas a última nota e é consumido pela vinculação. Ele não protege o período da escrita.
- `bind_table` copia a descrição para a fila de tradução; `set_table_noted` invalida listas transitórias sobrepostas conhecidas, inclusive entre pontos gráficos e computação. A documentação de thin lists pressupõe que os dados da lista permanecem válidos até a execução. Isso não comprova, por si, todas as condições de concorrência entre listas e reutilizações de endereço.
- `descriptor::write_words_in_table` usa a proteção por stripe e publica alteração em tabelas persistentes. `copy_simple` cobre as escritas por stripe e notifica tabelas persistentes sobrepostas; `copy` delega aos intervalos correspondentes. Contadores de stripe não acompanham diretamente o preenchimento do jogo.
- O caminho de devolução de slots do jogo usa `slotfree` e suas próprias garantias de retenção; uma proteção nova precisa avaliar a identidade e o ciclo de vida do endereço, não só o conteúdo.
- Reescritas globais de tabelas persistentes usam `table_writing` e travas por tabela e thread durante a reescrita. Isso não é uma trava universal para preenchimentos transitórios. Outras escritas do port protegidas por stripe precisam permanecer cobertas.
- A disponibilidade dos dois hooks depende da identificação da build e da instalação dos detours. O código documenta os caminhos esperados para a build reconhecida; a busca no código-fonte do port não prova que não existam outros stores no binário do jogo.

## Evidência disponível

No controle Atlantic `run-dWQZqZ`, o relatório registra 562.415.192 posições processadas durante a janela de diagnóstico e 7.712 apresentações na passagem. São cerca de 72.927 posições por apresentação, como razão aproximada de dois contadores distintos. Uma posição pode ser contada repetidamente; não representa descritores únicos nem oportunidade de cache. O relatório confirma o modo de tabelas transitórias `reuse`.

O campo `eligible_slots` da mesma passagem é 534.357.267. Ele indica elegibilidade para **leitura agrupada de posições consecutivas**, não registros inalterados ou reaproveitáveis. O cache transitório existente compara conteúdo depois da captura; seu modo `probe` registra acertos, mas isso não mede diretamente o potencial de dispensar a própria captura nem representa o desempenho normal. Os logs da série examinada não fornecem uma taxa válida de acertos para esse novo objetivo.

## Próxima prova necessária

Traçar cada escrita do binário suportado e os pontos de publicação da lista, incluindo preenchimentos simultâneos, alias parcial, nova geração no mesmo endereço, libertação e reutilização, e reescrita persistente. Verificar falha parcial dos hooks e fallback conservador. Um candidato deve manter o leitor protegido até deixar de usar o snapshot ou demonstrar protocolo equivalente, sem perder invalidações de recursos e de posições staged.

Antes de instalar travas no hot path, uma instrumentação diagnóstica precisa medir por passagem a quantidade de capturas candidatas, comparações de igualdade, invalidações e distribuições de tamanho; deve preservar a leitura atual e não influenciar a pontuação. Comparar o custo da instrumentação com um controle e validar o resultado visual em sessão separada. Sem esses dados não existe estimativa responsável de ganho em FPS.
