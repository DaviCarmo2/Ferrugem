#!/usr/bin/env bash
# Joga os roteiros em fila e diz quais passaram. Ao lado de um que desenha roda um sem janela,
# nunca dois que desenham: um atrasaria os ticks do outro. Nao compile nada enquanto isto roda.
# Uso: bash tools/ingame/all.sh PASTA_DA_BUILD [ROTEIRO ...]
# Sem nomes, joga todos, em cerca de uma hora e meia. As saidas ficam em .runtime/ingame/r-NOME.log.
cd "$(dirname "${BASH_SOURCE[0]}")/../.." || exit 2
build=$1; shift
[ -d "$build" ] || { echo 'Informe a pasta da build, com horizon-client e horizon-ctl.'; exit 2; }
names=("$@")
# O energy-cost mede em vez de conferir.
[ ${#names[@]} -gt 0 ] || names=($(grep -l 'await play(' tools/ingame/*.mjs | xargs -n1 basename -s .mjs | grep -v energy-cost))
drawing=(); plain=()
for name in "${names[@]}"; do
  if grep -q 'draws: true' "tools/ingame/$name.mjs"; then drawing+=("$name"); else plain+=("$name"); fi
done
logs=.runtime/ingame
playing() { tasklist 2>/dev/null | grep -qi horizon-client; }
failed=0
while [ ${#drawing[@]} -gt 0 ] || [ ${#plain[@]} -gt 0 ]; do
  pair=("${drawing[@]:0:1}" "${plain[@]:0:1}")
  drawing=("${drawing[@]:1}"); plain=("${plain[@]:1}")
  while playing; do sleep 1; done
  for name in "${pair[@]}"; do
    [ -z "$name" ] || node "tools/ingame/$name.mjs" "$build" > "$logs/r-$name.log" 2>&1 &
  done
  wait
  for name in "${pair[@]}"; do
    [ -n "$name" ] || continue
    if grep -qE '^FALHA|INTERROMPIDO' "$logs/r-$name.log" || ! grep -q 'verificacoes passaram' "$logs/r-$name.log"; then
      failed=$((failed + 1)); echo "NAO PASSOU  $name"; grep -E '^FALHA|INTERROMPIDO' "$logs/r-$name.log" | cut -c1-300
    else
      echo "passou      $name  $(grep -o '^[0-9]*/[0-9]*' "$logs/r-$name.log" | tail -1)"
    fi
  done
done
echo "$failed roteiros nao passaram"
[ "$failed" -eq 0 ]
