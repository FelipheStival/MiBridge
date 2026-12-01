#!/usr/bin/env bash
# Gera o build do MiBridge. Veja ./build.sh --help
set -euo pipefail
cd "$(dirname "$0")"

usage() {
  cat <<'HELP'
Uso: ./build.sh [opções]

Sem opções, roda os testes e gera dist-app/MiBridge.app (otimizado). Só funciona no macOS.

  --debug       build de depuração: compila mais rápido
  --dmg         gera também o instalador em dist-app/
  --sem-testes  pula os testes
  --docker      verifica o projeto no Docker e gera a interface em dist-docker/
                (funciona também no Linux; não gera o .app)
  -h, --help    mostra esta ajuda
HELP
}

fail() {
  echo "erro: $*" >&2
  exit 1
}
step() { printf '\n==> %s\n' "$*"; }
need() { command -v "$1" >/dev/null 2>&1 || fail "'$1' não encontrado. $2"; }

profile=release
tests=1
docker=0
dmg=0
for arg in "$@"; do
  case "$arg" in
    --debug) profile=debug ;;
    --sem-testes) tests=0 ;;
    --docker) docker=1 ;;
    --dmg) dmg=1 ;;
    -h | --help)
      usage
      exit 0
      ;;
    *)
      usage >&2
      fail "opção desconhecida: $arg"
      ;;
  esac
done

if [ "$docker" = 1 ]; then
  # o Dockerfile sempre roda os testes e usa o build de produção
  [ "$profile" = release ] && [ "$tests" = 1 ] && [ "$dmg" = 0 ] || fail "--docker não aceita outras opções"
  need docker "Instale o Docker Desktop."
  step "Verificando e gerando a interface no Docker"
  rm -rf dist-docker
  docker build --output type=local,dest=dist-docker .
  step "Pronto: dist-docker/dist"
  exit 0
fi

[ "$(uname -s)" = Darwin ] || fail "o .app só pode ser gerado no macOS. No Linux, use ./build.sh --docker"
# o rustup do Homebrew não entra no PATH sozinho
if ! command -v cargo >/dev/null 2>&1; then
  for dir in /opt/homebrew/opt/rustup/bin /usr/local/opt/rustup/bin "$HOME/.cargo/bin"; do
    [ -x "$dir/cargo" ] && export PATH="$dir:$PATH" && break
  done
fi
xcode-select -p >/dev/null 2>&1 || fail "ferramentas da Apple ausentes. Rode: xcode-select --install"
need npm "Instale o Node.js."
need cargo "Rode: brew install rustup && rustup default stable"

step "Instalando as dependências"
npm ci --no-audit --no-fund

if [ "$tests" = 1 ]; then
  step "Testando a interface"
  npm test
  step "Testando o Rust"
  # o Tauri exige que a interface já exista para compilar os testes
  npm run build
  (cd src-tauri && cargo test --locked --lib)
fi

# o instalador é para distribuir: nada de caminhos deste Mac dentro do binário
if [ "$dmg" = 1 ]; then
  [ "$profile" = release ] || fail "--dmg não aceita --debug"
  export RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=$HOME=~ --remap-path-prefix=$PWD=."
  # sem automatizar o Finder para arrumar a janela do instalador
  export CI=true
fi

step "Compilando o app ($profile)"
flags=(--bundles app)
[ "$dmg" = 1 ] && flags=(--bundles "app,dmg")
[ "$profile" = debug ] && flags+=(--debug)
npm run tauri -- build "${flags[@]}"

app="src-tauri/target/$profile/bundle/macos/MiBridge.app"
[ -d "$app" ] || fail "o build terminou, mas $app não existe"
rm -rf dist-app/MiBridge.app
mkdir -p dist-app
ditto "$app" dist-app/MiBridge.app

if [ "$dmg" = 1 ]; then
  rm -f dist-app/*.dmg
  cp "src-tauri/target/$profile/bundle/dmg/"MiBridge_"$(node -p 'require("./package.json").version')"_*.dmg dist-app/
  step "Instalador: $(ls dist-app/*.dmg)"
fi

step "Pronto: dist-app/MiBridge.app"
echo "Abra com: open dist-app/MiBridge.app"
