# Ambiente isolado do projeto. Uso: . .\tools\env.ps1
# Direciona o launcher, o jogo, o Rust portatil e o Cargo para .runtime/, sem tocar
# em %APPDATA%\horizon, %APPDATA%\horizon-launcher, ~/.cargo nem ~/.rustup.
$script:FrgRoot = Split-Path -Parent $PSScriptRoot
$env:HORIZON_LAUNCHER_HOME = Join-Path $FrgRoot '.runtime\launcher'
$env:HORIZON_HOME = Join-Path $FrgRoot '.runtime\game'
$env:CARGO_HOME = Join-Path $FrgRoot '.runtime\cargo'
# Seis threads e 8 GB de RAM: limitar os jobs evita esgotar a memoria.
if (-not $env:CARGO_BUILD_JOBS) { $env:CARGO_BUILD_JOBS = '3' }
$global:HorizonLauncher = Join-Path $env:LOCALAPPDATA 'Programs\Horizon Launcher\horizon-launcher.exe'

# O launcher e um executavel de janela: o PowerShell nao espera por ele nem recebe o codigo
# de saida com o operador &. Esta funcao espera, devolve a saida e falha quando ele falha.
function global:Invoke-Horizon {
    param([Parameter(ValueFromRemainingArguments)][string[]]$LauncherArgs)
    $out = [IO.Path]::GetTempFileName(); $err = [IO.Path]::GetTempFileName()
    try {
        $quoted = $LauncherArgs | ForEach-Object { if ($_ -match '\s') { '"' + $_ + '"' } else { $_ } }
        $p = Start-Process -FilePath $HorizonLauncher -ArgumentList $quoted -NoNewWindow -PassThru `
            -RedirectStandardOutput $out -RedirectStandardError $err
        $null = $p.Handle
        $p.WaitForExit()
        Get-Content $out, $err -Encoding UTF8
        if ($p.ExitCode -ne 0) { throw "horizon-launcher $($LauncherArgs -join ' ') saiu com codigo $($p.ExitCode)" }
    } finally { Remove-Item $out, $err -ErrorAction SilentlyContinue }
}

# Rust e GCC portateis que `rust install` colocou no ambiente isolado.
$rustRoot = Get-ChildItem (Join-Path $env:HORIZON_LAUNCHER_HOME 'rust') -Directory -ErrorAction SilentlyContinue |
    Where-Object Name -match '^\d' | Sort-Object Name | Select-Object -Last 1
if ($rustRoot) {
    $bins = (Join-Path $rustRoot.FullName 'bin'), (Join-Path $rustRoot.FullName 'mingw64\bin')
    $env:PATH = ($bins + ($env:PATH -split ';' | Where-Object { $_ -and $_ -notin $bins })) -join ';'
} else { Write-Warning 'Rust portatil ausente: rode Invoke-Horizon rust install' }
