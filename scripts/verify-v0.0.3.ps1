$ErrorActionPreference = "Stop"

$Root = Resolve-Path (Join-Path $PSScriptRoot "..")
$SmokeDir = Join-Path $Root "target\v0.0.3-smoke"
$SaveDir = Join-Path $Root "saves"
$GeneratedSave = Join-Path $SaveDir "generated_northbridge_v003_smoke.json"

New-Item -ItemType Directory -Force $SmokeDir | Out-Null
New-Item -ItemType Directory -Force $SaveDir | Out-Null

function Invoke-Step {
    param(
        [Parameter(Mandatory = $true)]
        [string] $Name,
        [Parameter(Mandatory = $true)]
        [scriptblock] $Command
    )

    Write-Host ""
    Write-Host "== $Name ==" -ForegroundColor Cyan
    $global:LASTEXITCODE = 0
    & $Command
    if ($LASTEXITCODE -ne 0) {
        throw "$Name failed with exit code $LASTEXITCODE"
    }
}

function Write-JsonStep {
    param(
        [Parameter(Mandatory = $true)]
        [string] $Name,
        [Parameter(Mandatory = $true)]
        [string] $OutputName,
        [Parameter(Mandatory = $true)]
        [scriptblock] $Command
    )

    $OutputPath = Join-Path $SmokeDir $OutputName
    $JsonCommand = $Command
    Invoke-Step $Name {
        & $JsonCommand | Set-Content -Encoding UTF8 $OutputPath
    }
    Write-Host "Wrote $OutputPath"
}

Push-Location $Root
try {
    Invoke-Step "Rust format check" {
        cargo fmt --all -- --check
    }

    Invoke-Step "Rust tests" {
        cargo test
    }

    Write-JsonStep "CLI load summary JSON" "load-summary.json" {
        cargo run -q -p sim_cli -- load --data game/Core --json
    }

    Invoke-Step "CLI aggregate rules smoke" {
        cargo run -q -p sim_cli -- aggregate-rules --data game/Core
    }

    Invoke-Step "Generate v0.0.3 smoke world" {
        cargo run -q -p sim_cli -- generate-world --data game/Core --profile core.world_profile.northbridge_generated_small --seed northbridge-001 --out $GeneratedSave
    }

    Invoke-Step "Load generated save and inspect population group" {
        cargo run -q -p sim_cli -- load-save --data game/Core --save $GeneratedSave --inspect PopulationGroup_CampusStudents --actor Actor_Player
    }

    Write-JsonStep "NPC planning benchmark, generated small" "benchmark-npc-small.json" {
        cargo run -q -p sim_cli -- benchmark-npc-planning --data game/Core --profile core.world_profile.northbridge_generated_small --seed northbridge-001 --repeat 5 --json
    }

    Write-JsonStep "NPC planning benchmark, 1k profile" "benchmark-npc-1k.json" {
        cargo run -q -p sim_cli -- benchmark-npc-planning --data game/Core --profile core.world_profile.northbridge_benchmark_1k --seed northbridge-001 --repeat 3 --json
    }

    Write-JsonStep "Resolve-week benchmark from generated save" "benchmark-resolve-week.json" {
        cargo run -q -p sim_cli -- bench-resolve-week --data game/Core --save $GeneratedSave --actor Actor_Player --pick core.rumor.look_for_rumors:Zone_Courtyard --iterations 5 --json
    }

    Write-JsonStep "Synthetic population scale benchmark" "benchmark-population-scale.json" {
        cargo run -q -p sim_cli -- bench-population-scale --data game/Core --people 10000 --iterations 5 --json
    }

    Push-Location (Join-Path $Root "apps\chronicle")
    try {
        Invoke-Step "Frontend build" {
            npm.cmd run build
        }

        Invoke-Step "Frontend screenshot smoke" {
            npm.cmd run smoke:screenshots
        }

        Invoke-Step "Tauri CLI help" {
            npm.cmd run tauri -- --help
        }

        $RunningApp = Get-Process chronicle_app -ErrorAction SilentlyContinue
        if ($RunningApp) {
            Write-Host ""
            Write-Host "Stopping running chronicle_app.exe so the release build can replace it." -ForegroundColor Yellow
            $RunningApp | Stop-Process -ErrorAction SilentlyContinue
            Start-Sleep -Seconds 1
        }

        Invoke-Step "Tauri debug build without bundle" {
            npm.cmd run tauri -- build --debug --no-bundle
        }
    }
    finally {
        Pop-Location
    }

    Write-Host ""
    Write-Host "v0.0.3 verification complete." -ForegroundColor Green
    Write-Host "Smoke artifacts: $SmokeDir"
    Write-Host "Generated save: $GeneratedSave"
}
finally {
    Pop-Location
}
