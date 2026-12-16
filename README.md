# Compilação na nuvem (recomendada)

Use `Publicar-No-GitHub.bat` e siga [GITHUB-ACTIONS.md](GITHUB-ACTIONS.md). Não precisa de WSL ou SDK no PC. O fluxo manual gera os pacotes Windows, Linux e Android.

---

# Mito Games Clip 5.0 — Universal Edition

Aplicativo Windows 10/11 x64 e Linux x86_64; edição Android ARM64 separada, lógica em Rust e interface declarativa Slint 1.19.1 (sem egui/Electron). Motor: yt-dlp, FFmpeg, FFprobe, FFplay e Deno. Preserve sua versão anterior até confirmar a compilação e o funcionamento desta versão.

## Instalação / distribuição

1. Extraia o ZIP em uma pasta nova. Para compilar, execute `Preparar-e-Compilar.bat` se ainda não tem Rust, MSVC C++ Build Tools e Windows SDK. Se já tem tudo, execute `Compilar.bat`. O script atualiza a toolchain estável (Slint exige Rust >= 1.95) e executa `cargo test` antes de gerar `dist\MitoGamesClip.exe`.
2. Para gerar o instalador pequeno, execute `Gerar-Instalador.bat`. Instala o Inno Setup via WinGet se necessário. Gera `release\MitoGamesClip_Setup_Online.exe` e `MitoGamesClip_Portable_Online.zip`, com hashes SHA256. O script informa o tamanho real dos arquivos ao final.
3. Envie o Setup Online ao amigo. Ele não precisa de Rust. O assistente oferece a instalação dos componentes externos pelo WinGet, requer internet e eventualmente UAC. Pode pular essa etapa e instalar depois pelas Preferências > Instalar componentes. A edição portátil também pode instalar componentes pelas Preferências.
4. Se precisa de um pacote autocontido, use `Gerar-Instalador-Offline.bat`, que prepara `MitoGamesClip_Setup_Offline.exe` e `MitoGamesClip_Portable_Offline.zip`. Esse pacote inclui os motores completos e permanece grande. Veja INSTALADOR.md.

O instalador online contém somente aplicativo, ícone, documentação e scripts; não contém os cinco binários de mídia. O tamanho não foi medido (depende da compilação). O consumo total de disco depois de instalar FFmpeg, yt-dlp e Deno não necessariamente diminui. WinGet verifica os pacotes de acordo com os manifests de sua fonte. Em Windows sem WinGet, instale App Installer ou use a edição offline. Se alguma dependência não for reconhecida, reinicie o programa e use Detectar. Componentes externos instalados via WinGet não são removidos pelo desinstalador do Mito Games Clip.

## Interface

- Zune grafite e laranja, opções de cor (seis), tema escuro/claro/automático por hora local (18h a 6h), efeitos sonoros opcionais do Windows (navegação para biblioteca e download finalizado), animações ajustáveis de 0 a 100% (duração de transições), tela de boas-vindas animada e preferências persistentes. O tema automático é o padrão inicial.
- Biblioteca persistente (200 mídias), oito itens por página, busca, importação, miniaturas reais e formas de onda. Clique direito para abrir menu de contexto. Remover da biblioteca não apaga o arquivo.
- Tela cheia via FFplay (janela separada, Esc ou Q para sair; Espaço pausa). Áudio: prévia de 30 segundos ou reprodução completa com visualizador FFplay. Volume afeta a próxima reprodução. Não é um player de vídeo embutido no Slint.
- Atalhos Ctrl+D (download), Ctrl+L (biblioteca), Ctrl+I (importar), Ctrl+S (parar mídia), personalizáveis em Preferências; letras distintas, algumas reservadas para copiar/colar/editar. Salve após alterar. Atalhos são locais à janela principal, não globais nem do FFplay.
- Download em segundo plano, cancelamento, formatos MP4/MKV/WebM/MOV/AVI/FLV e MP3/M4A/AAC/WAV/FLAC/Opus/OGG/ALAC. Fontes suportadas pelo yt-dlp, HTTP(S), links diretos, HLS/DASH quando compatíveis. Não contorna DRM e não há promessa de suporte a todos os sites.
- Ícone Slint da janela e recurso ICO no EXE Windows.

## Dados e compatibilidade

Biblioteca anterior preservada em `%LOCALAPPDATA%\ClipForge\library.json` (nome de pasta legado, mantido para evitar perder a biblioteca). Preferências existentes: `settings-v4.json`. Em caso de erro de leitura, faça backup do JSON antes de importar mídias novamente. Atualizações/desinstalação não apagam a biblioteca ou downloads. Não há assinatura digital. Use apenas conteúdo autorizado.

## Validação

Neste ambiente Linux sem Rust, PowerShell ou Inno Setup, os comandos FFmpeg e FFplay foram testados usando mídias sintéticas (miniatura vertical, waveform e áudio simulado). A interface, o código Rust e os scripts Windows/Android/Linux não foram compilados/executados integralmente. Cinco testes Python do adaptador Android passaram, e os scripts Bash, XML e Cargo.toml foram verificados sintaticamente. Testes Rust existentes e validação de atalhos serão executados no Windows pelo script. Não há Cargo.lock gerado até a primeira compilação; guarde-o para reproduzir os builds. O tamanho final, o consumo de CPU/RAM, o player em tela cheia no Windows e a integração dos atalhos com o foco do teclado ainda precisam de teste manual. Este é um projeto-fonte, não um EXE pré-compilado.

## Licenças

