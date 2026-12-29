# CAIPIRINHA — próximo release (rascunho)

Esta versão atualiza o nome e a logo visíveis do launcher, dos executáveis, atalhos e overlays. Os nomes internos continuam iguais para preservar compatibilidade.

> **Ainda não publicado.** Esta é uma preparação baseada na `main` desde a tag `vidra-1.0.5`. A versão, a revisão visual, a compilação e a validação do pacote permanecem pendentes.

## Launcher e overlays

- Visual escuro com painéis retangulares e atualização dos overlays de desempenho e configurações.
- Tela inicial com saudação por horário, mensagens em 15 idiomas, ilustração de caipirinha e atalhos para gráficos, benchmark e sistema.
- Ajustes no alinhamento dos painéis e na apresentação das predefinições gráficas. A aparência final ainda será revisada.

## Benchmark e diagnóstico

- Opções não comprovadas e comparação automática de experimentos ocultas na tela de benchmark. Aquecimento, repetições, variantes gráficas e rastreamento de CPU continuam disponíveis.
- Ampliação dos relatórios de CPU, memória, streaming e tempo de quadro, com registro de configurações e exclusão de capturas inadequadas. Ocupação estimada de filas não equivale a utilização de hardware da GPU.
- Corrigida a localização de mensagens internas antigas e do aviso de pacote de shaders ausente. O contraste do gradiente do tema padrão foi ajustado.

## Runtime e resultados

- Esta branch contém experimentos opcionais de tradução, memória e streaming introduzidos após 1.0.5. Eles **não são ganhos de FPS comprovados**. As opções avançadas de jogo e configurações salvas ainda podem ativá-los; sua remoção segura precisa tratar migração e validação.
- As capturas de referência em Atlantic com Series S e 1080p registraram médias de 24,24 FPS com DLSS Balanced e 25,10 FPS com Ultra Performance no hardware testado. Os resultados não garantem desempenho em outras máquinas.
- Os dados e procedimentos estão documentados em [comparacao-abc.md](docs/comparacao-abc.md) e [roteiro-benchmark.md](docs/roteiro-benchmark.md). O código adicional de planejamento de pipelines e outros experimentos continuam na branch de desenvolvimento e não estão nesta `main`.

## Pendências antes de publicar

- Revisar o visual e validar launcher, overlays e jogo após compilar a versão final.
- Revisar os experimentos restantes e migrar configurações antigas antes de ocultar ou remover opções que ainda possam estar ativas.
- Resolver a falha de acesso negado ao remover `virage.dll` e as traduções ausentes apontadas pela suíte de catálogos.
- Gerar e conferir o pacote e os checksums. Nenhuma tag ou publicação de release foi criada nesta preparação.

O VIdra é uma continuação independente do VODKA original, baseada no VODKA Continued e na fundação LARP. O projeto não inclui arquivos do jogo.
