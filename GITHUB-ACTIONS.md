# Mito Games Clip 5.0 — compilacao na nuvem

Nao precisa instalar WSL, Rust, Android SDK, NDK ou Inno Setup no PC para este metodo. O GitHub executa os builds em servidores hospedados por ele. Este pacote contem o codigo e a automacao; nenhum binario ja compilado e incluido.

## Primeira vez (Windows)

1. Crie uma conta em https://github.com/signup e confirme seu email.
2. Extraia o ZIP em uma pasta nova. Nao coloque senhas, chaves de assinatura ou arquivos pessoais dentro dela.
3. Execute `Publicar-No-GitHub.bat`. Se Git ou GitHub CLI faltarem, o script oferece instalacao via WinGet. Autorize apenas se desejar. O login abre o navegador oficial do GitHub. Nunca envie senha ou codigo de autenticacao a terceiros.
4. Escolha o nome do repositorio. O padrao e `mito-games-clip`. Por padrao o repositorio e PRIVADO. Digite `PUBLICO` somente se desejar tornar o codigo-fonte visivel a qualquer pessoa. Confirme os arquivos e o envio.
5. Na pagina do repositorio, abra **Actions > Compilar Mito Games Clip > Run workflow**. Se Actions estiver desabilitado, habilite nas configuracoes do repositorio. Escolha `todas`, `windows`, `linux` ou `android`. Deixe `draft_release` desmarcado no primeiro teste e clique em Run workflow. Se a tela ainda nao listar o fluxo, atualize a pagina.
6. Abra a execucao e acompanhe os tres jobs (ou somente o selecionado). Verde significa sucesso do job; vermelho significa falha. Nao significa que o aplicativo foi validado em uso real.
7. Na pagina de resumo, em **Artifacts**, baixe os ZIPs das plataformas aprovadas. Os arquivos temporarios expiram em 7 dias (ou antes se houver politica mais restritiva).

Se nao quiser usar o BAT, instale GitHub Desktop ou Git/gh e envie a pasta inteira incluindo `.github/workflows/build.yml`, `src`, `ui`, `installer`, `linux` e `android`. O fluxo precisa estar no branch padrao. Para atualizar um repositorio existente, faca commit das alteracoes e push normalmente. O BAT cria um repositorio novo, nao sobrescreve um existente.

## Arquivos produzidos

- Windows: `MitoGamesClip_Setup_Online.exe` e `MitoGamesClip_Portable_Online.zip` (sem dependencias pesadas embutidas; instalador pode baixa-las no PC de destino). O EXE nao possui assinatura digital de editor.
- Linux x64: `MitoGamesClip-x86_64.AppImage`, `MitoGamesClip-amd64.deb`, `MitoGamesClip-linux-x86_64.tar.gz`. Dependem de bibliotecas de sistema e ferramentas de midia; nao sao universais. Para AppImage extraido de artefato, execute `chmod +x MitoGamesClip-x86_64.AppImage` antes de abrir. Teste em sua distribuicao. Instale FFmpeg e yt-dlp via `Componentes.sh` (incluido no TAR) ou conforme README.
- Android ARM64: `MitoGamesClip-Android-arm64.apk`, Android 10+. A primeira versao movel nao tem conversao FFmpeg nem Deno e pode falhar em algumas fontes. O APK de teste e assinado com chave temporaria diferente a cada execucao; para instalar uma nova compilacao com outra chave, sera necessario desinstalar a anterior (isso pode apagar os dados do app). Para distribuicao e atualizacoes, configure uma chave permanente.
- SHA256 para verificar integridade (nao substitui assinatura digital).

## Assinatura permanente do Android (opcional, para distribuicao)

Se ja compilou o APK anteriormente, reutilize a mesma chave PKCS12 com alias `mitoclip` e senha igual para chave e armazenamento. O script local guarda em `~/.mito-clip/signing.p12` e `signing.pass`. Guarde backup seguro fora do repositorio. Nao compartilhe a chave com amigos. A perda da chave impede atualizacoes do mesmo aplicativo.

Se nao tiver chave, pode gerar uma em um computador confiavel com JDK 17+ (nao precisa de Android SDK ou WSL). Em PowerShell, fora do projeto:

```powershell
keytool -genkeypair -storetype PKCS12 -keystore "$HOME\mito-signing.p12" -alias mitoclip -keyalg RSA -keysize 3072 -validity 10000 -dname "CN=Mito Games Clip"
```

Escolha uma senha forte de uma linha. Configure em seu repositorio **Settings > Secrets and variables > Actions > New repository secret**:

- `ANDROID_KEYSTORE_B64`: resultado de `[Convert]::ToBase64String([IO.File]::ReadAllBytes("$HOME\mito-signing.p12"))` (pode copiar diretamente para area de transferencia com `| Set-Clipboard`).
- `ANDROID_STOREPASS`: senha da chave PKCS12.

Nao coloque esses valores em commits, arquivos YAML, issues, logs ou chats. Restrinja quem pode editar o workflow. O runner usa os secrets somente no job Android e apaga a copia ao final. Sem ambos os secrets, builds comuns usam chave temporaria; criacao de release com Android exige os dois secrets.

## GitHub Releases e custos

Para distribuir arquivos de uma execucao testada, use **Releases > Draft a new release** e anexe os binarios. Ou marque `draft_release` no Run workflow para criar um rascunho automaticamente depois de todos os jobs selecionados terem sucesso. O rascunho nao e publicado automaticamente: revise os arquivos, confira licencas dos componentes e publique quando estiver pronto. Se o repositorio for privado, os releases tambem serao privados; para compartilhar com amigos sem abrir o codigo, envie apenas os arquivos compilados por outro meio.

Runners padrao sao gratuitos em repositorios publicos, sujeitos as politicas do GitHub. Repositorios privados tem franquia mensal, armazenamento e eventuais cobrancas conforme plano/configuracao. Confira https://github.com/settings/billing e https://docs.github.com/en/billing/managing-billing-for-your-products/managing-billing-for-github-actions antes de rodar. O fluxo e manual, sem builds a cada commit, e usa retencao de sete dias. Nao ha assinatura de plano adicional configurada neste projeto.

Se algum job falhar, abra o job vermelho, expanda o passo que falhou e copie a mensagem completa (sem segredos). Consulte https://docs.github.com/pt/actions/how-tos/manage-workflow-runs/manually-run-a-workflow.

## Notas tecnicas

- Python Android atualizado de 3.10 para 3.13 devido ao fim de suporte de 3.10 pelo yt-dlp. O build Android local agora exige Python 3.13; o runner instala automaticamente.
- O fluxo substitui os dois workflows antigos; nao executa em push/PR para controlar consumo.
- O workflow foi revisado localmente, mas ainda precisa de uma primeira execucao real no GitHub. Compilacao Rust, Slint, empacotamento e APK nao foram executados neste ambiente.
