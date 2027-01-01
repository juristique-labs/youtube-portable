# Windows x64, PowerShell 7. Use a private staging directory outside the sources.
param(
    [Parameter(Mandatory)][string]$Staging,
    [Parameter(Mandatory)][string]$Binary,
    [Parameter(Mandatory)][string]$Tools,
    [Parameter(Mandatory)][string]$Notices,
    [Parameter(Mandatory)][string]$NSIS
)
$ErrorActionPreference='Stop'
$root=Split-Path $PSScriptRoot
$version=([regex]::Match([IO.File]::ReadAllText("$root\Cargo.toml"),'(?m)^version = "(\d+\.\d+\.\d+)"')).Groups[1].Value
if(!$version){throw 'Cargo version'}
$base="YouTube-Portable-$version"
$payload=Join-Path $Staging 'payload'
if(Test-Path -LiteralPath $Staging){throw "Staging directory already exists"}
New-Item $payload -ItemType Directory -Force | Out-Null
Copy-Item -LiteralPath $Binary -Destination "$payload\YouTube-Portable.exe"
New-Item "$payload\outils" -ItemType Directory | Out-Null
foreach($tool in 'yt-dlp.exe','deno.exe','ffmpeg.exe','ffprobe.exe'){
 Copy-Item -LiteralPath (Join-Path $Tools $tool) -Destination "$payload\outils"
}
Copy-Item "$root\licences" $payload -Recurse
Copy-Item "$root\NOTICE","$root\LICENSE","$root\README.md","$root\README.fr.md" $payload
Copy-Item "$root\packaging\START.txt" $payload
Copy-Item "$NSIS\COPYING" "$payload\licences\NSIS-COPYING.txt"
foreach($filter in 'ffmpeg-*','deno-*','yt-dlp-*'){
 $list=@(Get-ChildItem -LiteralPath $Notices -Filter $filter -File)
 if($list.Count -lt 2){throw "Missing notices: $filter"}
 Copy-Item -LiteralPath $list.FullName -Destination "$payload\licences"
}
$remove=foreach($f in Get-ChildItem $payload -File -Recurse -Force){
 $relative=[IO.Path]::GetRelativePath($payload,$f.FullName)
 if($relative -notmatch '^[A-Za-z0-9._\\-]+$'){throw $relative}
 'Delete "$INSTDIR\'+$relative+'"'
}
$remove+=foreach($d in Get-ChildItem $payload -Directory -Recurse | Sort-Object {$_.FullName.Length} -Descending){
 'RMDir "$INSTDIR\'+[IO.Path]::GetRelativePath($payload,$d.FullName)+'"'
}
[IO.File]::WriteAllLines("$Staging\remove-files.nsh",[string[]]$remove)
Copy-Item "$root\packaging\windows.nsi","$root\packaging\download.ico" $Staging
Push-Location $Staging
try{
 & "$NSIS\makensis.exe" /INPUTCHARSET UTF8 /V2 "/DVERSION=$version" windows.nsi
 if($LASTEXITCODE){throw 'NSIS'}
 [IO.Compression.ZipFile]::CreateFromDirectory($payload,"$Staging\$base-Portable-x64.zip",[IO.Compression.CompressionLevel]::Fastest,$false)
 Get-FileHash "$Staging\$base*"
}finally{Pop-Location}
