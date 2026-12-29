# CAIPIRINHA — próximo release (rascunho)

A nova identidade visual usa uma rodela de limão prateada no launcher, nos atalhos, nos executáveis e nos overlays. Os caminhos dos saves e os nomes dos executáveis continuam iguais.

> **Não publicar ainda.** Este documento reúne alterações desde a tag `vidra-1.0.5`, incluindo trabalho que ainda está na branch de desenvolvimento. A versão, o conteúdo final e o layout dependem de revisão. Não há build ou pacote de release validado nesta etapa.

## Launcher e overlays em desenvolvimento

- Visual Aero Dark com paleta escura, superfícies retangulares e ajustes nos overlays de desempenho e configurações.
- Atalhos para gráficos, benchmark e sistema, com informações rápidas de configuração, shaders e VRAM.
- Saudação conforme horário e nome da conta, com mensagens traduzidas para os 15 idiomas disponíveis e ilustração de um copo na tela inicial.
- Ajustes de espaçamento nos painéis do benchmark e no desenho das predefinições gráficas. A aparência precisa de revisão pelo usuário.

## Benchmark e diagnóstico

- A `main` oculta os botões de experimentos sem ganho comprovado e a comparação automática. Aquecimento, repetições, variantes gráficas e rastreamento de CPU continuam disponíveis.
- Ampliação da telemetria de CPU, memória, streaming, filas e descritores em desenvolvimento. Ocupação de filas é uma estimativa e não equivale a utilização dos componentes da GPU.
- O diagnóstico experimental de igualdade de descritores foi removido na branch de desenvolvimento. Resultados históricos mantêm a marcação de diagnóstico e não devem ser comparados com execuções normais.
- Foram adicionadas tentativas de recuperação para algumas falhas de gravação de resultados na branch de desenvolvimento. Um erro diferente, de acesso negado na remoção de `virage.dll` pelo runner, permanece sem correção comprovada.

## Runtime e desempenho

- Há um plano pré-calculado de vinculação de pipelines, adaptado de VODKA Continued 1.1.2 e CoinTosser, na branch de desenvolvimento. Ele ainda requer validação de desempenho e imagem.
- Experimentos opcionais de escalonamento, leitura agrupada de descritores, memória e streaming ainda precisam de decisão final. **Não há ganho geral de FPS comprovado para anunciar.**
- No arquivo `Atlantic&Abismo.zip`, três passagens por condição com os experimentos de antecipação e leitura agrupada juntos resultaram em medianas de 25,71 versus 25,12 FPS no Atlantic e 40,78 versus 41,42 FPS no Abismo Key. Os relatórios não registram aquecimento prévio; os resultados mistos não isolam o efeito de cada experimento.

## Correções já integradas à main

- Mensagens internas com texto antigo podem usar a tradução correspondente do CAIPIRINHA quando houver uma entrada exata.
- O aviso de pacote de shaders ausente reconhece o nome antigo e `VIdra-win64.zip`.
- O contraste do gradiente no tema padrão foi aumentado.
- Documentação de linhagem, contribuição e segurança atualizada. O projeto continua baseado no VODKA original, no VODKA Continued e na fundação LARP; não inclui arquivos do jogo.

## Preparação e limites

- O CAIPIRINHA Manager recebeu uma opção de pacote de teste em diretório separado na branch de desenvolvimento, preservando uma instalação existente.
- A `main` tem 532 testes de frontend passando e um teste de cobertura de catálogos falhando na última execução registrada. Isso não valida o jogo, o runtime nem um pacote de release.
- A revisão final do layout, a decisão sobre experimentos, a falha de limpeza do runner, a validação do jogo e a compilação completa permanecem pendentes. Nenhum release ou tag novos foram criados nesta preparação.

Consulte [a revisão de release](docs/release-review.md) e [a comparação A/B/C](docs/comparacao-abc.md) para contexto e limitações. Não inclua dados pessoais, saves, arquivos do jogo ou pacotes de benchmark na publicação.
