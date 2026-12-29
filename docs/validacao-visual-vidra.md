# Validação da interface CAIPIRINHA

Esta é uma lista de verificação para a build de teste, não uma aprovação de desempenho.

1. Extraia o pacote em uma pasta nova e configure o jogo e os componentes necessários sem substituir uma instalação existente.
2. No launcher, verifique a página inicial, configurações, sistema e benchmark. Confira navegação, foco do teclado, cortes de texto e contraste, inclusive em uma janela menor.
3. No jogo, abra o menu e o medidor em uma cena clara e em uma cena escura. Confira abas, valores, rolagem, interação por teclado e mouse e legibilidade com a opacidade padrão e outras opacidades.
4. Verifique se os avisos e os gráficos permanecem legíveis, incluindo picos de frametime e mensagens longas. Compare as mesmas cenas com a versão anterior, observando possíveis diferenças na imagem do jogo.
5. Para avaliar custo, compare a mesma rota e configurações entre a build anterior e a nova, com overlays equivalentes. Registre FPS médio e frametimes, incluindo p95 e p99; faça uma passagem de aquecimento e repetições. O diagnóstico de descritores deve permanecer desativado.

O visual no jogo usa transparência, não desfoque de fundo. A prévia do renderizador usa dados simulados e não substitui a observação em jogo nem a comparação de desempenho.
