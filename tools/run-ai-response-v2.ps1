param(
    [Parameter(Mandatory = $true)] [string[]] $FixtureIds,
    [string] $PairDirectory = "benchmarks/task016d-pairs",
    [string] $ResultDirectory = "benchmarks/task016d-ai-results",
    [string] $ArtifactRoot = "C:\Users\roman\AppData\Local\Temp\FluffyTarrot-Task016-AI-2026-12-07"
)

$ErrorActionPreference = "Stop"
$repo = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$runtimeRoot = $ArtifactRoot
$model = Join-Path $runtimeRoot "qwen3.5-2b-Q4_K_M.gguf"
$runtime = Join-Path $runtimeRoot "runtime\llama-cli.exe"
$schema = Join-Path $repo "content\schemas\ai-interpretation-response-v2.schema.json"
$contractPath = Join-Path $repo "src-tauri\src\application\ai_contract.rs"
$pairRoot = Join-Path $repo $PairDirectory
$resultRoot = Join-Path $repo $ResultDirectory
$outputBudget = 1024

function Find-V2ResponseJson([string] $text) {
    for ($start = 0; $start -lt $text.Length; $start++) {
        if ($text[$start] -ne '{') { continue }
        $depth = 0
        $insideString = $false
        $escaped = $false
        for ($end = $start; $end -lt $text.Length; $end++) {
            $char = $text[$end]
            if ($insideString) {
                if ($escaped) { $escaped = $false }
                elseif ($char -eq '\') { $escaped = $true }
                elseif ($char -eq '"') { $insideString = $false }
                continue
            }
            if ($char -eq '"') { $insideString = $true; continue }
            if ($char -eq '{') { $depth++ }
            elseif ($char -eq '}') { $depth-- }
            if ($depth -eq 0) {
                $candidate = $text.Substring($start, $end - $start + 1)
                try {
                    $parsed = $candidate | ConvertFrom-Json
                    if ($parsed.schemaVersion -eq 2 -and $null -ne $parsed.answer -and $null -ne $parsed.references) {
                        return @{ Raw = $candidate; Value = $parsed }
                    }
                } catch { }
                break
            }
        }
    }
    return $null
}

if (!(Test-Path -LiteralPath $model) -or !(Test-Path -LiteralPath $runtime)) {
    throw "Pinned local Qwen model or llama.cpp CLI is missing. No download was attempted."
}
$modelHash = (Get-FileHash -LiteralPath $model -Algorithm SHA256).Hash.ToUpperInvariant()
if ($modelHash -ne "9A3D0AA6C920F096441139B6A254542DA855223FDAD06855EA00C6C087FD713D") {
    throw "Pinned model checksum mismatch: $modelHash"
}
$savedErrorAction = $ErrorActionPreference
$ErrorActionPreference = "Continue"
$runtimeVersion = (& $runtime --version 2>&1 | Out-String).Trim()
$ErrorActionPreference = $savedErrorAction
if ($LASTEXITCODE -ne 0 -or $runtimeVersion -notmatch "build 13042, commit 90a6562cd") {
    throw "Pinned llama.cpp b13042 runtime verification failed: $runtimeVersion"
}
$source = Get-Content -LiteralPath $contractPath -Raw
$promptMatch = [regex]::Match($source, 'pub const AI_SYSTEM_PROMPT_V2: &str = r#"(.*?)"#;', [System.Text.RegularExpressions.RegexOptions]::Singleline)
if (!$promptMatch.Success) { throw "Could not extract the versioned V2 system prompt from Rust source." }
$systemPrompt = $promptMatch.Groups[1].Value
$runtimeTemplateIdentity = "GGUF tokenizer.chat_template (runtime-reported handler recorded per request)"

New-Item -ItemType Directory -Force -Path $resultRoot | Out-Null
$workRoot = Join-Path $resultRoot ".work"
New-Item -ItemType Directory -Force -Path $workRoot | Out-Null
$systemFile = Join-Path $workRoot "system-prompt-v2.txt"
$schemaFile = Join-Path $workRoot "response-v2.schema.json"
[System.IO.File]::WriteAllText($systemFile, $systemPrompt, [System.Text.UTF8Encoding]::new($false))
Copy-Item -LiteralPath $schema -Destination $schemaFile -Force

$allDiagnostics = [System.Collections.Generic.List[object]]::new()
foreach ($fixtureId in $FixtureIds) {
    if ($fixtureId -notmatch '^[a-z0-9-]{1,80}$') { throw "Invalid fixture id: $fixtureId" }
    $pairPath = Join-Path $pairRoot "$fixtureId.json"
    if (!(Test-Path -LiteralPath $pairPath)) { throw "Missing Classic/V2 pair: $pairPath" }
    $pair = Get-Content -LiteralPath $pairPath -Raw | ConvertFrom-Json
    $userInput = $pair.aiUserMessage | ConvertTo-Json -Depth 50 -Compress
    $inputFile = Join-Path $workRoot "$fixtureId.input.json"
    [System.IO.File]::WriteAllText($inputFile, $userInput, [System.Text.UTF8Encoding]::new($false))
    $renderedPromptDir = Join-Path $workRoot "rendered-$fixtureId"

    $psi = [System.Diagnostics.ProcessStartInfo]::new()
    $psi.FileName = $runtime
    $psi.WorkingDirectory = $runtimeRoot
    $psi.UseShellExecute = $false
    $psi.CreateNoWindow = $true
    $psi.RedirectStandardOutput = $true
    $psi.RedirectStandardError = $true
    $arguments = @(
        "-m", $model,
        "--json-schema-file", $schemaFile,
        "--system-prompt-file", $systemFile,
        "--file", $inputFile,
        "--reasoning", "off",
        "--single-turn", "--simple-io", "--no-display-prompt", "--no-warmup",
        "--verbose", "--log-prompts-dir", $renderedPromptDir,
        "--temp", "0", "--seed", "42", "--ctx-size", "4096",
        "-n", "$outputBudget", "-t", "6"
    )
    $psi.Arguments = $arguments -join " "

    $process = [System.Diagnostics.Process]::new()
    $process.StartInfo = $psi
    $stopwatch = [System.Diagnostics.Stopwatch]::StartNew()
    if (!$process.Start()) { throw "Could not start pinned llama.cpp for $fixtureId" }
    $stderrTask = $process.StandardError.ReadToEndAsync()
    $stdoutBuilder = [System.Text.StringBuilder]::new()
    $stdoutBuffer = [char[]]::new(4096)
    $stdoutReadTask = $process.StandardOutput.ReadAsync($stdoutBuffer, 0, $stdoutBuffer.Length)
    $stdoutEnded = $false
    $firstOutputSeconds = $null
    $peakWorkingSet = 0L
    $peakCpuSeconds = 0.0
    while (!$stdoutEnded) {
        if ($stdoutReadTask.IsCompleted) {
            $charsRead = $stdoutReadTask.Result
            if ($charsRead -eq 0) {
                $stdoutEnded = $true
            } else {
                for ($charIndex = 0; $charIndex -lt $charsRead; $charIndex++) {
                    $character = $stdoutBuffer[$charIndex]
                    [void]$stdoutBuilder.Append($character)
                    if ($null -eq $firstOutputSeconds -and $character -eq '{') {
                        $firstOutputSeconds = [Math]::Round($stopwatch.Elapsed.TotalSeconds, 3)
                    }
                }
                $stdoutReadTask = $process.StandardOutput.ReadAsync($stdoutBuffer, 0, $stdoutBuffer.Length)
            }
        }
        if (!$process.HasExited) {
            try {
                $process.Refresh()
                $peakWorkingSet = [Math]::Max($peakWorkingSet, $process.WorkingSet64)
                $peakCpuSeconds = [Math]::Max($peakCpuSeconds, $process.TotalProcessorTime.TotalSeconds)
            } catch { }
        }
        if (!$stdoutEnded) { Start-Sleep -Milliseconds 25 }
    }
    $process.WaitForExit()
    $stopwatch.Stop()
    $stdout = $stdoutBuilder.ToString()
    $stderr = $stderrTask.Result
    $exitCode = $process.ExitCode

    $runtimeLog = $stderr + "`n" + $stdout
    $promptTokenMatch = [regex]::Match($runtimeLog, 'prompt eval time\s*=.*?/\s*(\d+) tokens')
    $generationTokenMatch = [regex]::Match($runtimeLog, '(?<!prompt )eval time\s*=\s*([\d.]+)\s*ms\s*/\s*(\d+) tokens')
    $loadTimeMatch = [regex]::Match($runtimeLog, '(?<!prompt )load time\s*=\s*([\d.]+)\s*ms')
    $templateMatch = [regex]::Match($runtimeLog, 'Using specialized template:\s*([^\r\n]+)')
    if ($templateMatch.Success) { $runtimeTemplateIdentity = "GGUF tokenizer.chat_template; handler=$($templateMatch.Groups[1].Value.Trim())" }
    $renderedPromptFiles = if (Test-Path -LiteralPath $renderedPromptDir) { Get-ChildItem -LiteralPath $renderedPromptDir -File -Recurse | Sort-Object FullName } else { @() }
    $renderedPromptHash = $null
    if ($renderedPromptFiles.Count -gt 0) {
        $renderedPromptBytes = [System.Collections.Generic.List[byte]]::new()
        foreach ($promptFile in $renderedPromptFiles) { $renderedPromptBytes.AddRange([System.IO.File]::ReadAllBytes($promptFile.FullName)) }
        $sha = [System.Security.Cryptography.SHA256]::Create()
        $renderedPromptHash = ([System.BitConverter]::ToString($sha.ComputeHash($renderedPromptBytes.ToArray()))).Replace("-", "")
        $sha.Dispose()
    }
    $inputTokens = if ($promptTokenMatch.Success) { [int]$promptTokenMatch.Groups[1].Value } else { $null }
    $generatedTokens = if ($generationTokenMatch.Success) { [int]$generationTokenMatch.Groups[2].Value } else { $null }
    $generationSeconds = if ($generationTokenMatch.Success) { [double]$generationTokenMatch.Groups[1].Value / 1000.0 } else { $null }
    $modelLoadSeconds = if ($loadTimeMatch.Success) { [double]$loadTimeMatch.Groups[1].Value / 1000.0 } else { $null }
    $response = $null
    $validation = "malformed_or_missing_json"
    $validationErrors = [System.Collections.Generic.List[string]]::new()
    $responseJson = Find-V2ResponseJson $stdout
    if ($null -ne $responseJson) {
        try {
            $response = $responseJson.Value
            if ($response.schemaVersion -ne 2) { $validationErrors.Add("schemaVersion") }
            if ([string]::IsNullOrWhiteSpace($response.answer) -or $response.answer.Length -gt 6000) { $validationErrors.Add("answer") }
            if ($null -eq $response.references -or $response.references.Count -gt 10) { $validationErrors.Add("references_shape") }
            $expected = @{}
            foreach ($card in $pair.readingSnapshot.drawnCards) { $expected[$card.positionId] = $card.cardId }
            $seen = @{}
            foreach ($reference in $response.references) {
                if (!$expected.ContainsKey([string]$reference.positionId)) { $validationErrors.Add("unknown_position") }
                elseif ($expected[[string]$reference.positionId] -ne [string]$reference.cardId) { $validationErrors.Add("wrong_card_for_position") }
                if ($seen.ContainsKey([string]$reference.positionId)) { $validationErrors.Add("duplicate_reference") }
                $seen[[string]$reference.positionId] = $true
            }
            foreach ($position in $pair.classicOutput.positions) {
                if ($response.answer.IndexOf([string]$position.cardName, [StringComparison]::OrdinalIgnoreCase) -ge 0) { $validationErrors.Add("generated_canonical_card_name") }
                if ($response.answer.IndexOf([string]$position.positionName, [StringComparison]::OrdinalIgnoreCase) -ge 0) { $validationErrors.Add("generated_canonical_position_name") }
            }
            $validation = if ($validationErrors.Count -eq 0) { "valid_v2_shape_and_snapshot_references" } else { "invalid: " + (($validationErrors | Select-Object -Unique) -join ",") }
        } catch { $validationErrors.Add("json_parse"); $validation = "malformed_or_missing_json" }
    }
    $finishReason = if ($null -ne $generatedTokens -and $generatedTokens -ge $outputBudget) { "length_limit_truncated" } elseif ($exitCode -ne 0) { "runtime_error" } elseif ($null -ne $generatedTokens) { "completed_before_output_budget" } else { "unclassified_runtime_stop" }
    $generatedTps = if ($null -ne $generatedTokens -and $null -ne $generationSeconds -and $generationSeconds -gt 0) { [Math]::Round($generatedTokens / $generationSeconds, 2) } else { $null }
    $pairResult = [ordered]@{
        fixtureId = $fixtureId
        scenarioId = $pair.scenarioId
        locale = $pair.locale
        question = $pair.question
        followUpContext = $pair.followUpContext
        expectedInterpretationCriteria = $pair.expectedInterpretationCriteria
        readingSnapshot = $pair.readingSnapshot
        classicOutput = $pair.classicOutput
        aiResponse = $response
        diagnostics = [ordered]@{
            runtimeRevision = "llama.cpp b13042 / 90a6562cd"
            modelFile = "qwen3.5-2b-Q4_K_M.gguf"
            modelSha256 = $modelHash
            promptVersion = 2
            chatTemplateIdentity = $runtimeTemplateIdentity
            renderedPromptCapture = if ($null -ne $renderedPromptHash) { "captured by llama.cpp --log-prompts-dir; content hashed then deleted" } else { "not captured by runtime" }
            renderedPromptSha256 = $renderedPromptHash
            inputTokenCount = $inputTokens
            outputTokenBudget = $outputBudget
            finishReason = $finishReason
            finishReasonDetail = "Runtime timing reports output token count and exit code; it does not expose the exact end-token category in this CLI output."
            generatedTokenCount = $generatedTokens
            modelLoadSeconds = $modelLoadSeconds
            generationSeconds = $generationSeconds
            v2Validation = $validation
            processExitCode = $exitCode
            wallSeconds = [Math]::Round($stopwatch.Elapsed.TotalSeconds, 3)
            firstGeneratedOutputCharacterSeconds = $firstOutputSeconds
            peakProcessWorkingSetMiB = [Math]::Round($peakWorkingSet / 1MB, 1)
            processCpuSeconds = [Math]::Round($peakCpuSeconds, 3)
            cpuPercentOfOneCore = if ($stopwatch.Elapsed.TotalSeconds -gt 0) { [Math]::Round(($peakCpuSeconds / $stopwatch.Elapsed.TotalSeconds) * 100, 1) } else { $null }
            cpuPercentOfSixThreads = if ($stopwatch.Elapsed.TotalSeconds -gt 0) { [Math]::Round(($peakCpuSeconds / ($stopwatch.Elapsed.TotalSeconds * 6)) * 100, 1) } else { $null }
            observedGenerationTokensPerSecond = $generatedTps
            contextTokenCapacity = 4096
            stderrAndQuestionContentStored = $false
        }
        humanReview = [ordered]@{
            status = "not_reviewed"
            rubric = @("question_understanding", "question_relevance", "canonical_evidence", "position_and_orientation", "inter_card_synthesis", "language_fluency", "factual_grounding", "uncertainty", "practical_usefulness", "naturalness_and_repetition")
            criticalFailures = @()
        }
    }
    $resultPath = Join-Path $resultRoot "$fixtureId.json"
    $pairResult | ConvertTo-Json -Depth 50 | Set-Content -LiteralPath $resultPath -Encoding utf8
    $diagnostic = $pairResult.diagnostics | ConvertTo-Json -Compress
    Write-Output $diagnostic
    $allDiagnostics.Add($pairResult.diagnostics)
    Remove-Item -LiteralPath $inputFile -Force
    if (Test-Path -LiteralPath $renderedPromptDir) { Remove-Item -LiteralPath $renderedPromptDir -Recurse -Force }
}
$summary = [ordered]@{
    generatedAtUtc = [DateTime]::UtcNow.ToString("yyyy-MM-ddTHH:mm:ssZ")
    runtimeRevision = "llama.cpp b13042 / 90a6562cd"
    modelSha256 = $modelHash
    promptVersion = 2
    outputTokenBudget = $outputBudget
    results = $allDiagnostics
}
$summary | ConvertTo-Json -Depth 30 | Set-Content -LiteralPath (Join-Path $resultRoot "diagnostics-summary.json") -Encoding utf8
Remove-Item -LiteralPath $workRoot -Recurse -Force
Write-Output "Saved $($FixtureIds.Count) paired results under $ResultDirectory"
