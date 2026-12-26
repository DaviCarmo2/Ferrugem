# Equivalente de env.ps1 para o Git Bash. Uso: source tools/env.sh
TFG_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
export HORIZON_LAUNCHER_HOME="$(cygpath -w "$TFG_ROOT/.runtime/launcher")"
export HORIZON_HOME="$(cygpath -w "$TFG_ROOT/.runtime/game")"
export CARGO_HOME="$(cygpath -w "$TFG_ROOT/.runtime/cargo")"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-3}"
_rust="$(ls -d "$TFG_ROOT"/.runtime/launcher/rust/[0-9]* 2>/dev/null | sort | tail -1)"
export PATH="$_rust/bin:$_rust/mingw64/bin:$PATH"
horizon() { "$(cygpath -u "$LOCALAPPDATA")/Programs/Horizon Launcher/horizon-launcher.exe" "$@"; }
