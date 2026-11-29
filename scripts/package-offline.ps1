$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$runtimeUrl = 'https://github.com/ggml-org/llama.cpp/releases/download/b10488/llama-b10488-bin-win-cpu-x64.zip'
$modelUrl = 'https://huggingface.co/Qwen/Qwen2.5-0.5B-Instruct-GGUF/resolve/main/qwen2.5-0.5b-instruct-q4_k_m.gguf'
$runtimeHash = '6c938f6d79aac96cb90fda673aade20cff9b1b6c1e97de04f4d5d60bca107082'
$modelHash = '74a4da8c9fdbcd15bd1f6d01d621410d31c6fc00986f5eb687824e7b93d7a9db'
function Download-Checked($url,$path,$hash) {
    & curl.exe --fail --location --retry 3 --output $path $url
    if ($LASTEXITCODE -ne 0) { throw "Download failed: $url" }
    if ((Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash.ToLower() -ne $hash) { throw "SHA256 mismatch: $path" }
}
New-Item -ItemType Directory -Force offline,offline/runtime,offline/models,offline/data,offline-download | Out-Null
Copy-Item target/release/hatori_ai.exe offline/
Set-Content offline/portable.flag 'Portable mode'
Download-Checked $runtimeUrl offline-download/runtime.zip $runtimeHash
Expand-Archive offline-download/runtime.zip offline-download/runtime -Force
$servers = @(Get-ChildItem offline-download/runtime -Recurse -Filter llama-server.exe -File)
if ($servers.Count -ne 1) { throw 'Expected exactly one llama-server.exe' }
Copy-Item (Join-Path $servers[0].Directory.FullName '*') offline/runtime/ -Recurse -Force
$model = Join-Path (Resolve-Path offline/models).Path 'qwen2.5-0.5b-instruct-q4_k_m.gguf'
Download-Checked $modelUrl $model $modelHash
& curl.exe --fail --location --retry 3 --output offline/runtime/llama-LICENSE.txt 'https://raw.githubusercontent.com/ggml-org/llama.cpp/b10488/LICENSE'
if ($LASTEXITCODE -ne 0) { throw 'Runtime license unavailable' }
& curl.exe --fail --location --retry 3 --output offline/models/Qwen-LICENSE.txt 'https://huggingface.co/Qwen/Qwen2.5-0.5B-Instruct-GGUF/resolve/main/LICENSE'
if ($LASTEXITCODE -ne 0) { throw 'Model license unavailable' }
Copy-Item USER_GUIDE_UA.md offline/
Set-Content offline/README.txt 'Extract all files. Launch hatori_ai.exe. CPU x64 runtime and starter GGUF included. No external AI service needed. Data in data/.'
$server = (Resolve-Path offline/runtime/llama-server.exe).Path
$p = Start-Process -FilePath $server -WorkingDirectory (Split-Path $server) -ArgumentList @('-m',('"' + $model + '"'),'--host','127.0.0.1','--port','8080','--alias','hatori-local','-ngl','0','-c','2048','-t','4') -RedirectStandardOutput offline-download/server-out.log -RedirectStandardError offline-download/server-err.log -PassThru
try {
    $ready = $false
    for ($i=0; $i -lt 90; $i++) {
        if ($p.HasExited) { throw "Runtime exited: $($p.ExitCode)" }
        try { $r = Invoke-RestMethod -Uri 'http://127.0.0.1:8080/health' -TimeoutSec 3; if ($r.status -eq 'ok') { $ready=$true; break } } catch {}
        Start-Sleep -Seconds 2
    }
    if (!$ready) { throw 'Model readiness timeout' }
    $body = @{model='hatori-local';messages=@(@{role='user';content='Say hello in one sentence.'});max_tokens=32;stream=$false} | ConvertTo-Json -Depth 5
    $reply = Invoke-RestMethod -Uri 'http://127.0.0.1:8080/v1/chat/completions' -Method Post -ContentType 'application/json' -Body $body -TimeoutSec 120
    if ([string]::IsNullOrWhiteSpace($reply.choices[0].message.content)) { throw 'Empty real model response' }
    Set-Content dist/OFFLINE_QA.txt "PASS: pinned runtime/model SHA256; local real-model inference returned $($reply.choices[0].message.content.Length) characters."
} finally {
    if (!$p.HasExited) { Stop-Process -Id $p.Id -Force; $p.WaitForExit() }
}
Compress-Archive -Path offline/* -DestinationPath dist/Hatoriel-1.0.1-Offline.zip -Force
$hash=(Get-FileHash dist/Hatoriel-1.0.1-Offline.zip -Algorithm SHA256).Hash.ToLower()
Set-Content -Encoding ascii dist/OFFLINE_SHA256.txt "$hash  Hatoriel-1.0.1-Offline.zip"