Slint possui opções GPLv3 e Royalty-free Desktop/Mobile/Web; o widget AboutSlint aparece na interface. Consulte https://slint.dev/pricing e os termos oficiais da versão escolhida antes de distribuir. Os binários de terceiros têm licenças próprias; para a edição offline consulte os avisos em `DEPENDENCIAS.txt` e disponibilize os materiais exigidos, inclusive código-fonte correspondente quando aplicável. Para a edição online, os componentes são instalados separadamente através do WinGet. O tema e marca são próprios, inspirados no Zune, sem usar logotipos Microsoft.

## Linux e Android: compile no Windows com WSL 2

1. Execute `Preparar-WSL.bat` como administrador, reinicie se solicitado. Abra **Ubuntu 22.04** no menu Iniciar e crie usuário/senha Linux. O script usa essa distribuição especificamente; se já houver outra, instale Ubuntu 22.04 lado a lado. Não é dual boot.
2. Execute `Gerar-AppImage.bat` para gerar AppImage, DEB e tar.gz, ou `Compilar-Linux.bat` apenas para DEB e tar.gz. O script copia o projeto para o disco Linux, instala dependências de compilação e roda testes Cargo. O WSL solicita a senha sudo. Os arquivos retornam à pasta `release` no Windows.
3. Execute `Gerar-APK.bat` para preparar JDK 17, SDK 35, NDK r27c, Gradle 8.9, Cargo NDK e gerar APK ARM64 assinado localmente. Leia as licenças Android quando solicitado. Use espaço de disco suficiente (vários GB para SDK, NDK e caches). Execute em uma pasta nova.
4. `Compilar-Tudo.bat` tenta gerar o instalador Windows, AppImage/DEB e APK em sequência e para no primeiro erro. Para Windows, prepare Rust/MSVC antes se necessário. Cada compilação pode ser feita separadamente.

### Linux

Arquivos: `MitoGamesClip-x86_64.AppImage`, `MitoGamesClip-amd64.deb`, `MitoGamesClip-linux-x86_64.tar.gz`. Em Linux, `chmod +x MitoGamesClip-x86_64.AppImage` e execute; se FUSE não existir, tente `./MitoGamesClip-x86_64.AppImage --appimage-extract-and-run`. Para DEB, `sudo apt install ./MitoGamesClip-amd64.deb`. AppImage foi projetado para distribuições x86_64 recentes com glibc >= 2.35 e bibliotecas gráficas do sistema; não é universal e ainda não foi validado em distribuições reais. O pacote leve não inclui FFmpeg/yt-dlp/Deno. Para instalar motores, execute Preferências > Instalar componentes ou `bash linux/Componentes.sh --install` a partir do projeto. Deno deve ser instalado separadamente conforme o link exibido pelo script. Em desktop Linux, sons opcionais da interface ainda são exclusivos do Windows; demais controles reaproveitam o código. O portal XDG e `xdg-open` requerem uma sessão gráfica configurada. WSLg pode ser usado para testes visuais, mas não substitui testar Linux nativo.

### Android (primeira edição, Android 10+ ARM64)

Arquivo `MitoGamesClip-Android-arm64.apk`. A interface Slint e a validação de URL são Rust; o adaptador Java usa APIs Android para teclado, compartilhamento, arquivos e reprodução. O yt-dlp roda localmente em Python via Chaquopy (sem servidor). Baixe uma faixa de vídeo com áudio ou uma faixa de áudio disponível, selecione um limite de resolução, cancele (quando o motor retornar ao callback), abra a biblioteca, veja miniaturas de vídeo e use o player nativo em tela cheia ou prévia de 30 segundos. A opção Exportar grava em Downloads/Mito Games Clip usando MediaStore. Mídias não exportadas ficam no armazenamento privado, que é apagado ao desinstalar. O app recebe links compartilhados por texto de outros apps.

**Limitações móveis:** não inclui FFmpeg/Deno nesta edição; não há conversão para MP3/FLAC, fusão de faixas, garantia de YouTube (desafios JavaScript podem impedir a extração), formas de onda, downloads simultâneos, serviço em primeiro plano com notificações, restrição Wi-Fi nem paridade de temas/preferências desktop. O download roda em uma thread dentro do processo e pode ser interrompido pelo Android quando o app sai do primeiro plano. Mantenha o app aberto. A qualidade depende de uma faixa única compatível; a reprodução depende dos codecs nativos Android. Os testes Python validam opções e callbacks, não downloads reais. APK ainda não foi compilado/testado em aparelho. Nenhuma promessa de todos os sites; sem DRM.

O script cria uma chave local persistente em `~/.mito-clip/signing.p12` e uma senha em `signing.pass` dentro do WSL. Guarde backup seguro de ambos; não compartilhe. Para instalar uma atualização, use a mesma chave. Não há publicação automática na Play Store. O APK gerado pelo GitHub Actions tem chave temporária e serve para testes, não atualizações públicas. As dependências são obtidas pela internet no build; mantenha Cargo.lock e versões Gradle/Python resolvidas para reproduzir a compilação. Verifique licenças de Python, Chaquopy, yt-dlp e Slint antes de redistribuir o APK.

### Referências técnicas
- Slint Android: https://docs.slint.dev/latest/docs/rust/slint/android/
- Chaquopy: https://chaquo.com/chaquopy/doc/current/android.html
- Android Gradle: https://developer.android.com/build/releases/agp-8-7-0-release-notes
- AppImage: https://github.com/AppImage/appimagetool
