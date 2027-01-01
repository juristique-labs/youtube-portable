# Windows x64, PowerShell 7. Use a private staging directory outside the sources.
param(
    [Parameter(Mandatory)][string]$Staging,
    [Parameter(Mandatory)][string]$Binary,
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
Copy-Item -LiteralPath "$root\components.json" $payload
New-Item "$payload\licences" -ItemType Directory | Out-Null
Copy-Item "$root\licences\COMPOSANTS.md","$root\licences\RUST-DEPENDENCIES.txt" "$payload\licences"
Copy-Item "$root\licences\runtime" "$payload\licences" -Recurse
Copy-Item "$root\licences\fonts" "$payload\licences" -Recurse
Copy-Item "$root\NOTICE","$root\LICENSE","$root\README.md","$root\README.fr.md","$root\README.es.md","$root\README.zh-CN.md" $payload
Copy-Item "$root\packaging\START.txt" $payload
Copy-Item "$NSIS\COPYING" "$payload\licences\NSIS-COPYING.txt"
# Fail closed: only the application is executable. Do not copy any staging directory wholesale.
function CheckPayload([string]$name,[IO.Stream]$stream){
 if($name -notmatch '^(YouTube-Portable\.exe|START\.txt|components\.json|LICENSE|NOTICE|README(?:\.(?:fr|es|zh-CN))?\.md|licences/[a-zA-Z0-9._/-]+\.(?:md|txt|otf))$' -or $name.Contains('..')){throw "Unexpected file: $name"}
 $x=$stream.ReadByte()
 $y=$stream.ReadByte()
 if($x -eq 77 -and $y -eq 90 -and $name -ne 'YouTube-Portable.exe'){throw "Unexpected PE: $name"}
 if($name -eq 'YouTube-Portable.exe' -and ($x -ne 77 -or $y -ne 90)){throw 'Invalid application'}
}
foreach($file in Get-ChildItem -LiteralPath $payload -Recurse -Force -File){
 $stream=$file.OpenRead()
 try{CheckPayload ([IO.Path]::GetRelativePath($payload,$file.FullName).Replace('\','/')) $stream}finally{$stream.Dispose()}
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
