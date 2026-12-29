# CAIPIRINHA | Diagnóstico de CPU e RAM

**Prioridade** — investigar o tempo gasto para concluir comandos gráficos e reduzir a retenção de memória quando o Windows tem pouca RAM disponível. A captura é anterior às mudanças. Ainda não há ganho medido.

## O que foi medido

Ryzen 5 5500, RTX 2060 12 GB, 16 GB de RAM e Windows 11. No benchmark Atlantic anterior, a média de três passagens foi de 24,24 FPS com DLSS Balanced e 25,10 com Ultra Performance (+3,5%). Reduzir a resolução interna ajudou pouco. A participação da GPU continua em aberto.

Para investigar, ativamos `LARP_LOG_THREAD_CPU=1` com o overlay completo. O recorte do `launcher.log` de 26/12/2026 usa a versão 1.0.5 (`c9ba1698ad43`), Series S, DLSS de 640×368 para 1920×1080 e geração de quadros desligada. Essa sessão teve controle adaptativo do ritmo dos quadros e serve para diagnóstico.

| Sinal | O que apareceu no log |
| --- | --- |
| CPU entre 19:37:10 e 19:40:25 UTC | Em 180 amostras, a thread 20688 usou em média 81% de um processador lógico. Em 61 amostras, alguma thread passou de 90%. O ID sozinho não identifica a função executada. |
| Quadros lentos | Entre 19:37:00 e 19:40:26 UTC houve seis alertas. Três ocorreram nos primeiros dez segundos, incluindo o pior quadro de 132,3 ms. Os outros duraram 73,3, 71,7 e 72,1 ms. |
| Comandos gráficos | No pior quadro, o contador `thin_wait_ms` marcou 113,3 ms. Nos três alertas posteriores, marcou 40,8, 35,8 e 13,2 ms. Ele inclui trabalho na própria thread e espera. Os tempos podem se sobrepor. |
| RAM | O runtime entrou em estado crítico às 19:36:59 e continuou assim nas três leituras seguintes. Às 19:39:00 havia 646 MiB disponíveis no sistema e o jogo ocupava 9.637 MiB de RAM física. |

O runtime devolveu cerca de 936 MiB em blocos de leitura ao longo de aproximadamente 211 segundos. Esse total soma várias liberações. A mesma capacidade pode ter sido alocada e liberada várias vezes. O log não comprova vazamento nem paginação em disco.

## Mudanças no runtime

- **CPU** — Em [thin.rs](../crates/larp-gpu/src/list/thin.rs), a ordenação de 2 a 8 listas pendentes guarda as prioridades em memória local, evita uma alocação temporária e preserva a ordem dos empates. A busca termina quando a fila esvazia. Ainda precisamos medir quanto essa rotina pesa no tempo do quadro.
- **RAM** — Em [mips.rs](../crates/larp-gpu/src/mips.rs) e [ram.rs](../crates/larp-gpu/src/ram.rs), adicionamos um limite opcional para devolver blocos de leitura de texturas ao cache durante pressão crítica. O padrão permanece em 128 MiB. Com 64 MiB, o limite de retenção cai até a recuperação. Os blocos já guardados saem gradualmente. O jogo pode precisar fazer mais alocações.

## Como comparar

1. Guarde a versão anterior. Compile a nova pelo menu 3 do CAIPIRINHA Manager e extraia o pacote em outra pasta. Confirme a versão do runtime pelo identificador de build no log.
2. Compare **A** (versão anterior), **B** (nova, padrão) e **C** (nova, limite de 64 MiB). Feche o launcher entre sessões. Para C, abra o PowerShell na pasta do pacote e execute em uma janela nova.

   ```powershell
   $env:LARP_MIPS_CRITICAL_POOL_MB = "64"
   .\vodka-continued-launcher.exe
   ```

3. Faça um aquecimento e três passagens por configuração em Atlantic, 1080p, Series S, DLSS Ultra Performance, sem geração de quadros, VSync ou limite de FPS. Alterne a ordem das configurações. Deixe o overlay e o log de threads desligados nas medições.
4. Compare FPS, p95 e p99 do tempo de quadro, travamentos acima de 50 e 100 ms por minuto e mínimo de RAM livre. Guarde o ZIP do benchmark e o `launcher.log` de cada configuração. Confira a imagem e o carregamento de texturas em uma sessão separada.

**Como decidir** — Compare A com B para avaliar a mudança de CPU. Se as esperas persistirem, use `LARP_THIN_TRACE_MS=10` em uma sessão separada para distinguir processamento local de espera. Compare B com C apenas se o log registrar pressão crítica e `read_return_limit_mb=64` em C. Observe a variação de `read_pool_hits` e `read_pool_misses` entre leituras. Mantenha o padrão de 128 MiB se reduzir o cache piorar os travamentos ou não liberar RAM de forma consistente.
